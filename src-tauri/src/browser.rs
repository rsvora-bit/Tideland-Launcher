use crate::config::{BenchmarkWindowSize, BrowserChoice, ProfileMode};
use crate::error::AppError;
use crate::platform;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserLaunchResult {
    pub browser_name: String,
    pub executable_path: String,
    pub url: String,
    pub profile_mode: ProfileMode,
    pub benchmark_unbounded_fps: bool,
    pub benchmark_disable_vsync: bool,
    pub benchmark_window_size: BenchmarkWindowSize,
    pub pid: u32,
}

pub fn validate_local_game_url(port: u16) -> Result<String, AppError> {
    if port < 1024 {
        return Err(AppError::invalid_input(
            "Port pro spuštění hry není platný.",
            format!("port={port}"),
        ));
    }

    let raw = format!("http://127.0.0.1:{port}/");
    let parsed = Url::parse(&raw).map_err(|err| {
        AppError::invalid_input(
            "Nepodařilo se sestavit platnou lokální URL hry.",
            err.to_string(),
        )
    })?;

    if parsed.scheme() != "http"
        || parsed.host_str() != Some("127.0.0.1")
        || parsed.port() != Some(port)
        || parsed.path() != "/"
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(AppError::invalid_input(
            "Otevíraná URL adresa hry nesplňuje omezení na 127.0.0.1.",
            raw,
        ));
    }

    Ok(parsed.to_string())
}

pub fn resolve_browser_executable(
    choice: BrowserChoice,
    custom_path: Option<&str>,
) -> Result<(String, PathBuf), AppError> {
    let detected = platform::detect_browsers()?;

    match choice {
        BrowserChoice::Auto => {
            if let Some(chrome) = detected.chrome_path {
                return Ok(("Google Chrome".to_string(), PathBuf::from(chrome)));
            }
            if let Some(edge) = detected.edge_path {
                return Ok(("Microsoft Edge".to_string(), PathBuf::from(edge)));
            }
            Err(AppError::not_found(
                "V systému nebyl nalezen Google Chrome ani Microsoft Edge. Nastavte vlastní cestu k prohlížeči v Nastavení.",
                "Neither Chrome nor Edge found in standard Windows directories",
            ))
        }
        BrowserChoice::Chrome => {
            let Some(chrome) = detected.chrome_path else {
                return Err(AppError::not_found(
                    "Google Chrome nebyl na tomto počítači nalezen. Zvolte Auto, Edge nebo vlastní prohlížeč.",
                    "Chrome executable not found",
                ));
            };
            Ok(("Google Chrome".to_string(), PathBuf::from(chrome)))
        }
        BrowserChoice::Edge => {
            let Some(edge) = detected.edge_path else {
                return Err(AppError::not_found(
                    "Microsoft Edge nebyl na tomto počítači nalezen. Zvolte Chrome nebo vlastní prohlížeč.",
                    "Edge executable not found",
                ));
            };
            Ok(("Microsoft Edge".to_string(), PathBuf::from(edge)))
        }
        BrowserChoice::Custom => {
            let raw = custom_path
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    AppError::invalid_input(
                        "V Nastavení není vyplněná cesta k vlastnímu prohlížeči.",
                        "customBrowserPath is empty",
                    )
                })?;
            let path = PathBuf::from(raw);
            if !path.is_file() {
                return Err(AppError::not_found(
                    "Zadaný spustitelný soubor vlastního prohlížeče neexistuje.",
                    path.display().to_string(),
                ));
            }
            Ok(("Vlastní prohlížeč".to_string(), path))
        }
    }
}

pub fn build_launch_args(
    port: u16,
    profile_mode: ProfileMode,
    isolated_profile_dir: &Path,
    benchmark_unbounded_fps: bool,
    benchmark_disable_vsync: bool,
    benchmark_window_size: BenchmarkWindowSize,
) -> Result<(String, Vec<OsString>), AppError> {
    let url = validate_local_game_url(port)?;
    let mut args: Vec<OsString> = Vec::with_capacity(6);
    args.push(OsString::from(format!("--app={url}")));

    if profile_mode == ProfileMode::Isolated {
        let mut dir_arg = OsString::from("--user-data-dir=");
        dir_arg.push(isolated_profile_dir.as_os_str());
        args.push(dir_arg);
    }

    if benchmark_unbounded_fps {
        args.push(OsString::from("--disable-frame-rate-limit"));
    }

    if benchmark_disable_vsync {
        args.push(OsString::from("--disable-gpu-vsync"));
    }

    match benchmark_window_size {
        BenchmarkWindowSize::Default => {}
        BenchmarkWindowSize::W1280x720 => args.push(OsString::from("--window-size=1280,720")),
        BenchmarkWindowSize::W1600x900 => args.push(OsString::from("--window-size=1600,900")),
        BenchmarkWindowSize::W1920x1080 => args.push(OsString::from("--window-size=1920,1080")),
        BenchmarkWindowSize::Maximized => args.push(OsString::from("--start-maximized")),
    }

    Ok((url, args))
}

#[allow(clippy::too_many_arguments, dead_code)]
pub fn launch_browser_app(
    app_data_dir: &Path,
    port: u16,
    browser_choice: BrowserChoice,
    custom_browser_path: Option<&str>,
    profile_mode: ProfileMode,
    profile_dir_name: Option<&str>,
    benchmark_unbounded_fps: bool,
    benchmark_disable_vsync: bool,
    benchmark_window_size: BenchmarkWindowSize,
) -> Result<BrowserLaunchResult, AppError> {
    launch_browser_app_with_tracker(
        app_data_dir,
        port,
        browser_choice,
        custom_browser_path,
        profile_mode,
        profile_dir_name,
        benchmark_unbounded_fps,
        benchmark_disable_vsync,
        benchmark_window_size,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn launch_browser_app_with_tracker(
    app_data_dir: &Path,
    port: u16,
    browser_choice: BrowserChoice,
    custom_browser_path: Option<&str>,
    profile_mode: ProfileMode,
    profile_dir_name: Option<&str>,
    benchmark_unbounded_fps: bool,
    benchmark_disable_vsync: bool,
    benchmark_window_size: BenchmarkWindowSize,
    pid_tracker: Option<std::sync::Arc<std::sync::Mutex<Option<u32>>>>,
) -> Result<BrowserLaunchResult, AppError> {
    let (browser_name, exe_path) =
        resolve_browser_executable(browser_choice, custom_browser_path)?;

    let folder = profile_dir_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("isolated");
    if !crate::config::is_safe_identifier(folder) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor profilu prohlížeče.",
            folder.to_string(),
        ));
    }
    let profiles_root = app_data_dir.join("browser-profiles");
    let isolated_dir = profiles_root.join(folder);
    if profile_mode == ProfileMode::Isolated {
        std::fs::create_dir_all(&isolated_dir).map_err(|err| {
            AppError::io(
                "Nepodařilo se připravit složku odděleného profilu prohlížeče.",
                err,
            )
        })?;
        if let (Ok(canon_root), Ok(canon_prof)) = (
            std::fs::canonicalize(&profiles_root),
            std::fs::canonicalize(&isolated_dir),
        ) {
            if !canon_prof.starts_with(&canon_root) {
                return Err(AppError::invalid_input(
                    "Cesta profilu míří mimo povolenou složku.",
                    canon_prof.display().to_string(),
                ));
            }
        }
    }

    let (url, args) = build_launch_args(
        port,
        profile_mode,
        &isolated_dir,
        benchmark_unbounded_fps,
        benchmark_disable_vsync,
        benchmark_window_size,
    )?;

    let mut child = Command::new(&exe_path).args(&args).spawn().map_err(|err| {
        AppError::io(
            format!("Nepodařilo se spustit prohlížeč {browser_name}."),
            err,
        )
    })?;

    let pid = child.id();
    if let Some(ref tracker) = pid_tracker {
        if let Ok(mut guard) = tracker.lock() {
            *guard = Some(pid);
        }
    }
    let tracker_clone = pid_tracker.clone();
    std::thread::spawn(move || {
        let _ = child.wait();
        if let Some(tracker) = tracker_clone {
            if let Ok(mut guard) = tracker.lock() {
                if *guard == Some(pid) {
                    *guard = None;
                }
            }
        }
    });

    Ok(BrowserLaunchResult {
        browser_name,
        executable_path: exe_path.to_string_lossy().to_string(),
        url,
        profile_mode,
        benchmark_unbounded_fps,
        benchmark_disable_vsync,
        benchmark_window_size,
        pid,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_safe_args_with_spaces_czech_diacritics_and_benchmark_flags() {
        let profile = PathBuf::from(
            r"C:\Users\Řehoř Novák\AppData\Local\TidelandLauncher\browser-profiles\isolated",
        );
        let (url, args) = build_launch_args(
            4173,
            ProfileMode::Isolated,
            &profile,
            true,
            true,
            BenchmarkWindowSize::W1920x1080,
        )
        .expect("build args");

        assert_eq!(url, "http://127.0.0.1:4173/");
        assert_eq!(args.len(), 5);
        assert_eq!(args[0], OsString::from("--app=http://127.0.0.1:4173/"));
        assert_eq!(
            args[1],
            OsString::from(
                r"--user-data-dir=C:\Users\Řehoř Novák\AppData\Local\TidelandLauncher\browser-profiles\isolated"
            )
        );
        assert_eq!(args[2], OsString::from("--disable-frame-rate-limit"));
        assert_eq!(args[3], OsString::from("--disable-gpu-vsync"));
        assert_eq!(args[4], OsString::from("--window-size=1920,1080"));
    }

    #[test]
    fn rejects_invalid_port_in_url_validation() {
        assert!(validate_local_game_url(80).is_err());
        assert!(validate_local_game_url(0).is_err());
        assert_eq!(
            validate_local_game_url(4173).expect("valid"),
            "http://127.0.0.1:4173/"
        );
    }
}
