use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub const DEFAULT_PORT: u16 = 4173;
#[allow(dead_code)]
pub const CURRENT_TERMS_VERSION: &str = "1.0";
static CONFIG_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum BrowserChoice {
    #[default]
    Auto,
    Chrome,
    Edge,
    Brave,
    Arc,
    Safari,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ProfileMode {
    #[default]
    System,
    Isolated,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum BenchmarkWindowSize {
    #[default]
    Default,
    #[serde(rename = "1280x720")]
    W1280x720,
    #[serde(rename = "1600x900")]
    W1600x900,
    #[serde(rename = "1920x1080")]
    W1920x1080,
    Maximized,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BrowserProfile {
    pub id: String,
    pub name: String,
    pub mode: ProfileMode,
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
    #[serde(default)]
    pub benchmark_disable_vsync: bool,
    #[serde(default)]
    pub benchmark_window_size: BenchmarkWindowSize,
    #[serde(default = "default_true")]
    pub auto_stop_server_on_exit: bool,
    #[serde(default = "default_tracked_branches")]
    pub tracked_branches: Vec<String>,
    #[serde(default = "default_true")]
    pub auto_track_latest_dev: bool,
    #[serde(default)]
    pub per_channel_port: bool,
    #[serde(default)]
    pub friend_mode: bool,
    #[serde(default = "default_true")]
    pub auto_activate_updated_build: bool,
    #[serde(default = "default_true")]
    pub replace_same_commit_slot: bool,
    #[serde(default)]
    pub last_npm_ci_sec: Option<u32>,
    #[serde(default)]
    pub last_npm_build_sec: Option<u32>,
    #[serde(default = "default_browser_profiles")]
    pub browser_profiles: Vec<BrowserProfile>,
    #[serde(default)]
    pub default_profile_id: String,
    #[serde(default)]
    pub version_ports: BTreeMap<String, u16>,
    #[serde(default)]
    pub version_profiles: BTreeMap<String, String>,
    #[serde(default)]
    pub minimize_to_tray_on_close: bool,
    #[serde(default = "default_true")]
    pub notify_on_build_complete: bool,
    #[serde(default)]
    pub developer_mode: bool,
    #[serde(default)]
    pub launch_presets: Vec<LaunchPreset>,
    #[serde(default = "default_true")]
    pub auto_backup_reminder_on_switch: bool,
    #[serde(default)]
    pub disk_limit_gb: Option<u32>,
    #[serde(default)]
    pub auto_check_integrity_on_startup: bool,
    #[serde(default)]
    pub auto_clean_debug_target: bool,
    #[serde(default = "default_true")]
    pub keep_only_latest_per_branch: bool,
    /// Set once the user has seen the list of old builds and agreed to delete them.
    #[serde(default)]
    pub branch_cleanup_confirmed: bool,
    #[serde(default)]
    pub first_run_completed: bool,
    #[serde(default)]
    pub terms_accepted_version: Option<String>,
    #[serde(default)]
    pub custom_data_dir: Option<String>,
    /// Build outside of the library, played as the source `external`.
    #[serde(default)]
    pub external_game_path: Option<String>,
    /// Folders searched for the game besides downloads, desktop and documents.
    #[serde(default)]
    pub game_scan_dirs: Vec<String>,
    #[serde(default)]
    pub hidden_found_games: Vec<String>,
    /// Tracked branches whose updates are fetched at the start without asking.
    #[serde(default)]
    pub auto_download_branches: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LaunchPreset {
    pub id: String,
    pub name: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_profile_id")]
    pub profile_id: String,
    #[serde(default)]
    pub benchmark_unbounded_fps: bool,
    #[serde(default)]
    pub benchmark_disable_vsync: bool,
    #[serde(default)]
    pub benchmark_window_size: BenchmarkWindowSize,
    #[serde(default)]
    pub friend_mode: bool,
    #[serde(default)]
    pub developer_mode: bool,
}

#[derive(Debug, Clone)]
pub struct ConfigLoadResult {
    pub config: LauncherConfig,
    pub warning: Option<String>,
}

fn default_port() -> u16 {
    DEFAULT_PORT
}

fn default_profile_id() -> String {
    "system".to_string()
}

fn default_active_source() -> String {
    "dev".to_string()
}

fn default_true() -> bool {
    true
}

fn default_tracked_branches() -> Vec<String> {
    vec!["main".to_string()]
}

fn default_browser_profiles() -> Vec<BrowserProfile> {
    vec![
        BrowserProfile {
            id: "system".to_string(),
            name: "Systémový".to_string(),
            mode: ProfileMode::System,
        },
        BrowserProfile {
            id: "isolated".to_string(),
            name: "Izolovaný".to_string(),
            mode: ProfileMode::Isolated,
        },
    ]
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
            benchmark_disable_vsync: false,
            benchmark_window_size: BenchmarkWindowSize::Default,
            auto_stop_server_on_exit: true,
            tracked_branches: default_tracked_branches(),
            auto_track_latest_dev: true,
            per_channel_port: false,
            friend_mode: false,
            auto_activate_updated_build: true,
            replace_same_commit_slot: true,
            last_npm_ci_sec: None,
            last_npm_build_sec: None,
            browser_profiles: default_browser_profiles(),
            default_profile_id: "system".to_string(),
            version_ports: BTreeMap::new(),
            version_profiles: BTreeMap::new(),
            minimize_to_tray_on_close: false,
            notify_on_build_complete: true,
            developer_mode: false,
            launch_presets: Vec::new(),
            auto_backup_reminder_on_switch: true,
            disk_limit_gb: None,
            auto_check_integrity_on_startup: false,
            auto_clean_debug_target: false,
            keep_only_latest_per_branch: true,
            branch_cleanup_confirmed: false,
            first_run_completed: false,
            terms_accepted_version: None,
            custom_data_dir: None,
            external_game_path: None,
            game_scan_dirs: Vec::new(),
            hidden_found_games: Vec::new(),
            auto_download_branches: Vec::new(),
        }
    }
}

pub fn validate_custom_data_dir(raw: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid_input(
            "Cesta k datové složce nesmí být prázdná.",
            "empty custom_data_dir",
        ));
    }
    let path = std::path::PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(AppError::invalid_input(
            "Cesta k datové složce musí být absolutní.",
            trimmed.to_string(),
        ));
    }
    let norm = trimmed.replace('/', "\\").to_ascii_lowercase();
    let trimmed_norm = norm.trim_end_matches('\\');
    if trimmed_norm.len() <= 2 && trimmed_norm.ends_with(':') {
        return Err(AppError::invalid_input(
            "Datová složka nesmí ukazovat na kořen disku.",
            trimmed.to_string(),
        ));
    }
    for forbidden in ["\\windows", "\\system32", "\\program files", "\\program files (x86)"] {
        if trimmed_norm.ends_with(forbidden) || trimmed_norm.contains(&format!("{forbidden}\\")) {
            return Err(AppError::invalid_input(
                "Datová složka nesmí ukazovat do systémového adresáře Windows.",
                trimmed.to_string(),
            ));
        }
    }
    #[cfg(unix)]
    if is_forbidden_unix_data_dir(&path) {
        return Err(AppError::invalid_input(
            "Datová složka nesmí ukazovat na kořen disku ani do systémového adresáře.",
            trimmed.to_string(),
        ));
    }
    fs::create_dir_all(&path)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit datovou složku.", err))?;
    let probe = path.join(format!(".tideland-write-test-{}.tmp", std::process::id()));
    fs::write(&probe, b"ok")
        .map_err(|err| AppError::io("Do vybrané datové složky nelze zapisovat.", err))?;
    let _ = fs::remove_file(&probe);
    Ok(path)
}

/// Rejects system locations, including ones reached through `..` or a symlinked parent.
#[cfg(unix)]
fn is_forbidden_unix_data_dir(path: &Path) -> bool {
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return true;
    }
    let resolved = path.ancestors().find_map(|ancestor| {
        let real = fs::canonicalize(ancestor).ok()?;
        let rest = path.strip_prefix(ancestor).ok()?;
        Some(real.join(rest))
    });
    is_unix_system_location(path) || resolved.is_some_and(|p| is_unix_system_location(&p))
}

#[cfg(unix)]
fn is_unix_system_location(path: &Path) -> bool {
    const ROOTS_ONLY: [&str; 9] = [
        "users", "home", "volumes", "private", "private/var", "private/tmp", "var", "tmp", "opt",
    ];
    const WHOLE_TREES: [&str; 9] = [
        "system", "library", "applications", "usr", "bin", "sbin", "etc", "private/etc", "dev",
    ];
    // APFS is case-insensitive by default.
    let parts: Vec<String> = path
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect();
    let joined = parts.join("/");
    joined.is_empty()
        || ROOTS_ONLY.contains(&joined.as_str())
        || (parts.len() == 2 && parts[0] == "volumes")
        || WHOLE_TREES
            .iter()
            .any(|tree| joined == *tree || joined.starts_with(&format!("{tree}/")))
}

pub fn is_safe_branch_name(branch: &str) -> bool {
    if branch.is_empty() || branch.len() > 128 {
        return false;
    }
    if branch.starts_with('-')
        || branch.starts_with('/')
        || branch.starts_with('.')
        || branch.ends_with('/')
        || branch.ends_with('.')
        || branch.ends_with(".lock")
    {
        return false;
    }
    if branch.contains("..")
        || branch.contains("//")
        || branch.contains("@{")
        || branch.contains('\\')
        || branch.contains(':')
        || branch.contains('\0')
    {
        return false;
    }
    branch
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-'))
}

pub fn is_safe_identifier(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn validate_config(config: &LauncherConfig) -> Result<(), AppError> {
    if config.port < 1024 {
        return Err(AppError::invalid_input(
            "Port musí být v rozsahu 1024 až 65535.",
            format!("Invalid port {}", config.port),
        ));
    }

    if config.per_channel_port && config.port == u16::MAX {
        return Err(AppError::invalid_input(
            "Pro oddělený port kanálů musí být základní port menší než 65535.",
            format!("perChannelPort with port={}", config.port),
        ));
    }

    if config.active_source == "external" {
        if config.external_game_path.as_deref().is_none_or(|p| p.trim().is_empty()) {
            return Err(AppError::invalid_input(
                "Není vybraná složka se hrou.",
                "activeSource=external without externalGamePath",
            ));
        }
    } else if config.active_source != "dev" {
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

    for branch in config.tracked_branches.iter().chain(&config.auto_download_branches) {
        if !is_safe_branch_name(branch) {
            return Err(AppError::invalid_input(
                format!("Název sledované větve '{branch}' obsahuje nepovolené znaky."),
                format!("Invalid tracked branch: {branch}"),
            ));
        }
    }

    for (ver_id, port) in &config.version_ports {
        if !is_safe_identifier(ver_id) || *port < 1024 {
            return Err(AppError::invalid_input(
                format!("Neplatný port ({port}) pro verzi '{ver_id}'."),
                format!("versionPorts[{ver_id}]={port}"),
            ));
        }
    }

    for (ver_id, prof_id) in &config.version_profiles {
        if !is_safe_identifier(ver_id) || !is_safe_identifier(prof_id) {
            return Err(AppError::invalid_input(
                format!("Neplatná vazba profilu '{prof_id}' pro verzi '{ver_id}'."),
                format!("versionProfiles[{ver_id}]={prof_id}"),
            ));
        }
    }

    Ok(())
}

impl LauncherConfig {
    /// Old builds may be overwritten or deleted only after the user agreed once.
    pub fn may_remove_old_builds(&self) -> bool {
        self.keep_only_latest_per_branch && self.branch_cleanup_confirmed
    }
}

pub fn effective_port_for_source(
    config: &LauncherConfig,
    is_dev_or_dev_branch: bool,
) -> u16 {
    if config.per_channel_port && is_dev_or_dev_branch && config.port < u16::MAX {
        config.port + 1
    } else {
        config.port
    }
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

            if cfg.per_channel_port && cfg.port == u16::MAX {
                cfg.per_channel_port = false;
                fixes.push("oddělený port kanálů vypnut kvůli portu 65535".to_string());
            }

            let external_ready = cfg.active_source == "external"
                && cfg.external_game_path.as_deref().is_some_and(|p| !p.trim().is_empty());
            cfg.auto_download_branches.retain(|b| is_safe_branch_name(b));
            if cfg.active_source != "dev"
                && !external_ready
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
                    fixes.push(
                        "prázdná cesta k vlastnímu prohlížeči (customBrowserPath) byla vymazána"
                            .to_string(),
                    );
                }
            }

            let valid_branches: Vec<String> = cfg
                .tracked_branches
                .iter()
                .filter(|b| is_safe_branch_name(b))
                .cloned()
                .collect();
            if valid_branches.len() != cfg.tracked_branches.len() {
                cfg.tracked_branches = if valid_branches.is_empty() {
                    fallback.tracked_branches
                } else {
                    valid_branches
                };
                fixes.push("neplatné názvy sledovaných větví byly odstraněny".to_string());
            }

            if cfg.browser_profiles.is_empty() {
                cfg.browser_profiles = default_browser_profiles();
            } else {
                cfg.browser_profiles.retain(|p| is_safe_identifier(&p.id) && !p.name.trim().is_empty());
                if cfg.browser_profiles.is_empty() {
                    cfg.browser_profiles = default_browser_profiles();
                }
            }

            if cfg.default_profile_id.trim().is_empty()
                || !cfg.browser_profiles.iter().any(|p| p.id == cfg.default_profile_id)
            {
                cfg.default_profile_id = match cfg.profile_mode {
                    ProfileMode::System => "system".to_string(),
                    ProfileMode::Isolated => "isolated".to_string(),
                };
            }

            let bad_ports: Vec<String> = cfg
                .version_ports
                .iter()
                .filter(|(k, v)| !is_safe_identifier(k) || **v < 1024)
                .map(|(k, _)| k.clone())
                .collect();
            if !bad_ports.is_empty() {
                for k in bad_ports {
                    cfg.version_ports.remove(&k);
                }
                fixes.push("neplatné porty jednotlivých verzí byly odstraněny".to_string());
            }

            let bad_profiles: Vec<String> = cfg
                .version_profiles
                .iter()
                .filter(|(k, v)| !is_safe_identifier(k) || !is_safe_identifier(v))
                .map(|(k, _)| k.clone())
                .collect();
            if !bad_profiles.is_empty() {
                for k in bad_profiles {
                    cfg.version_profiles.remove(&k);
                }
                fixes.push("neplatné vazby profilů verzí byly odstraněny".to_string());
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

    let seq = CONFIG_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => format!("{name}.tmp.{}.{seq}", std::process::id()),
        None => format!("config.json.tmp.{}.{seq}", std::process::id()),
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
        assert_eq!(res.config.tracked_branches, vec!["main".to_string()]);
    }

    #[test]
    fn legacy_v010_config_deserializes_with_new_defaults() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        fs::write(
            &cfg_path,
            r#"{
              "port": 4173,
              "activeSource": "dev",
              "devRepoPath": "T:\\Tideland",
              "browserChoice": "auto",
              "customBrowserPath": null,
              "profileMode": "system",
              "benchmarkUnboundedFps": false,
              "autoStopServerOnExit": true
            }"#,
        )
        .expect("write");

        let res = load_config_from_path(&cfg_path);
        assert!(res.warning.is_none());
        assert_eq!(res.config.tracked_branches, vec!["main".to_string()]);
        assert!(res.config.auto_track_latest_dev);
        assert!(!res.config.per_channel_port);
        assert!(!res.config.benchmark_disable_vsync);
        assert_eq!(res.config.benchmark_window_size, BenchmarkWindowSize::Default);
        assert!(!res.config.friend_mode);
        assert!(res.config.keep_only_latest_per_branch);
        assert!(!res.config.may_remove_old_builds(), "an upgrade must ask first");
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
            benchmark_disable_vsync: true,
            benchmark_window_size: BenchmarkWindowSize::W1920x1080,
            auto_stop_server_on_exit: false,
            tracked_branches: vec!["main".to_string(), "dev/v0.21.0-survival-2".to_string()],
            auto_track_latest_dev: false,
            per_channel_port: true,
            friend_mode: true,
            auto_activate_updated_build: false,
            replace_same_commit_slot: true,
            last_npm_ci_sec: Some(18),
            last_npm_build_sec: Some(12),
            browser_profiles: default_browser_profiles(),
            default_profile_id: "isolated".to_string(),
            version_ports: BTreeMap::new(),
            version_profiles: BTreeMap::new(),
            minimize_to_tray_on_close: false,
            notify_on_build_complete: true,
            developer_mode: false,
            launch_presets: Vec::new(),
            auto_backup_reminder_on_switch: true,
            disk_limit_gb: None,
            auto_check_integrity_on_startup: false,
            auto_clean_debug_target: false,
            keep_only_latest_per_branch: true,
            branch_cleanup_confirmed: false,
            first_run_completed: false,
            terms_accepted_version: None,
            custom_data_dir: None,
            external_game_path: Some("T:\\Hry\\Tideland\\dist".to_string()),
            game_scan_dirs: vec!["T:\\Hry".to_string()],
            hidden_found_games: Vec::new(),
            auto_download_branches: vec!["main".to_string()],
        };

        save_config_atomic(&cfg_path, &cfg).expect("save");
        let loaded = load_config_from_path(&cfg_path);
        assert!(loaded.warning.is_none());
        assert_eq!(loaded.config, cfg);
        assert_eq!(effective_port_for_source(&cfg, true), 5175);
        assert_eq!(effective_port_for_source(&cfg, false), 5174);
    }

    #[test]
    fn external_source_needs_a_folder() {
        let mut cfg = LauncherConfig { active_source: "external".to_string(), ..Default::default() };
        assert!(validate_config(&cfg).is_err());
        cfg.external_game_path = Some("T:\\Hry\\dist".to_string());
        assert!(validate_config(&cfg).is_ok());
        cfg.auto_download_branches = vec!["--upload-pack".to_string()];
        assert!(validate_config(&cfg).is_err());

        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("config.json");
        fs::write(&path, r#"{"activeSource":"external"}"#).expect("write");
        assert_eq!(load_config_from_path(&path).config.active_source, "dev");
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

    #[test]
    fn launch_presets_and_v031_backward_compat() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        let v031_json = r#"{"port":4173,"activeSource":"dev","developerMode":true}"#;
        fs::write(&cfg_path, v031_json).expect("write");
        let loaded = load_config_from_path(&cfg_path);
        assert!(loaded.warning.is_none());
        assert!(loaded.config.launch_presets.is_empty());
        assert!(loaded.config.auto_backup_reminder_on_switch);
        assert_eq!(loaded.config.disk_limit_gb, None);

        let mut cfg = loaded.config;
        cfg.launch_presets.push(LaunchPreset {
            id: "p1".to_string(),
            name: "RTX Benchmark".to_string(),
            port: 4175,
            profile_id: "isolated".to_string(),
            benchmark_unbounded_fps: true,
            benchmark_disable_vsync: true,
            benchmark_window_size: BenchmarkWindowSize::W1920x1080,
            friend_mode: false,
            developer_mode: true,
        });
        cfg.disk_limit_gb = Some(10);
        save_config_atomic(&cfg_path, &cfg).expect("save");
        let reloaded = load_config_from_path(&cfg_path);
        assert_eq!(reloaded.config.launch_presets.len(), 1);
        assert_eq!(reloaded.config.launch_presets[0].name, "RTX Benchmark");
        assert_eq!(reloaded.config.disk_limit_gb, Some(10));
    }

    #[test]
    fn first_run_wizard_migration_and_custom_data_dir_validation() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        let legacy_json = r#"{"port":4173,"activeSource":"dev"}"#;
        fs::write(&cfg_path, legacy_json).expect("write");
        let loaded = load_config_from_path(&cfg_path);
        assert!(!loaded.config.first_run_completed);
        assert_eq!(loaded.config.terms_accepted_version, None);

        assert!(validate_custom_data_dir("C:\\").is_err());
        assert!(validate_custom_data_dir("C:\\Windows\\System32").is_err());
        let valid_dir = dir.path().join("custom-data");
        assert!(validate_custom_data_dir(&valid_dir.to_string_lossy()).is_ok());

        let mut cfg = loaded.config;
        cfg.first_run_completed = true;
        cfg.terms_accepted_version = Some(CURRENT_TERMS_VERSION.to_string());
        cfg.custom_data_dir = Some(valid_dir.to_string_lossy().to_string());
        save_config_atomic(&cfg_path, &cfg).expect("save");
        let reloaded = load_config_from_path(&cfg_path);
        assert!(reloaded.config.first_run_completed);
        assert_eq!(
            reloaded.config.terms_accepted_version.as_deref(),
            Some(CURRENT_TERMS_VERSION)
        );
    }

    #[cfg(unix)]
    #[test]
    fn unix_data_dir_rejects_system_locations_and_accepts_user_folders() {
        for bad in [
            "/", "/System", "/system/Library", "/Library", "/Library/Foo", "/Users", "/Users/",
            "/Users/roman/../../System", "/Applications/X", "/usr/local/x", "/Volumes/USB", "relative",
        ] {
            assert!(validate_custom_data_dir(bad).is_err(), "{bad} must be rejected");
        }
        assert!(!is_unix_system_location(Path::new("/Users/roman/Library/Application Support/X")));
        assert!(!is_unix_system_location(Path::new("/Volumes/USB/Tideland")));

        let dir = tempdir().expect("tempdir");
        let good = dir.path().join("Data Tideland");
        assert_eq!(validate_custom_data_dir(&good.to_string_lossy()).expect("valid"), good);

        let link = dir.path().join("link");
        std::os::unix::fs::symlink("/usr", &link).expect("symlink");
        assert!(validate_custom_data_dir(&link.join("tideland").to_string_lossy()).is_err());
    }

    #[test]
    fn old_and_new_browser_choices_deserialize() {
        for (raw, expected) in [
            ("{}", BrowserChoice::Auto),
            (r#"{"browserChoice":"edge"}"#, BrowserChoice::Edge),
            (r#"{"browserChoice":"safari"}"#, BrowserChoice::Safari),
        ] {
            let cfg: LauncherConfig = serde_json::from_str(raw).expect("config");
            assert_eq!(cfg.browser_choice, expected);
        }
    }
}
