use crate::config::{BenchmarkWindowSize, BrowserChoice, ProfileMode};
use crate::error::AppError;
use crate::platform;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedBrowser {
    pub name: String,
    /// Chromium binary, or an app bundle when `app_mode` is false (empty = system default browser).
    pub path: PathBuf,
    /// Supports `--app` and `--user-data-dir`. Arc and Safari do not and open a normal window.
    pub app_mode: bool,
}

impl ResolvedBrowser {
    fn chromium(name: &str, path: impl Into<PathBuf>) -> Self {
        Self {
            name: name.to_string(),
            path: path.into(),
            app_mode: true,
        }
    }

    fn plain_window(name: &str, path: impl Into<PathBuf>) -> Self {
        Self {
            name: name.to_string(),
            path: path.into(),
            app_mode: false,
        }
    }
}

pub fn resolve_browser_executable(
    choice: BrowserChoice,
    custom_path: Option<&str>,
) -> Result<ResolvedBrowser, AppError> {
    resolve_from_detection(platform::detect_browsers()?, choice, custom_path)
}

fn resolve_from_detection(
    detected: platform::BrowserDetection,
    choice: BrowserChoice,
    custom_path: Option<&str>,
) -> Result<ResolvedBrowser, AppError> {
    let missing = |name: &str| {
        AppError::not_found(
            format!("{name} nebyl na tomto počítači nalezen. Zvolte Auto nebo jiný prohlížeč."),
            format!("{name} not found"),
        )
    };

    match choice {
        BrowserChoice::Auto => {
            if let Some(chrome) = detected.chrome_path {
                return Ok(ResolvedBrowser::chromium("Google Chrome", chrome));
            }
            if let Some(edge) = detected.edge_path {
                return Ok(ResolvedBrowser::chromium("Microsoft Edge", edge));
            }
            if let Some(brave) = detected.brave_path {
                return Ok(ResolvedBrowser::chromium("Brave", brave));
            }
            if let Some(arc) = detected.arc_path {
                return Ok(ResolvedBrowser::plain_window("Arc", arc));
            }
            if let Some(safari) = detected.safari_path {
                return Ok(ResolvedBrowser::plain_window("Safari", safari));
            }
            if detected.platform == "macos" {
                return Ok(ResolvedBrowser::plain_window("Výchozí prohlížeč", ""));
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
            Ok(ResolvedBrowser::chromium("Google Chrome", chrome))
        }
        BrowserChoice::Edge => {
            let Some(edge) = detected.edge_path else {
                return Err(AppError::not_found(
                    "Microsoft Edge nebyl na tomto počítači nalezen. Zvolte Chrome nebo vlastní prohlížeč.",
                    "Edge executable not found",
                ));
            };
            Ok(ResolvedBrowser::chromium("Microsoft Edge", edge))
        }
        BrowserChoice::Brave => detected
            .brave_path
            .map(|p| ResolvedBrowser::chromium("Brave", p))
            .ok_or_else(|| missing("Brave")),
        BrowserChoice::Arc => detected
            .arc_path
            .map(|p| ResolvedBrowser::plain_window("Arc", p))
            .ok_or_else(|| missing("Arc")),
        BrowserChoice::Safari => detected
            .safari_path
            .map(|p| ResolvedBrowser::plain_window("Safari", p))
            .ok_or_else(|| missing("Safari")),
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
            #[cfg(target_os = "macos")]
            if platform::macos::is_app_bundle(&path) {
                return resolve_custom_bundle(&path);
            }
            if !path.is_file() {
                return Err(AppError::not_found(
                    "Zadaný spustitelný soubor vlastního prohlížeče neexistuje.",
                    path.display().to_string(),
                ));
            }
            Ok(ResolvedBrowser::chromium("Vlastní prohlížeč", path))
        }
    }
}

/// The file picker on macOS returns the `.app` folder, not the binary inside it.
#[cfg(target_os = "macos")]
fn resolve_custom_bundle(bundle: &Path) -> Result<ResolvedBrowser, AppError> {
    let stem = bundle.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if matches!(stem, "Safari" | "Arc") {
        return Ok(ResolvedBrowser::plain_window(stem, bundle));
    }
    platform::macos::bundle_executable(bundle)
        .map(|exe| ResolvedBrowser::chromium("Vlastní prohlížeč", exe))
        .ok_or_else(|| {
            AppError::not_found(
                "Ve vybrané aplikaci nebyl nalezen spustitelný soubor prohlížeče.",
                bundle.display().to_string(),
            )
        })
}

pub fn build_launch_args(
    port: u16,
    check_page: bool,
    profile_mode: ProfileMode,
    isolated_profile_dir: &Path,
    benchmark_unbounded_fps: bool,
    benchmark_disable_vsync: bool,
    benchmark_window_size: BenchmarkWindowSize,
) -> Result<(String, Vec<OsString>), AppError> {
    let url = page_url(port, check_page)?;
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

#[derive(Clone)]
pub struct BrowserTracker {
    /// Most recently started browser process.
    pub active_pid: Arc<Mutex<Option<u32>>>,
    /// Running processes with a launcher-owned profile; only these may be closed on exit.
    pub isolated_pids: Arc<Mutex<Vec<u32>>>,
}

/// Address of the game, or of the page that checks the browser.
fn page_url(port: u16, check_page: bool) -> Result<String, AppError> {
    let url = validate_local_game_url(port)?;
    Ok(if check_page { format!("{}{}", url.trim_end_matches('/'), crate::server::BROWSER_CHECK_PATH) } else { url })
}

#[allow(clippy::too_many_arguments)]
pub fn launch_browser_app_with_tracker(
    app_data_dir: &Path,
    port: u16,
    check_page: bool,
    browser_choice: BrowserChoice,
    custom_browser_path: Option<&str>,
    profile_mode: ProfileMode,
    profile_dir_name: Option<&str>,
    benchmark_unbounded_fps: bool,
    benchmark_disable_vsync: bool,
    benchmark_window_size: BenchmarkWindowSize,
    tracker: BrowserTracker,
) -> Result<BrowserLaunchResult, AppError> {
    let browser = resolve_browser_executable(browser_choice, custom_browser_path)?;
    if !browser.app_mode {
        return open_in_plain_window(browser, port, check_page, benchmark_window_size);
    }
    let (browser_name, exe_path) = (browser.name, browser.path);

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
        check_page,
        profile_mode,
        &isolated_dir,
        benchmark_unbounded_fps,
        benchmark_disable_vsync,
        benchmark_window_size,
    )?;

    let mut child = platform::spawn_guarded(Command::new(&exe_path).args(&args)).map_err(|err| {
        AppError::io(
            format!("Nepodařilo se spustit prohlížeč {browser_name}."),
            err,
        )
    })?;

    let pid = child.id();
    if let Ok(mut guard) = tracker.active_pid.lock() {
        *guard = Some(pid);
    }
    if profile_mode == ProfileMode::Isolated {
        if let Ok(mut guard) = tracker.isolated_pids.lock() {
            guard.push(pid);
        }
    }
    std::thread::spawn(move || {
        let _ = child.wait();
        if let Ok(mut guard) = tracker.active_pid.lock() {
            if *guard == Some(pid) {
                *guard = None;
            }
        }
        if let Ok(mut guard) = tracker.isolated_pids.lock() {
            guard.retain(|p| *p != pid);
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

/// Arc, Safari and the default browser: no `--app`, no separate profile and no process to track.
#[cfg(target_os = "macos")]
fn open_in_plain_window(
    browser: ResolvedBrowser,
    port: u16,
    check_page: bool,
    benchmark_window_size: BenchmarkWindowSize,
) -> Result<BrowserLaunchResult, AppError> {
    let url = page_url(port, check_page)?;
    let context = format!("Nepodařilo se spustit prohlížeč {}.", browser.name);
    if browser.path.as_os_str().is_empty() {
        platform::macos::run_open(&[url.as_ref()], &context)?;
    } else {
        platform::macos::run_open(
            &["-a".as_ref(), browser.path.as_os_str(), url.as_ref()],
            &context,
        )?;
    }
    Ok(BrowserLaunchResult {
        browser_name: browser.name,
        executable_path: browser.path.to_string_lossy().to_string(),
        url,
        profile_mode: ProfileMode::System,
        benchmark_unbounded_fps: false,
        benchmark_disable_vsync: false,
        benchmark_window_size,
        pid: 0,
    })
}

#[cfg(not(target_os = "macos"))]
fn open_in_plain_window(
    browser: ResolvedBrowser,
    _port: u16,
    _check_page: bool,
    _benchmark_window_size: BenchmarkWindowSize,
) -> Result<BrowserLaunchResult, AppError> {
    Err(AppError::not_found(
        format!("Prohlížeč {} není na této platformě podporován.", browser.name),
        "plain window launch is macOS only",
    ))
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
            false,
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
    fn auto_choice_prefers_chromium_and_falls_back_to_plain_windows() {
        let mut detected = platform::BrowserDetection {
            chrome_path: None,
            edge_path: None,
            brave_path: Some("/b".to_string()),
            arc_path: Some("/a".to_string()),
            safari_path: Some("/s".to_string()),
            platform: "macos".to_string(),
            stage_note: None,
        };
        let auto = |d: &platform::BrowserDetection| {
            resolve_from_detection(d.clone(), BrowserChoice::Auto, None).expect("auto")
        };
        assert_eq!(auto(&detected), ResolvedBrowser::chromium("Brave", "/b"));
        detected.brave_path = None;
        assert_eq!(auto(&detected), ResolvedBrowser::plain_window("Arc", "/a"));
        detected.arc_path = None;
        assert_eq!(auto(&detected), ResolvedBrowser::plain_window("Safari", "/s"));
        detected.safari_path = None;
        assert!(!auto(&detected).app_mode);
        detected.platform = "windows".to_string();
        assert!(resolve_from_detection(detected, BrowserChoice::Auto, None).is_err());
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
