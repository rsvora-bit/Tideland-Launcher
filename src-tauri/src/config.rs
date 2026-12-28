use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::Path;

pub const DEFAULT_PORT: u16 = 4173;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum BrowserChoice {
    #[default]
    Auto,
    Chrome,
    Edge,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ProfileMode {
    #[default]
    System,
    Isolated,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherConfig {
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_active_source")]
    pub active_source: String,
    #[serde(default)]
    pub dev_repo_path: Option<String>,
    #[serde(default)]
    pub browser_choice: BrowserChoice,
    #[serde(default)]
    pub custom_browser_path: Option<String>,
    #[serde(default)]
    pub profile_mode: ProfileMode,
    #[serde(default)]
    pub benchmark_unbounded_fps: bool,
    #[serde(default = "default_true")]
    pub auto_stop_server_on_exit: bool,
}

#[derive(Debug, Clone)]
pub struct ConfigLoadResult {
    pub config: LauncherConfig,
    pub warning: Option<String>,
}

fn default_port() -> u16 {
    DEFAULT_PORT
}

fn default_active_source() -> String {
    "dev".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            active_source: default_active_source(),
            dev_repo_path: None,
            browser_choice: BrowserChoice::Auto,
            custom_browser_path: None,
            profile_mode: ProfileMode::System,
            benchmark_unbounded_fps: false,
            auto_stop_server_on_exit: true,
        }
    }
}

pub fn validate_config(config: &LauncherConfig) -> Result<(), AppError> {
    if config.port < 1024 {
        return Err(AppError::invalid_input(
            "Port musí být v rozsahu 1024 až 65535.",
            format!("Invalid port {}", config.port),
        ));
    }

    if config.active_source != "dev" {
        let Some(version_id) = config.active_source.strip_prefix("version:") else {
            return Err(AppError::invalid_input(
                "Neplatný aktivní zdroj buildu.",
                format!("activeSource={}", config.active_source),
            ));
        };
        if !is_safe_identifier(version_id) {
            return Err(AppError::invalid_input(
                "Identifikátor vybrané verze obsahuje nepovolené znaky.",
                format!("activeSource={}", config.active_source),
            ));
        }
    }

    if let Some(custom_path) = &config.custom_browser_path {
        if custom_path.trim().is_empty() {
            return Err(AppError::invalid_input(
                "Cesta k vlastnímu prohlížeči nesmí být prázdná.",
                "customBrowserPath is blank",
            ));
        }
    }

    Ok(())
}

pub fn is_safe_identifier(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn load_config_from_path(path: &Path) -> ConfigLoadResult {
    if !path.exists() {
        return ConfigLoadResult {
            config: LauncherConfig::default(),
            warning: None,
        };
    }

    let raw = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            return ConfigLoadResult {
                config: LauncherConfig::default(),
                warning: Some(format!(
                    "Konfiguraci {} se nepodařilo přečíst ({err}). Použity výchozí hodnoty.",
                    path.display()
                )),
            };
        }
    };

    let clean_raw = raw.trim_start_matches('\u{FEFF}');
    match serde_json::from_str::<LauncherConfig>(clean_raw) {
        Ok(mut cfg) => {
            let mut fixes: Vec<String> = Vec::new();
            let fallback = LauncherConfig::default();

            if cfg.port < 1024 {
                fixes.push(format!(
                    "neplatný port {} nahrazen výchozím {}",
                    cfg.port, fallback.port
                ));
                cfg.port = fallback.port;
            }

            if cfg.active_source != "dev"
                && cfg
                    .active_source
                    .strip_prefix("version:")
                    .map(is_safe_identifier)
                    != Some(true)
            {
                fixes.push(format!(
                    "neplatný aktivní zdroj '{}' nahrazen výchozím",
                    cfg.active_source
                ));
                cfg.active_source = fallback.active_source;
            }

            if let Some(custom) = &cfg.custom_browser_path {
                if custom.trim().is_empty() {
                    cfg.custom_browser_path = None;
                    fixes.push("prázdná cesta k vlastnímu prohlížeči (customBrowserPath) byla vymazána".to_string());
                }
            }

            let warning = if fixes.is_empty() {
                None
            } else {
                Some(format!(
                    "Konfigurace obsahovala neplatné hodnoty a byla bezpečně opravena: {}.",
                    fixes.join("; ")
                ))
            };

            ConfigLoadResult {
                config: cfg,
                warning,
            }
        }
        Err(err) => ConfigLoadResult {
            config: LauncherConfig::default(),
            warning: Some(format!(
                "Soubor config.json je poškozený ({err}). Použity výchozí hodnoty bez pádu aplikace."
            )),
        },
    }
}

pub fn save_config_atomic(path: &Path, config: &LauncherConfig) -> Result<(), AppError> {
    validate_config(config)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            AppError::io("Nepodařilo se vytvořit datovou složku pro konfiguraci.", err)
        })?;
    }

    let json = serde_json::to_string_pretty(config)
        .map_err(|err| AppError::io("Nepodařilo se serializovat konfiguraci do JSON.", err))?;

    let tmp_name = match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => format!("{name}.tmp.{}", std::process::id()),
        None => format!("config.json.tmp.{}", std::process::id()),
    };
    let tmp_path = path.with_file_name(tmp_name);

    {
        let mut file = fs::File::create(&tmp_path).map_err(|err| {
            AppError::io("Nepodařilo se vytvořit dočasný konfigurační soubor.", err)
        })?;
        file.write_all(json.as_bytes()).map_err(|err| {
            AppError::io("Nepodařilo se zapsat data konfigurace.", err)
        })?;
        file.sync_all().map_err(|err| {
            AppError::io("Nepodařilo se synchronizovat zápis konfigurace na disk.", err)
        })?;
    }

    fs::rename(&tmp_path, path).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        AppError::io("Nepodařilo se atomicky uložit config.json.", err)
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn missing_config_returns_defaults_without_warning() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        let res = load_config_from_path(&cfg_path);
        assert!(res.warning.is_none());
        assert_eq!(res.config, LauncherConfig::default());
        assert_eq!(res.config.port, 4173);
    }

    #[test]
    fn corrupted_json_falls_back_to_defaults_with_warning() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        fs::write(&cfg_path, "{ broken json !!!").expect("write");

        let res = load_config_from_path(&cfg_path);
        assert!(res.warning.is_some());
        assert_eq!(res.config, LauncherConfig::default());
    }

    #[test]
    fn atomic_save_and_reload_preserves_settings() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("nested").join("config.json");
        let cfg = LauncherConfig {
            port: 5174,
            active_source: "version:v0-19-0".to_string(),
            dev_repo_path: Some("T:\\Tideland-v021-playtest".to_string()),
            browser_choice: BrowserChoice::Chrome,
            custom_browser_path: None,
            profile_mode: ProfileMode::Isolated,
            benchmark_unbounded_fps: true,
            auto_stop_server_on_exit: false,
        };

        save_config_atomic(&cfg_path, &cfg).expect("save");
        assert!(cfg_path.exists());
        assert!(!cfg_path
            .with_file_name(format!("config.json.tmp.{}", std::process::id()))
            .exists());

        let loaded = load_config_from_path(&cfg_path);
        assert!(loaded.warning.is_none());
        assert_eq!(loaded.config, cfg);
    }

    #[test]
    fn loads_config_with_utf8_bom_cleanly() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        let bom_json = "\u{FEFF}{\"port\":5174,\"activeSource\":\"dev\"}";
        fs::write(&cfg_path, bom_json).expect("write");

        let res = load_config_from_path(&cfg_path);
        assert!(res.warning.is_none());
        assert_eq!(res.config.port, 5174);
    }

    #[test]
    fn repairs_blank_custom_browser_path_with_accurate_warning() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        fs::write(
            &cfg_path,
            r#"{"port":4173,"activeSource":"dev","customBrowserPath":"   "}"#,
        )
        .expect("write");

        let res = load_config_from_path(&cfg_path);
        assert_eq!(res.config.custom_browser_path, None);
        assert_eq!(res.config.port, 4173);
        let warn = res.warning.expect("warning expected");
        assert!(warn.contains("customBrowserPath"));
        assert!(!warn.contains("port="));
    }
}
