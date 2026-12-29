//! macOS side of the platform layer. Everything that takes explicit paths is also
//! compiled for tests on other Unix systems.

use super::BrowserDetection;
use crate::error::AppError;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const OPEN_BIN: &str = "/usr/bin/open";
const SYSTEM_GIT: &str = "/usr/bin/git";

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub fn app_data_root_in(home: &Path) -> PathBuf {
    home.join("Library")
        .join("Application Support")
        .join("TidelandLauncher")
}

pub fn run_open(args: &[&OsStr], context_msg: &str) -> Result<(), AppError> {
    let output = Command::new(OPEN_BIN)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| AppError::io(context_msg, err))?;
    if output.status.success() {
        return Ok(());
    }
    Err(AppError::io(
        context_msg,
        String::from_utf8_lossy(&output.stderr).trim(),
    ))
}

// ── Browsers ────────────────────────────────────────────────────────────────

pub fn application_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/Applications")];
    if let Some(home) = home_dir() {
        dirs.push(home.join("Applications"));
    }
    // Safari lives on the sealed system volume in current macOS releases.
    dirs.push(PathBuf::from("/System/Applications"));
    dirs.push(PathBuf::from("/System/Cryptexes/App/System/Applications"));
    dirs
}

/// Chromium browsers resolve to their inner binary (needed for `--app` and
/// `--user-data-dir`), Arc and Safari to the bundle that is passed to `open -a`.
pub fn detect_browsers_in(app_dirs: &[PathBuf]) -> BrowserDetection {
    let bundle = |name: &str| {
        app_dirs
            .iter()
            .map(|dir| dir.join(name))
            .find(|path| path.is_dir())
    };
    let binary = |name: &str| {
        app_dirs
            .iter()
            .find_map(|dir| bundle_executable(&dir.join(name)))
            .map(|p| p.to_string_lossy().to_string())
    };
    let bundle_str = |name: &str| bundle(name).map(|p| p.to_string_lossy().to_string());

    BrowserDetection {
        chrome_path: binary("Google Chrome.app"),
        edge_path: binary("Microsoft Edge.app"),
        brave_path: binary("Brave Browser.app"),
        arc_path: bundle_str("Arc.app"),
        safari_path: bundle_str("Safari.app"),
        platform: "macos".to_string(),
        stage_note: None,
    }
}

pub fn is_app_bundle(path: &Path) -> bool {
    path.is_dir()
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
}

/// Main binary of an `.app`: the one named after the bundle, otherwise the only one present.
pub fn bundle_executable(bundle: &Path) -> Option<PathBuf> {
    let bin_dir = bundle.join("Contents").join("MacOS");
    let named = bin_dir.join(bundle.file_stem()?);
    if named.is_file() {
        return Some(named);
    }
    let mut files = fs::read_dir(&bin_dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_executable_file(path));
    let first = files.next()?;
    files.next().is_none().then_some(first)
}

// ── Command-line tools ──────────────────────────────────────────────────────

fn is_executable_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

pub fn find_in_path(search_path: &OsStr, program: &str) -> Option<PathBuf> {
    std::env::split_paths(search_path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(program))
        .find(|candidate| is_executable_file(candidate))
}

pub fn tool_search_path() -> OsString {
    let current = std::env::var_os("PATH").unwrap_or_default();
    build_tool_search_path(
        &current,
        home_dir().as_deref(),
        &["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"].map(PathBuf::from),
    )
}

/// Apps started from Finder only get `/usr/bin:/bin:/usr/sbin:/sbin`. Adds the package
/// manager directories, and Node version managers when no npm is reachable without them.
pub fn build_tool_search_path(
    current: &OsStr,
    home: Option<&Path>,
    package_dirs: &[PathBuf],
) -> OsString {
    let existing: Vec<PathBuf> = std::env::split_paths(current)
        .filter(|p| !p.as_os_str().is_empty())
        .collect();
    let mut dirs: Vec<PathBuf> = package_dirs
        .iter()
        .filter(|p| p.is_dir() && !existing.contains(p))
        .cloned()
        .collect();
    dirs.extend(existing);

    let has_npm = dirs.iter().any(|dir| is_executable_file(&dir.join("npm")));
    if let (false, Some(home)) = (has_npm, home) {
        if let Some(node_dir) = find_managed_node_dir(home) {
            dirs.insert(0, node_dir);
        }
    }
    std::env::join_paths(dirs).unwrap_or_else(|_| current.to_os_string())
}

fn find_managed_node_dir(home: &Path) -> Option<PathBuf> {
    let versioned = [
        (home.join(".nvm/versions/node"), "bin"),
        (home.join(".local/share/fnm/node-versions"), "installation/bin"),
        (
            home.join("Library/Application Support/fnm/node-versions"),
            "installation/bin",
        ),
    ];
    let fixed = [".volta/bin", ".asdf/shims", ".local/share/mise/shims"];

    versioned
        .iter()
        .find_map(|(root, suffix)| newest_node_dir(root, suffix))
        .or_else(|| {
            fixed
                .iter()
                .map(|dir| home.join(dir))
                .find(|dir| is_executable_file(&dir.join("npm")))
        })
}

fn newest_node_dir(root: &Path, suffix: &str) -> Option<PathBuf> {
    fs::read_dir(root)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let version: Vec<u32> = name
                .trim_start_matches('v')
                .split('.')
                .map(|part| part.parse().ok())
                .collect::<Option<_>>()?;
            let dir = entry.path().join(suffix);
            is_executable_file(&dir.join("npm")).then_some((version, dir))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, dir)| dir)
}

pub fn git_ready() -> bool {
    static READY: OnceLock<()> = OnceLock::new();
    if READY.get().is_some() {
        return true;
    }
    let ready = match find_in_path(&tool_search_path(), "git") {
        None => false,
        Some(git) if git == Path::new(SYSTEM_GIT) => Command::new("/usr/bin/xcode-select")
            .arg("-p")
            .stdin(Stdio::null())
            .output()
            .is_ok_and(|out| out.status.success()),
        Some(_) => true,
    };
    if ready {
        // Only success is cached, so a later Git installation is picked up without a restart.
        let _ = READY.set(());
    }
    ready
}

// ── Desktop shortcut ────────────────────────────────────────────────────────

pub fn create_desktop_command(version_id: &str, display_name: &str) -> Result<String, AppError> {
    let exe = std::env::current_exe().map_err(|err| {
        AppError::io("Nepodařilo se zjistit cestu ke spustitelnému souboru launcheru.", err)
    })?;
    let home = home_dir().ok_or_else(|| {
        AppError::not_found("Nepodařilo se určit složku Plocha.", "HOME is not set")
    })?;
    write_desktop_command(&home.join("Desktop"), &exe, version_id, display_name)
}

pub fn write_desktop_command(
    desktop: &Path,
    exe: &Path,
    version_id: &str,
    display_name: &str,
) -> Result<String, AppError> {
    // Neither location survives: a disk image gets ejected, a translocated path is random.
    if exe.starts_with("/Volumes") || exe.components().any(|c| c.as_os_str() == "AppTranslocation") {
        return Err(AppError::invalid_input(
            "Nejprve přesuňte Tideland Launcher do složky Aplikace, spusťte ho odtud a zástupce vytvořte znovu.",
            exe.display().to_string(),
        ));
    }
    if !desktop.is_dir() {
        return Err(AppError::not_found(
            "Složka Plocha nebyla nalezena.",
            desktop.display().to_string(),
        ));
    }

    let safe_name: String = display_name
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') { c } else { '_' })
        .take(80)
        .collect();
    let target = desktop.join(format!("Tideland - {}.command", safe_name.trim()));

    fs::write(&target, shortcut_script(exe, version_id))
        .and_then(|_| fs::set_permissions(&target, fs::Permissions::from_mode(0o755)))
        .map_err(|err| AppError::io("Vytvoření zástupce na ploše selhalo.", err))?;
    Ok(target.to_string_lossy().to_string())
}

fn shortcut_script(exe: &Path, version_id: &str) -> String {
    let launch_arg = shell_quote(&format!("--launch=version:{version_id}"));
    let bundle = exe
        .ancestors()
        .find(|p| p.extension().is_some_and(|ext| ext == "app"));
    // `-n` starts a second process, whose arguments the single-instance plugin forwards.
    let command = match bundle {
        Some(app) => format!(
            "exec {OPEN_BIN} -n -a {} --args {launch_arg}",
            shell_quote(&app.to_string_lossy())
        ),
        None => format!(
            "nohup {} {launch_arg} >/dev/null 2>&1 &",
            shell_quote(&exe.to_string_lossy())
        ),
    };
    format!("#!/bin/sh\n# Tideland Launcher\n{command}\n")
}

fn shell_quote(raw: &str) -> String {
    format!("'{}'", raw.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn make_executable(path: &Path) {
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, "#!/bin/sh\n").expect("write");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod");
    }

    #[test]
    fn data_root_is_in_application_support() {
        assert_eq!(
            app_data_root_in(Path::new("/Users/roman")),
            PathBuf::from("/Users/roman/Library/Application Support/TidelandLauncher")
        );
    }

    #[test]
    fn detects_chromium_binaries_and_open_only_bundles() {
        let dir = tempdir().expect("tempdir");
        let system = dir.path().join("Applications");
        let user = dir.path().join("home").join("Applications");
        let chrome = user.join("Google Chrome.app/Contents/MacOS/Google Chrome");
        let brave = system.join("Brave Browser.app/Contents/MacOS/Brave Browser");
        make_executable(&chrome);
        make_executable(&brave);
        make_executable(&system.join("Arc.app/Contents/MacOS/Arc"));

        let found = detect_browsers_in(&[system.clone(), user]);
        assert_eq!(found.chrome_path.as_deref(), chrome.to_str());
        assert_eq!(found.brave_path.as_deref(), brave.to_str());
        assert_eq!(found.arc_path.as_deref(), system.join("Arc.app").to_str());
        assert!(found.edge_path.is_none() && found.safari_path.is_none());
        assert_eq!(found.platform, "macos");
    }

    #[test]
    fn bundle_executable_falls_back_to_the_only_binary() {
        let dir = tempdir().expect("tempdir");
        let bundle = dir.path().join("My Browser.app");
        let bin = bundle.join("Contents/MacOS/other-name");
        make_executable(&bin);
        assert!(is_app_bundle(&bundle));
        assert_eq!(bundle_executable(&bundle), Some(bin));
        make_executable(&bundle.join("Contents/MacOS/second"));
        assert_eq!(bundle_executable(&bundle), None);
    }

    #[test]
    fn search_path_adds_newest_managed_node_only_when_npm_is_missing() {
        let dir = tempdir().expect("tempdir");
        let home = dir.path().join("home");
        let old = home.join(".nvm/versions/node/v9.11.0/bin");
        let new = home.join(".nvm/versions/node/v22.4.1/bin");
        make_executable(&old.join("npm"));
        make_executable(&new.join("npm"));
        let brew = dir.path().join("brew");
        fs::create_dir_all(&brew).expect("mkdir");
        let base = dir.path().join("base");
        let current = base.as_os_str();

        let path = build_tool_search_path(current, Some(&home), std::slice::from_ref(&brew));
        let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
        assert_eq!(dirs, vec![new.clone(), brew.clone(), base.clone()]);
        assert_eq!(find_in_path(&path, "npm"), Some(new.join("npm")));

        make_executable(&brew.join("npm"));
        let path = build_tool_search_path(current, Some(&home), std::slice::from_ref(&brew));
        assert_eq!(find_in_path(&path, "npm"), Some(brew.join("npm")));
        assert_eq!(std::env::split_paths(&path).count(), 2);
    }

    #[test]
    fn desktop_command_is_executable_and_quotes_paths() {
        let dir = tempdir().expect("tempdir");
        let exe = Path::new("/Users/o'neil/Apps/Tideland Launcher.app/Contents/MacOS/tideland-launcher");
        let created = write_desktop_command(dir.path(), exe, "main-abc1234", "Větev/main").expect("create");
        assert!(created.ends_with("Tideland - Větev_main.command"));
        let mode = fs::metadata(&created).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
        let script = fs::read_to_string(&created).expect("read");
        assert!(script.starts_with("#!/bin/sh\n"));
        assert!(script.contains(
            r"open -n -a '/Users/o'\''neil/Apps/Tideland Launcher.app' --args '--launch=version:main-abc1234'"
        ));
    }

    #[test]
    fn desktop_command_rejects_temporary_app_locations() {
        let dir = tempdir().expect("tempdir");
        for exe in [
            "/Volumes/Tideland Launcher/Tideland Launcher.app/Contents/MacOS/tideland-launcher",
            "/private/var/folders/x/T/AppTranslocation/1/d/Tideland Launcher.app/Contents/MacOS/tideland-launcher",
        ] {
            assert!(write_desktop_command(dir.path(), Path::new(exe), "a", "A").is_err());
        }
    }
}
