mod backups;
mod benchmarks;
mod branches;
mod browser;
mod changelog;
mod config;
mod dev_mode;
mod error;
mod finder;
mod platform;
mod server;
mod versions;

use backups::{delete_backup, export_backup, import_backup, list_backups, SaveBackupEntry};
use base64::Engine;
use branches::{
    check_updates, list_remote_branches, start_branch_snapshot_build, start_tag_snapshot_build,
    BranchBuildContext, RemoteBranchInfo, UpdateCaches, UpdateCheckResult,
};
use browser::{launch_browser_app_with_tracker, BrowserLaunchResult, BrowserTracker};
use changelog::{
    is_allowed_tideland_github_url, parse_changelog_text, preview_release_notes, read_dev_changelog,
    StructuredChangelog,
};
use config::{
    effective_port_for_source, load_config_from_path, save_config_atomic, LauncherConfig,
};
use dev_mode::{
    cancel_dev_build, inspect_dev_repo, start_dev_build, validate_dev_repo_dir, ActiveBuildHandle,
    DevRepoStatus,
};
use error::AppError;
use platform::BrowserDetection;
use serde::{Deserialize, Serialize};
use server::{start_server, ServerHandle, ServerStatus};
use std::collections::VecDeque;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, RunEvent, State,
};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;
use tokio::sync::{Mutex as AsyncMutex, RwLock as AsyncRwLock};
use versions::{
    build_storage_usage_stats, check_free_disk_space_for_build,
    cleanup_obsolete_branch_versions, cleanup_unpinned_versions,
    compute_detailed_storage_sizes, create_baseline_manifest, delete_installed_version,
    download_github_release_asset, fetch_github_releases, import_zip_build,
    list_installed_versions, preview_obsolete_branch_versions, record_version_play_start, record_version_playtime,
    replace_version_dist_preserving_meta, set_version_pinned, update_version_meta,
    verify_version_integrity, CleanupSummary, DetailedStorageSizes, GithubReleaseInfo,
    InstalledVersion, IntegrityReport, StorageUsageStats, VersionSource,
};

const MAX_LOG_ENTRIES: usize = 500;
const MAX_BACKDROP_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LauncherUpdaterInfo {
    latest_tag: String,
    html_url: String,
    update_available: bool,
    release_notes: String,
    installer_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LauncherUpdaterProgress {
    downloaded_bytes: usize,
    total_bytes: Option<u64>,
    finished: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: u64,
    pub timestamp: String,
    pub level: String, // "info" | "warn" | "error" | "build"
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherSnapshot {
    pub launcher_version: String,
    pub config: LauncherConfig,
    pub effective_port: u16,
    pub server: ServerStatus,
    pub dev_status: DevRepoStatus,
    pub versions: Vec<InstalledVersion>,
    pub backups: Vec<SaveBackupEntry>,
    pub browsers: BrowserDetection,
    pub changelog: Option<StructuredChangelog>,
    pub build_running: bool,
    pub data_dir: String,
    pub isolated_profile_dir: String,
    pub storage: StorageUsageStats,
    pub last_updates: Option<UpdateCheckResult>,
    pub config_warning: Option<String>,
    /// The build outside of the library is still there and playable.
    pub external_ready: bool,
}

struct LogStore {
    next_id: u64,
    entries: VecDeque<LogEntry>,
}

pub struct AppState {
    pub app_data_dir: PathBuf,
    pub config_path: PathBuf,
    pub config: Arc<Mutex<LauncherConfig>>,
    pub initial_warning: Mutex<Option<String>>,
    pub server: Arc<AsyncMutex<Option<ServerHandle>>>,
    pub active_build: Arc<AsyncMutex<Option<ActiveBuildHandle>>>,
    pub launcher_update_lock: Arc<AsyncRwLock<()>>,
    pub update_caches: UpdateCaches,
    pub last_updates: Arc<AsyncMutex<Option<UpdateCheckResult>>>,
    pub cached_dir_sizes: Arc<Mutex<Option<DetailedStorageSizes>>>,
    pub active_play_session: Arc<Mutex<Option<(String, std::time::Instant)>>>,
    pub active_browser_pid: Arc<Mutex<Option<u32>>>,
    pub isolated_browser_pids: Arc<Mutex<Vec<u32>>>,
    pub quitting: Arc<AtomicBool>,
    logs: Arc<Mutex<LogStore>>,
}

fn try_launcher_operation_guard(
    lock: &AsyncRwLock<()>,
) -> Result<tokio::sync::RwLockReadGuard<'_, ()>, AppError> {
    lock.try_read().map_err(|_| {
        AppError::conflict(
            "Probíhá aktualizace launcheru. Zkuste akci znovu po jejím dokončení.",
            "launcher update write lock is held",
        )
    })
}

fn try_launcher_update_guard(
    lock: &AsyncRwLock<()>,
) -> Result<tokio::sync::RwLockWriteGuard<'_, ()>, AppError> {
    lock.try_write().map_err(|_| {
        AppError::conflict(
            "Počkejte na dokončení aktivního stahování, sestavování nebo jiné operace launcheru a zkuste aktualizaci znovu.",
            "launcher operation read lock is held",
        )
    })
}

impl AppState {
    fn initialize() -> Result<Self, AppError> {
        let default_data_dir = platform::app_data_root()?;
        let default_config_path = default_data_dir.join("config.json");
        let preloaded = load_config_from_path(&default_config_path);

        let mut custom_dir_warn: Option<String> = None;
        let app_data_dir = if let Some(ref custom_raw) = preloaded.config.custom_data_dir {
            match crate::config::validate_custom_data_dir(custom_raw) {
                Ok(valid_dir) => valid_dir,
                Err(err) => {
                    custom_dir_warn = Some(format!(
                        "Vlastní datová složka '{}' není dostupná ({}), použit výchozí adresář.",
                        custom_raw, err.message
                    ));
                    default_data_dir.clone()
                }
            }
        } else {
            default_data_dir.clone()
        };

        fs::create_dir_all(&app_data_dir)
            .and_then(|_| fs::create_dir_all(app_data_dir.join("versions")))
            .and_then(|_| fs::create_dir_all(app_data_dir.join("save-backups")))
            .and_then(|_| fs::create_dir_all(app_data_dir.join("browser-profiles")))
            .and_then(|_| fs::create_dir_all(app_data_dir.join("git-cache")))
            .map_err(|err| {
                AppError::io("Nepodařilo se připravit datovou složku launcheru.", err)
            })?;

        let config_path = app_data_dir.join("config.json");
        let loaded = if app_data_dir == default_data_dir {
            preloaded
        } else if config_path.is_file() {
            load_config_from_path(&config_path)
        } else {
            let _ = save_config_atomic(&config_path, &preloaded.config);
            preloaded
        };

        let mut initial_logs = VecDeque::with_capacity(MAX_LOG_ENTRIES);
        let mut next_id = 1u64;
        initial_logs.push_back(LogEntry {
            id: next_id,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            level: "info".to_string(),
            message: format!(
                "Tideland Launcher v{} inicializován ({})",
                platform::LAUNCHER_VERSION,
                app_data_dir.display()
            ),
        });
        next_id += 1;

        if let Some(warn) = custom_dir_warn {
            initial_logs.push_back(LogEntry {
                id: next_id,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                level: "warn".to_string(),
                message: warn,
            });
            next_id += 1;
        }

        if let Some(warn) = &loaded.warning {
            initial_logs.push_back(LogEntry {
                id: next_id,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                level: "warn".to_string(),
                message: warn.clone(),
            });
            next_id += 1;
        }

        Ok(Self {
            app_data_dir,
            config_path,
            config: Arc::new(Mutex::new(loaded.config)),
            initial_warning: Mutex::new(loaded.warning),
            server: Arc::new(AsyncMutex::new(None)),
            active_build: Arc::new(AsyncMutex::new(None)),
            launcher_update_lock: Arc::new(AsyncRwLock::new(())),
            update_caches: UpdateCaches::default(),
            last_updates: Arc::new(AsyncMutex::new(None)),
            cached_dir_sizes: Arc::new(Mutex::new(None)),
            active_play_session: Arc::new(Mutex::new(None)),
            active_browser_pid: Arc::new(Mutex::new(None)),
            isolated_browser_pids: Arc::new(Mutex::new(Vec::new())),
            quitting: Arc::new(AtomicBool::new(false)),
            logs: Arc::new(Mutex::new(LogStore {
                next_id,
                entries: initial_logs,
            })),
        })
    }

    fn browser_running(&self) -> bool {
        self.active_browser_pid.lock().is_ok_and(|g| g.is_some())
            || self.isolated_browser_pids.lock().is_ok_and(|g| !g.is_empty())
    }

    /// Closes windows that use a launcher-owned profile. A browser with the user's own
    /// profile is never touched, because that would close all of their tabs.
    fn close_isolated_browsers(&self) {
        if let Ok(pids) = self.isolated_browser_pids.lock() {
            for pid in pids.iter() {
                platform::request_process_quit(*pid);
            }
        }
    }

    pub fn invalidate_storage_cache(&self) {
        if let Ok(mut guard) = self.cached_dir_sizes.lock() {
            *guard = None;
        }
    }

    pub fn versions_dir(&self) -> PathBuf {
        self.app_data_dir.join("versions")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.app_data_dir.join("save-backups")
    }

    pub fn git_cache_dir(&self) -> PathBuf {
        self.app_data_dir.join("git-cache")
    }

    pub fn isolated_profile_dir(&self) -> PathBuf {
        self.app_data_dir.join("browser-profiles").join("isolated")
    }

    fn append_log(&self, app: Option<&AppHandle>, level: &str, message: &str) {
        let entry = {
            let Ok(mut store) = self.logs.lock() else {
                return;
            };
            let id = store.next_id;
            store.next_id += 1;
            let item = LogEntry {
                id,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                level: level.to_string(),
                message: message.to_string(),
            };
            if store.entries.len() >= MAX_LOG_ENTRIES {
                store.entries.pop_front();
            }
            store.entries.push_back(item.clone());
            item
        };
        if let Some(app_handle) = app {
            let _ = app_handle.emit("launcher-log", entry);
        }
    }

    fn build_log_sink(&self, app: &AppHandle) -> Arc<dyn Fn(&str, &str) + Send + Sync> {
        let logs_arc = self.logs.clone();
        let app_for_log = app.clone();
        Arc::new(move |level: &str, line: &str| {
            let entry = {
                let Ok(mut store) = logs_arc.lock() else {
                    return;
                };
                let id = store.next_id;
                store.next_id += 1;
                let item = LogEntry {
                    id,
                    timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                    level: level.to_string(),
                    message: line.to_string(),
                };
                if store.entries.len() >= MAX_LOG_ENTRIES {
                    store.entries.pop_front();
                }
                store.entries.push_back(item.clone());
                item
            };
            let _ = app_for_log.emit("launcher-log", entry);
        })
    }
}

fn read_config_clone(state: &AppState) -> Result<LauncherConfig, AppError> {
    state
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| AppError::new("LOCK_ERROR", "Chyba přístupu ke konfiguraci.", "Mutex poisoned"))
}

fn is_version_dev_channel(ver: &InstalledVersion) -> bool {
    ver.branch
        .as_deref()
        .map(|b| b.starts_with("dev/"))
        .unwrap_or(false)
}

fn compute_effective_port(config: &LauncherConfig, versions: &[InstalledVersion]) -> u16 {
    let is_dev_channel = if config.active_source == "dev" {
        true
    } else if let Some(id) = config.active_source.strip_prefix("version:") {
        versions
            .iter()
            .find(|v| v.id == id)
            .map(is_version_dev_channel)
            .unwrap_or(false)
    } else {
        false
    };
    if let Some(ver_id) = config.active_source.strip_prefix("version:") {
        if let Some(&custom_port) = config.version_ports.get(ver_id) {
            return custom_port;
        }
    }
    effective_port_for_source(config, is_dev_channel)
}

fn resolve_active_source_dirs(
    versions_dir: &Path,
    config: &LauncherConfig,
) -> Result<(String, String, PathBuf, bool), AppError> {
    if config.active_source == "dev" {
        if !config.developer_mode {
            return Err(AppError::invalid_input(
                "Lokální dev build vyžaduje režim pro vývojáře. Nainstalujte verzi v Knihovně verzí nebo zapněte režim pro vývojáře.",
                "developerMode blocks activeSource=dev",
            ));
        }
        if config.friend_mode {
            return Err(AppError::invalid_input(
                "V režimu pro kamaráda není spouštění lokálního dev repozitáře povoleno. Vyberte nainstalovanou verzi v Knihovně verzí.",
                "friendMode blocks activeSource=dev",
            ));
        }
        let repo_str = config
            .dev_repo_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                AppError::not_found(
                    "Není vybraná složka dev repozitáře Tideland. Nastavte ji v Nastavení nebo zvolte nainstalovanou verzi.",
                    "devRepoPath is None",
                )
            })?;
        let repo_path = PathBuf::from(repo_str);
        validate_dev_repo_dir(&repo_path)?;
        let dist_dir = repo_path.join("dist");
        if !dist_dir.join("index.html").is_file() {
            return Err(AppError::not_found(
                "Dev build zatím nebyl sestaven (chybí dist/index.html). V Nastavení klikněte na Sestavit.",
                dist_dir.display().to_string(),
            ));
        }
        return Ok((
            "dev".to_string(),
            "Dev build (lokální repozitář)".to_string(),
            dist_dir,
            true,
        ));
    }

    if config.active_source == "external" {
        let dir = PathBuf::from(config.external_game_path.as_deref().unwrap_or_default());
        if !finder::is_game_folder(&dir) {
            return Err(AppError::not_found(
                "Vybraná složka se hrou už neexistuje. Vyhledej hru znovu v Knihovně verzí.",
                dir.display().to_string(),
            ));
        }
        return Ok(("external".to_string(), "Hra ze složky v počítači".to_string(), dir, false));
    }

    let version_id = config
        .active_source
        .strip_prefix("version:")
        .ok_or_else(|| {
            AppError::invalid_input(
                "Neplatný aktivní zdroj hry.",
                config.active_source.clone(),
            )
        })?;

    let versions = list_installed_versions(versions_dir)?;
    let found = versions
        .into_iter()
        .find(|v| v.id == version_id)
        .ok_or_else(|| {
            AppError::not_found(
                "Vybraná verze hry už v knihovně není dostupná.",
                version_id.to_string(),
            )
        })?;

    let is_dev_branch = is_version_dev_channel(&found);
    Ok((
        format!("version:{}", found.id),
        format!("{} ({})", found.name, found.version),
        PathBuf::from(found.dist_path),
        is_dev_branch,
    ))
}

fn resolve_active_source(
    state: &AppState,
    config: &LauncherConfig,
) -> Result<(String, String, PathBuf, bool), AppError> {
    resolve_active_source_dirs(&state.versions_dir(), config)
}

#[tauri::command]
async fn get_launcher_snapshot(state: State<'_, AppState>) -> Result<LauncherSnapshot, AppError> {
    let config = read_config_clone(&state)?;
    let mut server_status = {
        let guard = state.server.lock().await;
        guard
            .as_ref()
            .map(ServerHandle::status)
            .unwrap_or(ServerStatus {
                running: false,
                port: None,
                url: None,
                source_id: None,
                source_label: None,
                root_dir: None,
                started_at: None,
                browser_running: false,
            })
    };
    server_status.browser_running = state.browser_running();

    let dev_repo_path = config.dev_repo_path.clone();
    let external_path = config.external_game_path.clone();
    let active_source = config.active_source.clone();
    let friend_mode = config.friend_mode;
    let versions_dir = state.versions_dir();
    let backups_dir = state.backups_dir();
    let size_cache_arc = state.cached_dir_sizes.clone();

    let (dev_status, versions, backups, browsers, changelog, storage, external_ready) =
        tokio::task::spawn_blocking(move || -> Result<_, AppError> {
            let dev_status = if friend_mode && dev_repo_path.is_none() {
                inspect_dev_repo(None)
            } else {
                inspect_dev_repo(dev_repo_path.as_deref())
            };
            let versions = list_installed_versions(&versions_dir)?;
            let backups = list_backups(&backups_dir)?;
            let browsers = platform::detect_browsers()?;

            let cached_sizes = size_cache_arc.lock().ok().and_then(|g| *g);
            let sizes = match cached_sizes {
                Some(s) => s,
                None => {
                    let s = compute_detailed_storage_sizes(
                        versions_dir.parent().unwrap_or(&versions_dir),
                    );
                    if let Ok(mut guard) = size_cache_arc.lock() {
                        *guard = Some(s);
                    }
                    s
                }
            };
            let storage = build_storage_usage_stats(&versions, &active_source, sizes);

            let changelog = if active_source == "dev" {
                if !friend_mode && dev_status.valid {
                    dev_repo_path
                        .as_deref()
                        .and_then(|p| read_dev_changelog(Path::new(p)).ok().flatten())
                } else {
                    None
                }
            } else if let Some(ver_id) = active_source.strip_prefix("version:") {
                versions.iter().find(|v| v.id == ver_id).and_then(|ver| {
                    if let Some(snap) = ver.changelog_snapshot.as_deref() {
                        Some(parse_changelog_text(
                            snap,
                            &format!("Changelog ({})", ver.name),
                        ))
                    } else {
                        ver.release_notes
                            .as_deref()
                            .map(|notes| preview_release_notes(&ver.version, notes))
                    }
                })
            } else {
                None
            };

            let external_ready = external_path.is_some_and(|p| finder::is_game_folder(Path::new(&p)));
            Ok((dev_status, versions, backups, browsers, changelog, storage, external_ready))
        })
        .await
        .map_err(|err| AppError::io("Chyba při načítání stavu launcheru na pozadí.", err))??;

    let effective_port = compute_effective_port(&config, &versions);
    let build_running = state.active_build.lock().await.is_some();
    let last_updates = state.last_updates.lock().await.clone();
    let config_warning = state
        .initial_warning
        .lock()
        .ok()
        .and_then(|mut g| g.take());

    Ok(LauncherSnapshot {
        launcher_version: platform::LAUNCHER_VERSION.to_string(),
        config,
        effective_port,
        server: server_status,
        dev_status,
        versions,
        backups,
        browsers,
        changelog,
        build_running,
        data_dir: state.app_data_dir.to_string_lossy().to_string(),
        isolated_profile_dir: state.isolated_profile_dir().to_string_lossy().to_string(),
        storage,
        last_updates,
        config_warning,
        external_ready,
    })
}

#[tauri::command]
async fn update_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: LauncherConfig,
) -> Result<LauncherConfig, AppError> {
    let previous = read_config_clone(&state)?;
    save_config_atomic(&state.config_path, &config)?;
    {
        let mut guard = state.config.lock().map_err(|_| {
            AppError::new(
                "LOCK_ERROR",
                "Chyba při uložení konfigurace do paměti.",
                "Mutex poisoned",
            )
        })?;
        *guard = config.clone();
    }

    let active_port_changed = previous
        .active_source
        .strip_prefix("version:")
        .map(|vid| previous.version_ports.get(vid) != config.version_ports.get(vid))
        .unwrap_or(false);

    if previous.active_source != config.active_source
        || previous.port != config.port
        || previous.per_channel_port != config.per_channel_port
        || active_port_changed
    {
        flush_active_play_session(&state, Some(&app));
        let mut srv_guard = state.server.lock().await;
        if let Some(handle) = srv_guard.take() {
            let old_port = handle.port;
            handle.stop().await;
            state.append_log(
                Some(&app),
                "info",
                &format!("Server na portu {old_port} zastaven kvůli změně verze nebo portu."),
            );
        }
    }

    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Konfigurace uložena (zdroj={}, port={}, profil={:?}, kamarád={}).",
            config.active_source, config.port, config.profile_mode, config.friend_mode
        ),
    );

    Ok(config)
}

#[tauri::command]
async fn select_dev_repo(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<DevRepoStatus, AppError> {
    let trimmed = path.trim().to_string();
    let repo_path = PathBuf::from(&trimmed);
    validate_dev_repo_dir(&repo_path)?;

    let mut cfg = read_config_clone(&state)?;
    let previous_dev_path = cfg.dev_repo_path.clone();
    let active_is_dev = cfg.active_source == "dev";
    cfg.dev_repo_path = Some(trimmed.clone());
    save_config_atomic(&state.config_path, &cfg)?;
    {
        let mut guard = state.config.lock().map_err(|_| {
            AppError::new("LOCK_ERROR", "Chyba přístupu ke konfiguraci.", "Mutex poisoned")
        })?;
        *guard = cfg;
    }

    if active_is_dev && previous_dev_path.as_deref() != Some(trimmed.as_str()) {
        let mut srv_guard = state.server.lock().await;
        if let Some(handle) = srv_guard.take() {
            let old_port = handle.port;
            handle.stop().await;
            state.append_log(
                Some(&app),
                "info",
                &format!("Server na portu {old_port} zastaven kvůli změně dev repozitáře."),
            );
        }
    }

    state.append_log(
        Some(&app),
        "info",
        &format!("Nastaven dev repozitář Tideland: {trimmed}"),
    );

    tokio::task::spawn_blocking(move || inspect_dev_repo(Some(&trimmed)))
        .await
        .map_err(|err| AppError::io("Chyba při kontrole dev repozitáře.", err))
}

#[tauri::command]
async fn refresh_dev_status(state: State<'_, AppState>) -> Result<DevRepoStatus, AppError> {
    let cfg = read_config_clone(&state)?;
    let path = cfg.dev_repo_path;
    tokio::task::spawn_blocking(move || inspect_dev_repo(path.as_deref()))
        .await
        .map_err(|err| AppError::io("Chyba při obnovení stavu dev repozitáře.", err))
}

#[tauri::command]
async fn trigger_dev_build(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let cfg = read_config_clone(&state)?;
    if cfg.friend_mode {
        return Err(AppError::invalid_input(
            "V režimu pro kamaráda nelze sestavovat lokální dev repozitář.",
            "friendMode blocks dev build",
        ));
    }
    let repo_str = cfg
        .dev_repo_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::not_found(
                "Nejprve v Nastavení nebo na Hlavní obrazovce vyberte složku dev repozitáře Tideland.",
                "devRepoPath is None",
            )
        })?;

    let sink = state.build_log_sink(&app);
    start_dev_build(
        app,
        PathBuf::from(repo_str),
        state.active_build.clone(),
        sink,
    )
    .await
}

#[tauri::command]
async fn cancel_build(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    cancel_dev_build(&state.active_build).await?;
    state.append_log(Some(&app), "warn", "Požadováno zrušení běžícího buildu.");
    Ok(())
}

#[tauri::command]
async fn list_remote_branches_cmd() -> Result<Vec<RemoteBranchInfo>, AppError> {
    tokio::task::spawn_blocking(list_remote_branches)
        .await
        .map_err(|err| AppError::io("Chyba při načítání větví z GitHubu.", err))?
}

#[tauri::command]
#[cfg(target_os = "macos")]
fn can_update_launcher_cmd() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(app_bundle) = exe
        .ancestors()
        .find(|path| path.extension().is_some_and(|ext| ext == "app"))
    else {
        return false;
    };
    let Some(parent) = app_bundle.parent() else {
        return false;
    };
    let parent_text = parent.to_string_lossy();
    parent_text == "/Applications" || parent_text.ends_with("/Applications")
}

#[tauri::command]
#[cfg(target_os = "windows")]
fn can_update_launcher_cmd() -> bool {
    windows_installer_is_nsis()
}

#[tauri::command]
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn can_update_launcher_cmd() -> bool {
    true
}

#[tauri::command]
async fn check_signed_launcher_update_cmd(
    app: AppHandle,
) -> Result<Option<LauncherUpdaterInfo>, String> {
    let updater = app.updater().map_err(|error| error.to_string())?;
    let update = match updater.check().await {
        Ok(update) => update,
        Err(tauri_plugin_updater::Error::ReleaseNotFound) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let Some(update) = update else {
        return Ok(None);
    };
    Ok(Some(LauncherUpdaterInfo {
        latest_tag: format!("v{}", update.version),
        html_url: format!("https://github.com/rsvora-bit/Tideland-Launcher/releases/tag/v{}", update.version),
        update_available: true,
        release_notes: update.body.unwrap_or_default(),
        installer_url: update.download_url.to_string(),
    }))
}

#[tauri::command]
async fn install_signed_launcher_update_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let _update_guard = try_launcher_update_guard(&state.launcher_update_lock)
        .map_err(|error| error.message)?;
    if state.active_build.lock().await.is_some() {
        return Err("Aktualizaci launcheru nelze spustit během sestavování hry.".to_string());
    }
    if !can_update_launcher_cmd() {
        return Err(if cfg!(target_os = "macos") {
            "Přesuňte Tideland Launcher do složky Aplikace a spusťte jej znovu. Aktualizaci nelze provést z připojeného DMG nebo dočasného umístění.".to_string()
        } else {
            "Automatická aktualizace není pro tento typ instalace dostupná. Použijte stejný instalátor Windows, který jste původně použili.".to_string()
        });
    }
    if state.server.lock().await.is_some() || state.browser_running() {
        return Err("Před aktualizací zavřete hru a zastavte její server. Launcher běžící hru automaticky neukončuje.".to_string());
    }
    let updater = app.updater().map_err(|error| error.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "Aktualizace už není dostupná. Zkontrolujte vydání znovu.".to_string())?;
    let progress_app = app.clone();
    let mut downloaded = 0usize;
    let bytes = update
        .download(
            move |chunk_length, total_bytes| {
                downloaded = downloaded.saturating_add(chunk_length);
                let _ = progress_app.emit(
                    "launcher-update-progress",
                    LauncherUpdaterProgress {
                        downloaded_bytes: downloaded,
                        total_bytes,
                        finished: false,
                    },
                );
            },
            || {},
        )
        .await
        .map_err(|error| error.to_string())?;
    if state.active_build.lock().await.is_some() {
        return Err("Aktualizace launcheru byla zrušena, protože mezitím začalo sestavování hry.".to_string());
    }
    update.install(bytes).map_err(|error| error.to_string())?;
    let _ = app.emit(
        "launcher-update-progress",
        LauncherUpdaterProgress {
            downloaded_bytes: 0,
            total_bytes: None,
            finished: true,
        },
    );
    #[cfg(target_os = "macos")]
    {
        app.restart()
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(())
    }
}

#[cfg(target_os = "windows")]
fn windows_installer_is_nsis() -> bool {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    let paths = [
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
    ];
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let root = RegKey::predef(hive);
        for path in paths {
            let Ok(uninstall_root) = root.open_subkey(path) else {
                continue;
            };
            for name in uninstall_root.enum_keys().flatten() {
                let Ok(entry) = uninstall_root.open_subkey(name) else {
                    continue;
                };
                let display_name: String = entry.get_value("DisplayName").unwrap_or_default();
                if !display_name.eq_ignore_ascii_case("Tideland Launcher") {
                    continue;
                }
                let uninstall: String = entry.get_value("UninstallString").unwrap_or_default();
                return !uninstall.to_ascii_lowercase().contains("msiexec");
            }
        }
    }
    false
}

#[tauri::command]
async fn check_updates_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    force: bool,
    check_launcher_update: bool,
) -> Result<UpdateCheckResult, AppError> {
    let cfg = read_config_clone(&state)?;
    let versions_dir = state.versions_dir();
    let installed = tokio::task::spawn_blocking(move || list_installed_versions(&versions_dir))
        .await
        .map_err(|err| AppError::io("Chyba při čtení nainstalovaných verzí.", err))??;

    let res = check_updates(
        &state.app_data_dir,
        &cfg,
        &installed,
        &state.update_caches,
        force,
        check_launcher_update,
    )
    .await;

    {
        let mut guard = state.last_updates.lock().await;
        *guard = Some(res.clone());
    }

    if let Some(git_err) = &res.git_error {
        state.append_log(
            Some(&app),
            "warn",
            &format!("Varování při kontrole větví: {git_err}"),
        );
    }

    let pending_branches = res
        .branch_updates
        .iter()
        .filter(|b| b.update_available)
        .count();
    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Kontrola aktualizací dokončena (větví s aktualizací: {pending_branches}, releasů: {}).",
            res.releases.len()
        ),
    );
    Ok(res)
}

fn maybe_notify_build_result(app: &AppHandle, state: &AppState, title: &str, body: &str) {
    let notify_enabled = read_config_clone(state)
        .map(|c| c.notify_on_build_complete)
        .unwrap_or(false);
    if !notify_enabled {
        return;
    }
    let is_focused = app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false);
    if is_focused {
        return;
    }
    use tauri_plugin_notification::NotificationExt;
    let _ = app.notification().builder().title(title).body(body).show();
}

#[tauri::command]
async fn build_branch_snapshot_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    branch: String,
) -> Result<(), AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let sink = state.build_log_sink(&app);
    let build_ctx = BranchBuildContext {
        app_data_dir: state.app_data_dir.clone(),
        config_path: state.config_path.clone(),
        config_mutex: state.config.clone(),
        server_mutex: state.server.clone(),
        versions_root: state.versions_dir(),
        active_build: state.active_build.clone(),
        storage_cache: state.cached_dir_sizes.clone(),
        force_npm_ci: false,
        replace_slot_id: None,
    };
    let res = start_branch_snapshot_build(app.clone(), build_ctx, branch.clone(), sink).await;
    match &res {
        Ok(()) => maybe_notify_build_result(
            &app,
            &state,
            "Tideland Launcher",
            &format!("Build větve {branch} byl dokončen."),
        ),
        Err(err) => maybe_notify_build_result(
            &app,
            &state,
            "Tideland Launcher — chyba buildu",
            &err.message,
        ),
    }
    res
}

#[tauri::command]
async fn build_tag_snapshot_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    tag: String,
    release_name: String,
    release_notes: Option<String>,
) -> Result<(), AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let sink = state.build_log_sink(&app);
    let build_ctx = BranchBuildContext {
        app_data_dir: state.app_data_dir.clone(),
        config_path: state.config_path.clone(),
        config_mutex: state.config.clone(),
        server_mutex: state.server.clone(),
        versions_root: state.versions_dir(),
        active_build: state.active_build.clone(),
        storage_cache: state.cached_dir_sizes.clone(),
        force_npm_ci: false,
        replace_slot_id: None,
    };
    let res = start_tag_snapshot_build(
        app.clone(),
        build_ctx,
        tag.clone(),
        release_name,
        release_notes,
        sink,
    )
    .await;
    match &res {
        Ok(()) => maybe_notify_build_result(
            &app,
            &state,
            "Tideland Launcher",
            &format!("Instalace vydání {tag} byla dokončena."),
        ),
        Err(err) => maybe_notify_build_result(
            &app,
            &state,
            "Tideland Launcher — chyba instalace",
            &err.message,
        ),
    }
    res
}

async fn ensure_server_running_inner(
    app: &AppHandle,
    state: &AppState,
    config: &LauncherConfig,
) -> Result<(ServerStatus, u16), AppError> {
    // Caller holds a shared operation guard. The updater's exclusive guard prevents server starts.
    let (source_id, source_label, dist_dir, is_dev_channel) =
        resolve_active_source(state, config)?;
    let port = if let Some(ver_id) = config.active_source.strip_prefix("version:") {
        config
            .version_ports
            .get(ver_id)
            .copied()
            .unwrap_or_else(|| effective_port_for_source(config, is_dev_channel))
    } else {
        effective_port_for_source(config, is_dev_channel)
    };
    let canon_dist = fs::canonicalize(&dist_dir).map_err(|err| {
        AppError::io("Nepodařilo se zkanonikalizovat složku buildu.", err)
    })?;

    let mut srv_guard = state.server.lock().await;
    if let Some(existing) = srv_guard.as_ref() {
        if existing.port == port
            && existing.source_id == source_id
            && existing.root_dir == canon_dist
        {
            return Ok((existing.status(), port));
        }
        if let Some(old) = srv_guard.take() {
            let old_port = old.port;
            old.stop().await;
            state.append_log(
                Some(app),
                "info",
                &format!("Předchozí server na portu {old_port} byl zastaven."),
            );
        }
    }

    let handle = start_server(canon_dist, port, source_id, source_label.clone()).await?;
    let status = handle.status();
    *srv_guard = Some(handle);
    state.append_log(
        Some(app),
        "info",
        &format!(
            "Lokální HTTP server spuštěn na http://127.0.0.1:{port}/ ({source_label})"
        ),
    );
    Ok((status, port))
}

#[tauri::command]
async fn start_server_only(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ServerStatus, AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let cfg = read_config_clone(&state)?;
    let (status, _) = ensure_server_running_inner(&app, &state, &cfg).await?;
    Ok(status)
}

fn flush_active_play_session(state: &AppState, app: Option<&AppHandle>) {
    let session = state
        .active_play_session
        .lock()
        .ok()
        .and_then(|mut g| g.take());
    if let Some((ver_id, started)) = session {
        let secs = started.elapsed().as_secs();
        if secs > 0 {
            if let Err(err) = record_version_playtime(&state.versions_dir(), &ver_id, secs) {
                state.append_log(
                    app,
                    "warn",
                    &format!("Nepodařilo se zapsat herní čas pro {ver_id}: {}", err.message),
                );
            }
        }
    }
}

#[tauri::command]
async fn stop_server(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ServerStatus, AppError> {
    flush_active_play_session(&state, Some(&app));
    {
        let mut srv_guard = state.server.lock().await;
        if let Some(handle) = srv_guard.take() {
            let port = handle.port;
            handle.stop().await;
            state.append_log(
                Some(&app),
                "info",
                &format!("Server na portu {port} byl zastaven a port uvolněn."),
            );
        }
    }
    let cfg = read_config_clone(&state)?;
    if cfg.may_remove_old_builds() {
        let versions_dir = state.versions_dir();
        let preserve_ids = selected_version_ids(&cfg);
        match tokio::task::spawn_blocking(move || {
            cleanup_obsolete_branch_versions(&versions_dir, &preserve_ids, None, None)
        })
        .await
        {
            Ok(Ok(removed)) if removed.deleted_count > 0 => state.append_log(
                Some(&app),
                "info",
                &format!(
                    "Po zastavení hry odstraněno {} starších nepřipnutých instalací sledovaných větví.",
                    removed.deleted_count
                ),
            ),
            Ok(Ok(_)) => {}
            Ok(Err(err)) => state.append_log(
                Some(&app),
                "warn",
                &format!("Úklid starších instalací se nezdařil: {}", err.message),
            ),
            Err(err) => state.append_log(
                Some(&app),
                "warn",
                &format!("Úklid starších instalací se nezdařil: {err}"),
            ),
        }
    }
    Ok(ServerStatus {
        running: false,
        port: None,
        url: None,
        source_id: None,
        source_label: None,
        root_dir: None,
        started_at: None,
        browser_running: state.browser_running(),
    })
}

/// Keeps the source asked for on the command line, but only when it can really be played.
fn store_playable_selection(state: &AppState, cfg: &LauncherConfig) {
    if resolve_active_source(state, cfg).is_err() {
        return;
    }
    let _ = save_config_atomic(&state.config_path, cfg);
    if let Ok(mut guard) = state.config.lock() {
        *guard = cfg.clone();
    }
}

/// Starts the game for callers without a window of their own (tray, command line). A failure is logged and the launcher shown.
async fn launch_or_report(app: &AppHandle, state: &AppState, cfg: &LauncherConfig) {
    if let Err(err) = launch_resolved_game(app, state, cfg, LaunchPage::Game).await {
        state.append_log(Some(app), "error", &format!("Hru nelze spustit: {}", err.message));
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LaunchPage {
    Game,
    /// Without the frame limit, in a profile of its own: a browser that already runs ignores new switches.
    Benchmark,
    /// The page that checks graphics and storage of the very browser and profile the game uses.
    BrowserCheck,
}

async fn launch_resolved_game(
    app: &AppHandle,
    state: &AppState,
    cfg: &LauncherConfig,
    page: LaunchPage,
) -> Result<BrowserLaunchResult, AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let (_server, port) = ensure_server_running_inner(app, state, cfg).await?;

    let active_profile_id = cfg
        .active_source
        .strip_prefix("version:")
        .and_then(|vid| cfg.version_profiles.get(vid))
        .cloned()
        .unwrap_or_else(|| cfg.default_profile_id.clone());

    let (eff_profile_mode, eff_profile_dir_name) = cfg
        .browser_profiles
        .iter()
        .find(|p| p.id == active_profile_id)
        .map(|p| (p.mode, Some(p.id.as_str())))
        .unwrap_or((cfg.profile_mode, None));
    let benchmark = page == LaunchPage::Benchmark;
    let (eff_profile_mode, eff_profile_dir_name) = if benchmark {
        (config::ProfileMode::Isolated, Some("benchmark"))
    } else {
        (eff_profile_mode, eff_profile_dir_name)
    };

    let result = match launch_browser_app_with_tracker(
        &state.app_data_dir,
        port,
        page == LaunchPage::BrowserCheck,
        cfg.browser_choice,
        cfg.custom_browser_path.as_deref(),
        eff_profile_mode,
        eff_profile_dir_name,
        benchmark || cfg.benchmark_unbounded_fps,
        benchmark || cfg.benchmark_disable_vsync,
        cfg.benchmark_window_size,
        BrowserTracker {
            active_pid: state.active_browser_pid.clone(),
            isolated_pids: state.isolated_browser_pids.clone(),
        },
    ) {
        Ok(res) => res,
        Err(err) => {
            let mut srv_guard = state.server.lock().await;
            if let Some(handle) = srv_guard.take() {
                handle.stop().await;
            }
            return Err(err);
        }
    };

    if eff_profile_mode != result.profile_mode {
        state.append_log(
            Some(app),
            "warn",
            &format!(
                "{} nepodporuje režim --app ani oddělený profil. Hra se otevřela v běžném okně a savy zůstanou v profilu tohoto prohlížeče.",
                result.browser_name
            ),
        );
    }

    if let Some(ver_id) = cfg.active_source.strip_prefix("version:").filter(|_| page == LaunchPage::Game) {
        flush_active_play_session(state, Some(app));
        if let Err(err) = record_version_play_start(&state.versions_dir(), ver_id) {
            state.append_log(
                Some(app),
                "warn",
                &format!("Nepodařilo se zapsat spuštění verze {ver_id}: {}", err.message),
            );
        } else if let Ok(mut g) = state.active_play_session.lock() {
            *g = Some((ver_id.to_string(), std::time::Instant::now()));
        }
    }

    state.append_log(
        Some(app),
        "info",
        &if result.pid == 0 {
            format!("Hra otevřena v prohlížeči {} na {}.", result.browser_name, result.url)
        } else { format!(
            "Spuštěn {} (PID {}) v režimu --app={} (profil: {:?}, FPS bez limitu: {}, bez VSync: {}, okno: {:?}).",
            result.browser_name,
            result.pid,
            result.url,
            result.profile_mode,
            result.benchmark_unbounded_fps,
            result.benchmark_disable_vsync,
            result.benchmark_window_size
        ) },
    );
    Ok(result)
}

fn validate_launch_target(target: &str, friend_mode: bool) -> Option<String> {
    let trimmed = target.trim();
    if trimmed == "dev" {
        if friend_mode {
            None
        } else {
            Some("dev".to_string())
        }
    } else if let Some(vid) = trimmed.strip_prefix("version:") {
        if config::is_safe_identifier(vid) {
            Some(trimmed.to_string())
        } else {
            None
        }
    } else {
        None
    }
}

#[tauri::command]
async fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
    benchmark: Option<bool>,
) -> Result<BrowserLaunchResult, AppError> {
    let cfg = read_config_clone(&state)?;
    let page = if benchmark.unwrap_or(false) { LaunchPage::Benchmark } else { LaunchPage::Game };
    launch_resolved_game(&app, &state, &cfg, page).await
}

#[tauri::command]
async fn open_browser_check_cmd(app: AppHandle, state: State<'_, AppState>) -> Result<BrowserLaunchResult, AppError> {
    let cfg = read_config_clone(&state)?;
    launch_resolved_game(&app, &state, &cfg, LaunchPage::BrowserCheck).await
}

/// Searches only when asked: on macOS the system asks for access to each of these folders.
#[tauri::command]
async fn find_games_cmd(app: AppHandle, state: State<'_, AppState>) -> Result<finder::FinderReport, AppError> {
    let cfg = read_config_clone(&state)?;
    let paths = app.path();
    let mut roots: Vec<PathBuf> = [paths.download_dir(), paths.desktop_dir(), paths.document_dir()]
        .into_iter()
        .flatten()
        .collect();
    roots.extend(cfg.game_scan_dirs.iter().map(PathBuf::from));
    let mut excluded = vec![state.app_data_dir.clone(), state.versions_dir()];
    excluded.extend(cfg.dev_repo_path.as_deref().filter(|p| !p.trim().is_empty()).map(PathBuf::from));
    tokio::task::spawn_blocking(move || finder::find_games(&roots, &excluded))
        .await
        .map_err(|err| AppError::io("Hledání hry v počítači selhalo.", err))
}

#[tauri::command]
async fn import_found_game_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    name: String,
) -> Result<InstalledVersion, AppError> {
    let versions_dir = state.versions_dir();
    let installed = tokio::task::spawn_blocking(move || {
        let found = finder::checked_game_path(&path)?;
        if found.is_dir() {
            versions::import_game_folder(&found, &versions_dir, name)
        } else {
            versions::import_version_bundle(&found, &versions_dir)
        }
    })
    .await
    .map_err(|err| AppError::io("Chyba při importu nalezené hry.", err))??;
    state.invalidate_storage_cache();
    state.append_log(Some(&app), "info", &format!("Naimportována nalezená hra {} (ID {}).", installed.name, installed.id));
    Ok(installed)
}

#[tauri::command]
async fn show_found_game_cmd(path: String) -> Result<(), AppError> {
    let found = finder::checked_game_path(&path)?;
    let dir = if found.is_dir() { found.as_path() } else { found.parent().unwrap_or(&found) };
    platform::open_in_file_manager(dir)
}

/// Commits that came to the selected branch build since this branch was played last.
#[tauri::command]
async fn changes_since_played_cmd(
    state: State<'_, AppState>,
    version_id: String,
) -> Result<Vec<branches::BranchCommitSummary>, AppError> {
    let versions_dir = state.versions_dir();
    let data_dir = state.app_data_dir.clone();
    tokio::task::spawn_blocking(move || {
        let versions = list_installed_versions(&versions_dir)?;
        let Some((branch, commit)) = versions
            .into_iter()
            .find(|v| v.id == version_id)
            .and_then(|v| v.branch.zip(v.commit_sha))
        else {
            return Ok(Vec::new());
        };
        match versions::last_played_commit(&versions_dir, &branch) {
            Some(played) => branches::commits_between(&data_dir, &played, &commit),
            None => Ok(Vec::new()),
        }
    })
    .await
    .map_err(|err| AppError::io("Chyba při čtení změn od posledního hraní.", err))?
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallerCheck {
    ok: bool,
    file_name: String,
    version: String,
}

/// Name of the release file for a downloaded one. Browsers add things like ` (1)` and may put a space for the dot.
fn installer_asset(file_name: &str) -> Option<(String, String)> {
    let rest = file_name.replace(' ', ".");
    let rest = rest.strip_prefix("Tideland.Launcher_")?;
    let (version, kind) = rest.split_once('_')?;
    if version.split('.').count() != 3 || !version.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let suffix = [("x64-setup", ".exe"), ("x64_en-US", ".msi"), ("universal", ".dmg")]
        .into_iter()
        .find(|(start, end)| kind.starts_with(start) && kind.ends_with(end))?;
    Some((version.to_string(), format!("Tideland.Launcher_{version}_{}{}", suffix.0, suffix.1)))
}

#[tauri::command]
async fn verify_installer_cmd(path: String) -> Result<InstallerCheck, AppError> {
    let file = PathBuf::from(path.trim());
    let name = file.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
    let (version, asset) = installer_asset(&name).ok_or_else(|| {
        AppError::invalid_input(
            "Tohle není instalátor Tideland Launcheru, nebo byl přejmenovaný. Název začíná Tideland.Launcher_ a číslem verze.",
            name.clone(),
        )
    })?;
    let url = format!("https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v{version}/{asset}.sha256");
    let failed = |detail: String| AppError::network(format!("Kontrolní součet verze {version} se nepodařilo stáhnout z GitHubu."), detail);
    let response = versions::github_download_client()?
        .get(&url)
        .timeout(std::time::Duration::from_secs(20))
        .send()
        .await
        .map_err(|err| failed(err.to_string()))?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(AppError::new(
            "CHECKSUM_MISSING",
            format!("Vydání {version} na GitHubu nemá kontrolní součet pro {name}. Soubor nejde ověřit, stáhni novější vydání."),
            url,
        ));
    }
    let response = response.error_for_status().map_err(|err| failed(err.to_string()))?;
    let text = response.text().await.map_err(|err| failed(err.to_string()))?;
    let expected = versions::parse_sha256_digest(text.split_whitespace().next()).ok_or_else(|| failed("no digest".to_string()))?;
    let actual = tokio::task::spawn_blocking(move || versions::sha256_file_hex(&file))
        .await
        .map_err(|err| AppError::io("Chyba při výpočtu SHA-256.", err))??;
    Ok(InstallerCheck { ok: actual.eq_ignore_ascii_case(&expected), file_name: name, version })
}

#[tauri::command]
async fn list_versions_cmd(state: State<'_, AppState>) -> Result<Vec<InstalledVersion>, AppError> {
    let dir = state.versions_dir();
    tokio::task::spawn_blocking(move || list_installed_versions(&dir))
        .await
        .map_err(|err| AppError::io("Chyba při načítání verzí.", err))?
}

#[tauri::command]
async fn import_zip_version(
    app: AppHandle,
    state: State<'_, AppState>,
    zip_path: String,
    custom_name: Option<String>,
) -> Result<InstalledVersion, AppError> {
    let path = PathBuf::from(zip_path.trim());
    let versions_dir = state.versions_dir();
    let asset_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(ToString::to_string);

    let installed = tokio::task::spawn_blocking(move || {
        import_zip_build(
            &path,
            &versions_dir,
            custom_name,
            None,
            VersionSource::Zip,
            None,
            asset_name,
            None,
        )
    })
    .await
    .map_err(|err| AppError::io("Chyba při rozbalování .zip buildu na pozadí.", err))??;

    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Naimportována verze {} (ID {}, {} B).",
            installed.name, installed.id, installed.size_bytes
        ),
    );
    Ok(installed)
}

#[tauri::command]
async fn set_version_pinned_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    pinned: bool,
) -> Result<InstalledVersion, AppError> {
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    let updated = tokio::task::spawn_blocking(move || {
        set_version_pinned(&versions_dir, &id_clone, pinned)
    })
    .await
    .map_err(|err| AppError::io("Chyba při změně připnutí verze.", err))??;

    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Verze {} {}.",
            id,
            if pinned { "připnuta" } else { "odepnuta" }
        ),
    );
    Ok(updated)
}

#[tauri::command]
async fn update_version_meta_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    custom_label: Option<String>,
    note: Option<String>,
) -> Result<InstalledVersion, AppError> {
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    let updated = tokio::task::spawn_blocking(move || {
        update_version_meta(&versions_dir, &id_clone, custom_label, note)
    })
    .await
    .map_err(|err| AppError::io("Chyba při úpravě metadat verze.", err))??;

    state.append_log(
        Some(&app),
        "info",
        &format!("Upraveny poznámky/název pro verzi {id}."),
    );
    Ok(updated)
}

fn selected_version_ids(cfg: &LauncherConfig) -> Vec<String> {
    cfg.active_source
        .strip_prefix("version:")
        .map(str::to_string)
        .into_iter()
        .collect()
}

/// Old builds waiting for the first confirmation. Empty when there is nothing to ask about.
#[tauri::command]
async fn preview_branch_cleanup_cmd(
    state: State<'_, AppState>,
) -> Result<Vec<InstalledVersion>, AppError> {
    let cfg = read_config_clone(&state)?;
    if !cfg.keep_only_latest_per_branch || cfg.branch_cleanup_confirmed {
        return Ok(Vec::new());
    }
    let active_root = {
        let guard = state.server.lock().await;
        guard.as_ref().map(|s| s.root_dir.clone())
    };
    let versions_dir = state.versions_dir();
    let preserve_ids = selected_version_ids(&cfg);
    tokio::task::spawn_blocking(move || {
        preview_obsolete_branch_versions(&versions_dir, &preserve_ids, active_root.as_deref())
    })
    .await
    .map_err(|err| AppError::io("Chyba při hledání starších buildů.", err))?
}

/// Deletes the builds shown in the dialog and allows the automatic cleanup from now on.
#[tauri::command]
async fn confirm_branch_cleanup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<CleanupSummary, AppError> {
    let summary = {
        // Held during the deletion, so no build can start running meanwhile.
        let guard = state.server.lock().await;
        let active_root = guard.as_ref().map(|s| s.root_dir.clone());
        let versions_dir = state.versions_dir();
        let preserve_ids = selected_version_ids(&read_config_clone(&state)?);
        tokio::task::spawn_blocking(move || {
            cleanup_obsolete_branch_versions(
                &versions_dir,
                &preserve_ids,
                active_root.as_deref(),
                Some(&ids),
            )
        })
        .await
        .map_err(|err| AppError::io("Chyba při mazání starších buildů.", err))??
    };
    let mut cfg = read_config_clone(&state)?;
    cfg.branch_cleanup_confirmed = true;
    save_config_atomic(&state.config_path, &cfg)?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = cfg;
    }
    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Po potvrzení odstraněno {} starších buildů (uvolněno {} B).",
            summary.deleted_count, summary.freed_bytes
        ),
    );
    Ok(summary)
}

#[tauri::command]
async fn cleanup_unpinned_versions_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CleanupSummary, AppError> {
    let cfg = read_config_clone(&state)?;
    let active_root = {
        let guard = state.server.lock().await;
        guard.as_ref().map(|s| s.root_dir.clone())
    };
    let versions_dir = state.versions_dir();
    let active_source = cfg.active_source.clone();

    let summary = tokio::task::spawn_blocking(move || {
        cleanup_unpinned_versions(&versions_dir, &active_source, active_root.as_deref())
    })
    .await
    .map_err(|err| AppError::io("Chyba při čištění nepřipnutých buildů.", err))??;

    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Vyčištěno {} nepřipnutých verzí (uvolněno {} B).",
            summary.deleted_count, summary.freed_bytes
        ),
    );
    Ok(summary)
}

#[tauri::command]
async fn fetch_github_releases_cmd(
    state: State<'_, AppState>,
) -> Result<Vec<GithubReleaseInfo>, AppError> {
    let versions_dir = state.versions_dir();
    let installed = tokio::task::spawn_blocking(move || list_installed_versions(&versions_dir))
        .await
        .map_err(|err| AppError::io("Chyba při načítání verzí.", err))??;
    fetch_github_releases(&installed).await
}

#[tauri::command]
async fn download_github_release_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    tag_name: String,
    release_name: String,
    asset_name: String,
    download_url: String,
    release_notes: Option<String>,
    expected_sha256: Option<String>,
    expected_size_bytes: Option<u64>,
) -> Result<InstalledVersion, AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    state.append_log(
        Some(&app),
        "info",
        &format!("Zahájeno stahování {asset_name} pro release {tag_name}…"),
    );
    let installed = match download_github_release_asset(
        &app,
        &state.versions_dir(),
        &tag_name,
        &release_name,
        &asset_name,
        &download_url,
        release_notes,
        expected_sha256.as_deref(),
        expected_size_bytes,
    )
    .await
    {
        Ok(v) => v,
        Err(err) => {
            maybe_notify_build_result(
                &app,
                &state,
                "Tideland Launcher — chyba stahování",
                &err.message,
            );
            return Err(err);
        }
    };
    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!("Release {tag_name} úspěšně nainstalován jako {}.", installed.id),
    );
    maybe_notify_build_result(
        &app,
        &state,
        "Tideland Launcher",
        &format!("Release {tag_name} byl stažen a nainstalován."),
    );
    Ok(installed)
}

#[tauri::command]
async fn delete_version_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    let active_root = {
        let guard = state.server.lock().await;
        guard.as_ref().map(|s| s.root_dir.clone())
    };
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    tokio::task::spawn_blocking(move || {
        delete_installed_version(&versions_dir, &id_clone, active_root.as_deref())
    })
    .await
    .map_err(|err| AppError::io("Chyba při mazání verze.", err))??;

    state.invalidate_storage_cache();
    // The selection stays on the removed version, so the launcher shows it as missing and never plays another build.

    state.append_log(
        Some(&app),
        "info",
        &format!("Odstraněna verze z knihovny: {id}"),
    );
    Ok(())
}

#[tauri::command]
async fn verify_version_integrity_cmd(
    state: State<'_, AppState>,
    id: String,
) -> Result<IntegrityReport, AppError> {
    let versions_dir = state.versions_dir();
    tokio::task::spawn_blocking(move || verify_version_integrity(&versions_dir, &id))
        .await
        .map_err(|err| AppError::io("Chyba při ověřování integrity verze.", err))?
}

#[tauri::command]
async fn create_baseline_manifest_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<IntegrityReport, AppError> {
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    let report = tokio::task::spawn_blocking(move || {
        create_baseline_manifest(&versions_dir, &id_clone)
    })
    .await
    .map_err(|err| AppError::io("Chyba při vytváření manifestu verze.", err))??;
    state.append_log(
        Some(&app),
        "info",
        &format!("Vytvořen základní manifest.json pro verzi {id} ({} souborů).", report.checked_count),
    );
    Ok(report)
}

#[tauri::command]
async fn reinstall_version_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    zip_path: Option<String>,
) -> Result<(), AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    if state.active_build.lock().await.is_some() {
        return Err(AppError::conflict(
            "Nelze reinstalovat verzi, dokud probíhá jiný build.",
            "active_build is running",
        ));
    }
    check_free_disk_space_for_build(&state.app_data_dir)?;
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    let installed = tokio::task::spawn_blocking(move || list_installed_versions(&versions_dir))
        .await
        .map_err(|err| AppError::io("Chyba při čtení knihovny verzí.", err))??;

    let target = installed
        .into_iter()
        .find(|v| v.id == id_clone)
        .ok_or_else(|| {
            AppError::not_found(
                "Vybraná verze pro reinstalaci neexistuje.",
                id_clone.clone(),
            )
        })?;

    // Stop server if currently serving this slot.
    {
        let mut srv_guard = state.server.lock().await;
        if let Some(existing) = srv_guard.as_ref() {
            if existing.source_id == format!("version:{id}") {
                if let Some(handle) = srv_guard.take() {
                    handle.stop().await;
                }
            }
        }
    }

    match target.source {
        VersionSource::Branch => {
            let branch = target.branch.ok_or_else(|| {
                AppError::invalid_input(
                    "U této verze chybí název větve pro reinstalaci.",
                    target.id.clone(),
                )
            })?;
            let sink = state.build_log_sink(&app);
            let build_ctx = BranchBuildContext {
                app_data_dir: state.app_data_dir.clone(),
                config_path: state.config_path.clone(),
                config_mutex: state.config.clone(),
                server_mutex: state.server.clone(),
                versions_root: state.versions_dir(),
                active_build: state.active_build.clone(),
                storage_cache: state.cached_dir_sizes.clone(),
                force_npm_ci: true,
                replace_slot_id: Some(id),
            };
            start_branch_snapshot_build(app, build_ctx, branch, sink).await?;
        }
        VersionSource::Github => {
            let tag = target.release_tag.ok_or_else(|| {
                AppError::invalid_input(
                    "U této verze chybí release tag pro znovustažení.",
                    target.id.clone(),
                )
            })?;
            let releases = fetch_github_releases(&[]).await?;
            let rel = releases
                .into_iter()
                .find(|r| r.tag_name == tag)
                .ok_or_else(|| {
                    AppError::not_found(
                        format!("Release {tag} nebyl na GitHubu nalezen."),
                        tag.clone(),
                    )
                })?;
            let asset = rel.zip_asset.ok_or_else(|| {
                AppError::not_found(
                    format!("Release {tag} neobsahuje .zip balík."),
                    tag.clone(),
                )
            })?;
            let temp_ver = download_github_release_asset(
                &app,
                &state.versions_dir(),
                &rel.tag_name,
                &rel.name,
                &asset.name,
                &asset.download_url,
                Some(rel.body),
                asset.sha256.as_deref(),
                Some(asset.size_bytes),
            )
            .await?;
            let versions_dir2 = state.versions_dir();
            let temp_id = temp_ver.id.clone();
            let temp_dist = PathBuf::from(&temp_ver.dist_path);
            tokio::task::spawn_blocking(move || -> Result<(), AppError> {
                let res = replace_version_dist_preserving_meta(
                    &versions_dir2,
                    &id,
                    &temp_dist,
                    true,
                    None,
                    None,
                    None,
                    None,
                    None,
                    temp_ver.checksum_status,
                );
                let _ = delete_installed_version(&versions_dir2, &temp_id, None);
                res.map(|_| ())
            })
            .await
            .map_err(|err| AppError::io("Chyba při dokončení reinstalace z GitHubu.", err))??;
            state.invalidate_storage_cache();
        }
        VersionSource::Zip => {
            let raw_zip = zip_path
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    AppError::invalid_input(
                        "Pro přeinstalování lokálního ZIP buildu je nutné vybrat .zip archiv.",
                        "zip_path is None",
                    )
                })?
                .to_string();
            let versions_dir2 = state.versions_dir();
            tokio::task::spawn_blocking(move || -> Result<(), AppError> {
                let (staging_dir, source_dist) =
                    crate::versions::extract_zip_to_staging_dir(Path::new(&raw_zip), &versions_dir2)?;
                let res = replace_version_dist_preserving_meta(
                    &versions_dir2,
                    &id,
                    &source_dist,
                    true,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some("unverified".to_string()),
                );
                let _ = std::fs::remove_dir_all(&staging_dir);
                res.map(|_| ())
            })
            .await
            .map_err(|err| AppError::io("Chyba při reinstalaci ze .zip archivu.", err))??;
            state.invalidate_storage_cache();
        }
    }
    Ok(())
}

#[tauri::command]
async fn uninstall_version_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    stop_server_if_running: bool,
) -> Result<(), AppError> {
    {
        let mut srv_guard = state.server.lock().await;
        if let Some(existing) = srv_guard.as_ref() {
            if existing.source_id == format!("version:{id}") {
                if stop_server_if_running {
                    if let Some(handle) = srv_guard.take() {
                        handle.stop().await;
                    }
                } else {
                    return Err(AppError::conflict(
                        "Tuto verzi právě používá běžící server. Nejprve server zastavte.",
                        id,
                    ));
                }
            }
        }
    }

    let active_root = {
        let guard = state.server.lock().await;
        guard.as_ref().map(|s| s.root_dir.clone())
    };
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    tokio::task::spawn_blocking(move || {
        delete_installed_version(&versions_dir, &id_clone, active_root.as_deref())
    })
    .await
    .map_err(|err| AppError::io("Chyba při odinstalaci verze.", err))??;

    state.invalidate_storage_cache();
    let mut cfg = read_config_clone(&state)?;
    let removed_port = cfg.version_ports.remove(&id).is_some();
    let removed_profile = cfg.version_profiles.remove(&id).is_some();
    let cfg_changed = removed_port || removed_profile;
    // The selection stays on the removed version, so the launcher shows it as missing and never plays another build.
    if cfg_changed {
        save_config_atomic(&state.config_path, &cfg)?;
        if let Ok(mut guard) = state.config.lock() {
            *guard = cfg;
        }
    }

    state.append_log(
        Some(&app),
        "info",
        &format!("Odinstalována verze z knihovny: {id}"),
    );
    Ok(())
}

#[tauri::command]
async fn clear_git_cache_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: String,
) -> Result<(), AppError> {
    if state.active_build.lock().await.is_some() {
        return Err(AppError::conflict(
            "Nelze vyčistit git-cache, dokud probíhá build.",
            "active_build is running",
        ));
    }
    let git_cache_dir = state.git_cache_dir();
    let mode_clone = mode.clone();
    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        match mode_clone.as_str() {
            "worktree" => {
                let wt = git_cache_dir.join("build-worktree");
                if wt.exists() {
                    fs::remove_dir_all(&wt).map_err(|err| {
                        AppError::io("Nepodařilo se smazat git-cache/build-worktree.", err)
                    })?;
                }
                let repo = git_cache_dir.join("repo");
                if repo.join(".git").exists() {
                    let mut cmd = std::process::Command::new("git");
                    cmd.arg("-C").arg(&repo).args(["worktree", "prune"]);
                    platform::configure_git_std_command(&mut cmd);
                    let _ = platform::output_guarded(&mut cmd);
                }
                Ok(())
            }
            "all" => {
                if git_cache_dir.exists() {
                    fs::remove_dir_all(&git_cache_dir).map_err(|err| {
                        AppError::io("Nepodařilo se smazat složku git-cache.", err)
                    })?;
                }
                Ok(())
            }
            other => Err(AppError::invalid_input(
                "Neznámý režim čištění git-cache.",
                other.to_string(),
            )),
        }
    })
    .await
    .map_err(|err| AppError::io("Chyba při čištění git-cache.", err))??;

    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!("Vyčištěna interní git-cache (režim: {mode})."),
    );
    Ok(())
}

#[tauri::command]
async fn list_backups_cmd(state: State<'_, AppState>) -> Result<Vec<SaveBackupEntry>, AppError> {
    let dir = state.backups_dir();
    tokio::task::spawn_blocking(move || list_backups(&dir))
        .await
        .map_err(|err| AppError::io("Chyba při načítání záloh savů.", err))?
}

#[tauri::command]
async fn import_backup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    source_path: String,
) -> Result<SaveBackupEntry, AppError> {
    let dir = state.backups_dir();
    let src = PathBuf::from(source_path.trim());
    let entry = tokio::task::spawn_blocking(move || import_backup(&src, &dir))
        .await
        .map_err(|err| AppError::io("Chyba při importu zálohy.", err))??;
    state.append_log(
        Some(&app),
        "info",
        &format!("Naimportována záloha savu: {}", entry.file_name),
    );
    Ok(entry)
}

#[tauri::command]
async fn compare_versions_cmd(
    state: State<'_, AppState>,
    id_a: String,
    id_b: String,
) -> Result<crate::versions::VersionDiffReport, AppError> {
    let versions_dir = state.versions_dir();
    tokio::task::spawn_blocking(move || crate::versions::compare_versions(&versions_dir, &id_a, &id_b))
        .await
        .map_err(|err| AppError::io("Chyba při porovnávání buildů.", err))?
}

#[tauri::command]
async fn export_version_bundle_cmd(
    state: State<'_, AppState>,
    version_id: String,
    dest_zip_path: String,
) -> Result<crate::versions::BundleExportResult, AppError> {
    let versions_dir = state.versions_dir();
    tokio::task::spawn_blocking(move || {
        crate::versions::export_version_bundle(&versions_dir, &version_id, Path::new(&dest_zip_path))
    })
    .await
    .map_err(|err| AppError::io("Chyba při exportu offline balíčku.", err))?
}

#[tauri::command]
async fn import_version_bundle_cmd(
    state: State<'_, AppState>,
    bundle_zip_path: String,
) -> Result<InstalledVersion, AppError> {
    let versions_dir = state.versions_dir();
    let installed = tokio::task::spawn_blocking(move || {
        crate::versions::import_version_bundle(Path::new(&bundle_zip_path), &versions_dir)
    })
    .await
    .map_err(|err| AppError::io("Chyba při importu offline balíčku.", err))??;
    state.invalidate_storage_cache();
    Ok(installed)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataDirCheckResult {
    pub valid: bool,
    pub path: String,
    pub free_bytes: Option<u64>,
    pub error: Option<String>,
}

#[tauri::command]
async fn validate_data_dir_cmd(path: String) -> Result<DataDirCheckResult, AppError> {
    tokio::task::spawn_blocking(move || match crate::config::validate_custom_data_dir(&path) {
        Ok(valid_path) => {
            let free_bytes = platform::disk_space_info(&valid_path).0;
            Ok(DataDirCheckResult {
                valid: true,
                path: valid_path.display().to_string(),
                free_bytes,
                error: None,
            })
        }
        Err(err) => Ok(DataDirCheckResult {
            valid: false,
            path,
            free_bytes: None,
            error: Some(err.message),
        }),
    })
    .await
    .map_err(|err| AppError::io("Chyba při ověřování datové složky.", err))?
}

#[tauri::command]
async fn export_logs_cmd(state: State<'_, AppState>, dest_path: String) -> Result<(), AppError> {
    let entries = state
        .logs
        .lock()
        .map(|g| g.entries.iter().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut lines = Vec::with_capacity(entries.len());
    for e in entries {
        let sanitized = sanitize_path_str(&e.message);
        lines.push(format!("[{}] [{}] {}", e.timestamp, e.level.to_uppercase(), sanitized));
    }
    let content = lines.join("\n");
    tokio::task::spawn_blocking(move || {
        fs::write(&dest_path, content.as_bytes())
            .map_err(|err| AppError::io("Nepodařilo se uložit exportované logy.", err))
    })
    .await
    .map_err(|err| AppError::io("Chyba při exportu logů.", err))?
}

#[tauri::command]
async fn set_backup_label_cmd(
    state: State<'_, AppState>,
    id: String,
    label: Option<String>,
) -> Result<(), AppError> {
    let backups_dir = state.backups_dir();
    tokio::task::spawn_blocking(move || crate::backups::set_backup_label(&backups_dir, &id, label))
        .await
        .map_err(|err| AppError::io("Chyba při ukládání štítku zálohy.", err))?
}

#[tauri::command]
async fn export_backup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    dest_path: String,
) -> Result<(), AppError> {
    let dir = state.backups_dir();
    let dest = PathBuf::from(dest_path.trim());
    let id_clone = id.clone();
    tokio::task::spawn_blocking(move || export_backup(&dir, &id_clone, &dest))
        .await
        .map_err(|err| AppError::io("Chyba při exportu zálohy.", err))??;
    state.append_log(
        Some(&app),
        "info",
        &format!("Exportována záloha {id} do {dest_path}"),
    );
    Ok(())
}

#[tauri::command]
async fn delete_backup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    let dir = state.backups_dir();
    let id_clone = id.clone();
    tokio::task::spawn_blocking(move || delete_backup(&dir, &id_clone))
        .await
        .map_err(|err| AppError::io("Chyba při mazání zálohy.", err))??;
    state.append_log(Some(&app), "info", &format!("Smazána záloha savu: {id}"));
    Ok(())
}

fn replace_case_insensitive_with(
    input: &str,
    needle: &str,
    replacement: &str,
    path_segment_only: bool,
) -> String {
    let n_chars: Vec<char> = needle.chars().collect();
    if n_chars.is_empty() {
        return input.to_string();
    }

    let h_chars: Vec<char> = input.chars().collect();
    if h_chars.len() < n_chars.len() {
        return input.to_string();
    }

    let is_sep = |c: char| c == '\\' || c == '/';
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < h_chars.len() {
        if i + n_chars.len() <= h_chars.len() {
            let segment_ok = !path_segment_only || {
                let prev_ok = i == 0 || is_sep(h_chars[i - 1]);
                let next_ok = i + n_chars.len() == h_chars.len() || is_sep(h_chars[i + n_chars.len()]);
                prev_ok && next_ok
            };

            if segment_ok
                && h_chars[i..i + n_chars.len()]
                    .iter()
                    .zip(n_chars.iter())
                    .all(|(hc, nc)| hc.to_lowercase().eq(nc.to_lowercase()))
            {
                out.push_str(replacement);
                i += n_chars.len();
                continue;
            }
        }
        out.push(h_chars[i]);
        i += 1;
    }

    out
}

#[cfg_attr(unix, allow(dead_code))]
fn sanitize_path_str_with(
    input: &str,
    local_app_data: Option<&str>,
    app_data: Option<&str>,
    user_profile: Option<&str>,
    username: Option<&str>,
) -> String {
    let mut env_prefixes: Vec<(&str, &str)> = [
        (local_app_data, "<LOCALAPPDATA>"),
        (app_data, "<APPDATA>"),
        (user_profile, "<USERPROFILE>"),
    ]
    .into_iter()
    .filter_map(|(opt, token)| opt.map(str::trim).filter(|s| !s.is_empty()).map(|s| (s, token)))
    .collect();

    // Longest paths first so LOCALAPPDATA / APPDATA always match before USERPROFILE.
    env_prefixes.sort_by(|a, b| b.0.len().cmp(&a.0.len()));

    let mut out = input.to_string();
    for (prefix, token) in env_prefixes {
        out = replace_case_insensitive_with(&out, prefix, token, false);
    }

    if let Some(user) = username.map(str::trim).filter(|s| !s.is_empty()) {
        out = replace_case_insensitive_with(&out, user, "<USER>", true);
    }

    out
}

#[cfg_attr(windows, allow(dead_code))]
fn sanitize_unix_paths(input: &str, home: Option<&str>, username: Option<&str>) -> String {
    let mut out = input.to_string();
    if let Some(home) = home.map(|h| h.trim_end_matches('/')).filter(|h| h.len() > 1) {
        out = replace_case_insensitive_with(&out, home, "<HOME>", false);
    }
    if let Some(user) = username.map(str::trim).filter(|s| !s.is_empty()) {
        out = replace_case_insensitive_with(&out, user, "<USER>", true);
    }
    out
}

#[cfg(unix)]
fn sanitize_path_str(input: &str) -> String {
    let home = std::env::var("HOME").ok();
    let username = std::env::var("USER").ok();
    sanitize_unix_paths(input, home.as_deref(), username.as_deref())
}

#[cfg(windows)]
fn sanitize_path_str(input: &str) -> String {
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(|v| v.to_string_lossy().into_owned());
    let app_data = std::env::var_os("APPDATA").map(|v| v.to_string_lossy().into_owned());
    let user_profile = std::env::var_os("USERPROFILE").map(|v| v.to_string_lossy().into_owned());
    let username = std::env::var_os("USERNAME").map(|v| v.to_string_lossy().into_owned());

    sanitize_path_str_with(
        input,
        local_app_data.as_deref(),
        app_data.as_deref(),
        user_profile.as_deref(),
        username.as_deref(),
    )
}

#[tauri::command]
async fn export_diagnostics_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    dest_path: String,
) -> Result<(), AppError> {
    let cfg = read_config_clone(&state)?;
    let versions_dir = state.versions_dir();
    let active_source = cfg.active_source.clone();

    let (browsers, versions, storage) = tokio::task::spawn_blocking(move || -> Result<_, AppError> {
        let browsers = platform::detect_browsers()?;
        let versions = list_installed_versions(&versions_dir)?;
        let sizes = compute_detailed_storage_sizes(
            versions_dir.parent().unwrap_or(&versions_dir),
        );
        let storage = build_storage_usage_stats(&versions, &active_source, sizes);
        Ok((browsers, versions, storage))
    })
    .await
    .map_err(|err| AppError::io("Chyba při přípravě diagnostiky na pozadí.", err))??;

    let server_status = {
        let guard = state.server.lock().await;
        guard.as_ref().map(ServerHandle::status)
    };
    let logs: Vec<LogEntry> = {
        let guard = state
            .logs
            .lock()
            .map_err(|_| AppError::new("LOCK_ERROR", "Chyba čtení logů.", "Mutex poisoned"))?;
        let total = guard.entries.len();
        guard
            .entries
            .iter()
            .skip(total.saturating_sub(200))
            .map(|entry| LogEntry {
                id: entry.id,
                timestamp: entry.timestamp.clone(),
                level: entry.level.clone(),
                message: sanitize_path_str(&entry.message),
            })
            .collect()
    };

    let sanitized_versions: Vec<serde_json::Value> = versions
        .into_iter()
        .map(|v| {
            serde_json::json!({
                "id": v.id,
                "name": v.name,
                "version": v.version,
                "source": v.source,
                "installedAt": v.installed_at,
                "sizeBytes": v.size_bytes,
                "branch": v.branch,
                "commitSha": v.commit_sha,
                "pinned": v.pinned,
            })
        })
        .collect();

    let payload = serde_json::json!({
        "launcherVersion": platform::LAUNCHER_VERSION,
        "exportedAt": chrono::Local::now().to_rfc3339(),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "config": {
            "port": cfg.port,
            "activeSource": cfg.active_source,
            "browserChoice": cfg.browser_choice,
            "customBrowserConfigured": cfg.custom_browser_path.is_some(),
            "devRepoConfigured": cfg.dev_repo_path.is_some(),
            "profileMode": cfg.profile_mode,
            "benchmarkUnboundedFps": cfg.benchmark_unbounded_fps,
            "benchmarkDisableVsync": cfg.benchmark_disable_vsync,
            "benchmarkWindowSize": cfg.benchmark_window_size,
            "trackedBranches": cfg.tracked_branches,
            "perChannelPort": cfg.per_channel_port,
            "friendMode": cfg.friend_mode,
        },
        "browsers": {
            "chromeDetected": browsers.chrome_path.is_some(),
            "edgeDetected": browsers.edge_path.is_some(),
            "braveDetected": browsers.brave_path.is_some(),
            "arcDetected": browsers.arc_path.is_some(),
            "safariDetected": browsers.safari_path.is_some(),
            "platform": browsers.platform,
        },
        "server": server_status.map(|s| serde_json::json!({
            "running": s.running,
            "port": s.port,
            "sourceId": s.source_id,
            "startedAt": s.started_at,
        })),
        "storage": storage,
        "installedVersions": sanitized_versions,
        "recentLogs": logs,
    });

    let json = serde_json::to_string_pretty(&payload)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit diagnostický JSON.", err))?;
    let dest = PathBuf::from(dest_path.trim());
    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        let mut f = fs::File::create(&dest)
            .map_err(|err| AppError::io("Nepodařilo se uložit diagnostiku.", err))?;
        f.write_all(json.as_bytes())
            .map_err(|err| AppError::io("Nepodařilo se zapsat diagnostiku.", err))?;
        f.sync_all()
            .map_err(|err| AppError::io("Nepodařilo se synchronizovat diagnostiku.", err))?;
        Ok(())
    })
    .await
    .map_err(|err| AppError::io("Chyba při zápisu diagnostiky.", err))??;

    state.append_log(
        Some(&app),
        "info",
        "Exportován sanitizovaný diagnostický report.",
    );
    Ok(())
}

#[tauri::command]
async fn create_desktop_shortcut_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    version_id: String,
) -> Result<String, AppError> {
    let versions_dir = state.versions_dir();
    let vid = version_id.clone();
    let display_name = tokio::task::spawn_blocking(move || -> Result<String, AppError> {
        let list = list_installed_versions(&versions_dir)?;
        let found = list
            .into_iter()
            .find(|v| v.id == vid)
            .ok_or_else(|| AppError::not_found("Vybraná verze neexistuje.", vid.clone()))?;
        Ok(found.custom_label.unwrap_or(found.name))
    })
    .await
    .map_err(|err| AppError::io("Chyba při hledání verze pro zástupce.", err))??;

    let path = tokio::task::spawn_blocking(move || {
        platform::create_desktop_shortcut(&version_id, &display_name)
    })
    .await
    .map_err(|err| AppError::io("Chyba při vytváření zástupce na ploše.", err))??;
    state.append_log(
        Some(&app),
        "info",
        &format!("Vytvořen zástupce na ploše: {path}"),
    );
    Ok(path)
}

#[tauri::command]
async fn export_config_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    dest_path: String,
) -> Result<(), AppError> {
    let mut cfg = read_config_clone(&state)?;
    cfg.dev_repo_path = None;
    cfg.custom_browser_path = None;
    // Paths of this computer mean nothing elsewhere.
    cfg.external_game_path = None;
    cfg.game_scan_dirs.clear();
    cfg.hidden_found_games.clear();
    if cfg.active_source == "external" {
        cfg.active_source = LauncherConfig::default().active_source;
    }
    let json = serde_json::to_string_pretty(&cfg)
        .map_err(|err| AppError::io("Nepodařilo se serializovat konfiguraci.", err))?;
    let dest = PathBuf::from(dest_path.trim());
    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        let mut f = fs::File::create(&dest)
            .map_err(|err| AppError::io("Nepodařilo se uložit export konfigurace.", err))?;
        f.write_all(json.as_bytes())
            .map_err(|err| AppError::io("Nepodařilo se zapsat export konfigurace.", err))?;
        f.sync_all()
            .map_err(|err| AppError::io("Nepodařilo se synchronizovat export konfigurace.", err))?;
        Ok(())
    })
    .await
    .map_err(|err| AppError::io("Chyba při exportu konfigurace.", err))??;

    state.append_log(Some(&app), "info", "Exportována konfigurace launcheru.");
    Ok(())
}

#[tauri::command]
async fn import_config_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    source_path: String,
) -> Result<LauncherConfig, AppError> {
    let src = PathBuf::from(source_path.trim());
    let mut next_cfg: LauncherConfig = tokio::task::spawn_blocking(move || -> Result<LauncherConfig, AppError> {
        let raw = fs::read_to_string(&src)
            .map_err(|err| AppError::io("Nepodařilo se přečíst soubor konfigurace.", err))?;
        let parsed: LauncherConfig = serde_json::from_str(raw.trim_start_matches('\u{FEFF}'))
            .map_err(|err| AppError::invalid_input("Soubor konfigurace není platný JSON.", err.to_string()))?;
        config::validate_config(&parsed)?;
        Ok(parsed)
    })
    .await
    .map_err(|err| AppError::io("Chyba při čtení importované konfigurace.", err))??;

    let current = read_config_clone(&state)?;
    if next_cfg
        .dev_repo_path
        .as_deref()
        .is_some_and(|p| !Path::new(p).is_dir())
    {
        next_cfg.dev_repo_path = current.dev_repo_path.clone();
    }
    // Consent to delete builds belongs to this library, not to an imported file.
    next_cfg.branch_cleanup_confirmed = current.branch_cleanup_confirmed;

    save_config_atomic(&state.config_path, &next_cfg)?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = next_cfg.clone();
    }
    if current.active_source != next_cfg.active_source || current.port != next_cfg.port {
        flush_active_play_session(&state, Some(&app));
        let mut srv_guard = state.server.lock().await;
        if let Some(handle) = srv_guard.take() {
            handle.stop().await;
        }
    }
    state.append_log(Some(&app), "info", "Importována konfigurace launcheru.");
    Ok(next_cfg)
}

#[tauri::command]
async fn read_benchmark_json_cmd(path: String) -> Result<serde_json::Value, AppError> {
    let p = PathBuf::from(path.trim());
    tokio::task::spawn_blocking(move || benchmarks::read_benchmark_json(&p))
        .await
        .map_err(|err| AppError::io("Chyba při čtení benchmarku.", err))?
}

#[tauri::command]
async fn list_benchmarks_cmd(
    state: State<'_, AppState>,
) -> Result<Vec<benchmarks::SavedBenchmarkRun>, AppError> {
    let dir = state.app_data_dir.join("benchmarks");
    tokio::task::spawn_blocking(move || benchmarks::list_saved_benchmarks(&dir))
        .await
        .map_err(|err| AppError::io("Chyba při načítání historie benchmarků.", err))?
}

#[tauri::command]
async fn save_benchmark_cmd(
    state: State<'_, AppState>,
    label: String,
    version_tag: Option<String>,
    data: serde_json::Value,
) -> Result<benchmarks::SavedBenchmarkRun, AppError> {
    let dir = state.app_data_dir.join("benchmarks");
    tokio::task::spawn_blocking(move || {
        benchmarks::save_benchmark_run(&dir, label, version_tag, data)
    })
    .await
    .map_err(|err| AppError::io("Chyba při ukládání benchmarku.", err))?
}

#[tauri::command]
async fn delete_benchmark_cmd(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    let dir = state.app_data_dir.join("benchmarks");
    tokio::task::spawn_blocking(move || benchmarks::delete_saved_benchmark(&dir, &id))
        .await
        .map_err(|err| AppError::io("Chyba při mazání benchmarku.", err))?
}

#[tauri::command]
async fn open_folder(state: State<'_, AppState>, target: String) -> Result<(), AppError> {
    let path = match target.as_str() {
        "data" => state.app_data_dir.clone(),
        "backups" => state.backups_dir(),
        "versions" => state.versions_dir(),
        "gitCache" => state.git_cache_dir(),
        "browserProfiles" => {
            let p = state.app_data_dir.join("browser-profiles");
            fs::create_dir_all(&p).map_err(|err| {
                AppError::io("Nepodařilo se připravit složku profilů prohlížeče.", err)
            })?;
            p
        }
        "isolatedProfile" => {
            let p = state.isolated_profile_dir();
            fs::create_dir_all(&p).map_err(|err| {
                AppError::io("Nepodařilo se připravit složku odděleného profilu.", err)
            })?;
            p
        }
        "devRepo" => {
            let cfg = read_config_clone(&state)?;
            let raw = cfg.dev_repo_path.ok_or_else(|| {
                AppError::not_found(
                    "Cesta k dev repozitáři není nastavena.",
                    "devRepoPath is None",
                )
            })?;
            PathBuf::from(raw)
        }
        other => {
            return Err(AppError::invalid_input(
                "Neznámý cíl pro otevření složky.",
                other.to_string(),
            ));
        }
    };
    platform::open_in_file_manager(&path)
}

fn validate_open_release_url(raw_url: &str) -> Result<String, AppError> {
    let trimmed = raw_url.trim();
    if !is_allowed_tideland_github_url(trimmed) {
        return Err(AppError::invalid_input(
            "Otevírání odkazů je omezeno na repozitáře rsvora-bit/Tideland a rsvora-bit/Tideland-Launcher.",
            raw_url.to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

#[tauri::command]
async fn open_release_url(app: AppHandle, url: String) -> Result<(), AppError> {
    let validated = validate_open_release_url(&url)?;

    app.opener()
        .open_url(&validated, None::<&str>)
        .map_err(|err| {
            AppError::io("Nepodařilo se otevřít stránku release v prohlížeči.", err)
        })
}

#[tauri::command]
async fn get_hero_backdrop(state: State<'_, AppState>) -> Result<Option<String>, AppError> {
    let cfg = read_config_clone(&state)?;
    let mut candidates: Vec<PathBuf> = Vec::new();

    if cfg.active_source == "dev" && !cfg.friend_mode {
        if let Some(repo) = cfg
            .dev_repo_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let root = PathBuf::from(repo);
            candidates.push(
                root.join("dist")
                    .join("assets")
                    .join("world-art")
                    .join("ui-v19")
                    .join("coast.webp"),
            );
            candidates.push(root.join("dist").join("assets").join("coast.webp"));
            candidates.push(
                root.join("public")
                    .join("assets")
                    .join("world-art")
                    .join("ui-v19")
                    .join("coast.webp"),
            );
            candidates.push(root.join("public").join("assets").join("coast.webp"));
            candidates.push(root.join("public").join("coast.webp"));
        }
    } else if let Some(version_id) = cfg.active_source.strip_prefix("version:") {
        if config::is_safe_identifier(version_id) {
            let dist = state.versions_dir().join(version_id).join("dist");
            candidates.push(
                dist.join("assets")
                    .join("world-art")
                    .join("ui-v19")
                    .join("coast.webp"),
            );
            candidates.push(dist.join("assets").join("coast.webp"));
            candidates.push(dist.join("coast.webp"));
        }
    }

    tokio::task::spawn_blocking(move || {
        for candidate in candidates {
            if !candidate.is_file() {
                continue;
            }
            let Ok(meta) = fs::metadata(&candidate) else {
                continue;
            };
            if meta.len() == 0 || meta.len() > MAX_BACKDROP_BYTES {
                continue;
            }
            let Ok(bytes) = fs::read(&candidate) else {
                continue;
            };
            if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
                let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
                return Ok(Some(format!("data:image/webp;base64,{encoded}")));
            }
        }
        Ok(None)
    })
    .await
    .map_err(|err| AppError::io("Chyba při načítání pozadí.", err))?
}

#[tauri::command]
async fn fetch_diff_preview(url: String) -> Result<String, AppError> {
    versions::fetch_trusted_diff_preview(&url).await
}

#[tauri::command]
async fn get_logs(state: State<'_, AppState>) -> Result<Vec<LogEntry>, AppError> {
    let guard = state
        .logs
        .lock()
        .map_err(|_| AppError::new("LOCK_ERROR", "Chyba čtení logů.", "Mutex poisoned"))?;
    Ok(guard.entries.iter().cloned().collect())
}

#[tauri::command]
fn parse_release_notes(tag: String, body: String) -> StructuredChangelog {
    preview_release_notes(&tag, &body)
}

#[tauri::command]
async fn clear_logs(state: State<'_, AppState>) -> Result<(), AppError> {
    let mut guard = state
        .logs
        .lock()
        .map_err(|_| AppError::new("LOCK_ERROR", "Chyba mazání logů.", "Mutex poisoned"))?;
    guard.entries.clear();
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_state = match AppState::initialize() {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Fatal initialization error: {err}");
            std::process::exit(1);
        }
    };

    let app = match tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
            if let Some(launch_arg) = args.iter().find_map(|a| a.strip_prefix("--launch=")) {
                let raw_target = launch_arg.to_string();
                let app_handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    let st = app_handle.state::<AppState>();
                    if let Ok(mut cfg) = read_config_clone(&st) {
                        if let Some(valid) = validate_launch_target(&raw_target, cfg.friend_mode) {
                            cfg.active_source = valid;
                            store_playable_selection(&st, &cfg);
                            launch_or_report(&app_handle, &st, &cfg).await;
                        }
                    }
                });
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(initial_state)
        .setup(|app| {
            let show_item = MenuItemBuilder::with_id("tray_show", "Otevřít Tideland Launcher").build(app)?;
            let play_item = MenuItemBuilder::with_id("tray_play", "Spustit poslední verzi").build(app)?;
            let stop_item = MenuItemBuilder::with_id("tray_stop", "Zastavit HTTP server").build(app)?;
            let quit_item = MenuItemBuilder::with_id("tray_quit", "Ukončit launcher").build(app)?;
            let menu = MenuBuilder::new(app)
                .items(&[&show_item, &play_item, &stop_item, &quit_item])
                .build()?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Tideland Launcher")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "tray_show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "tray_play" => {
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = app_handle.state::<AppState>();
                            if let Ok(cfg) = read_config_clone(&st) {
                                launch_or_report(&app_handle, &st, &cfg).await;
                            }
                        });
                    }
                    "tray_stop" => {
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = app_handle.state::<AppState>();
                            flush_active_play_session(&st, Some(&app_handle));
                            let mut srv = st.server.lock().await;
                            if let Some(handle) = srv.take() {
                                handle.stop().await;
                            }
                        });
                    }
                    "tray_quit" => {
                        let st = app.state::<AppState>();
                        st.quitting.store(true, Ordering::SeqCst);
                        app.exit(0);
                    }
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app);

            let args: Vec<String> = std::env::args().collect();
            let preset_arg = args.iter().find_map(|a| a.strip_prefix("--preset=").map(str::to_string));
            let launch_arg = args.iter().find_map(|a| a.strip_prefix("--launch=").map(str::to_string));
            let serve_only = args.iter().any(|a| a == "--serve-only");

            if preset_arg.is_some() || launch_arg.is_some() || serve_only {
                let app_handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let st = app_handle.state::<AppState>();
                    let Ok(mut cfg) = read_config_clone(&st) else {
                        if serve_only {
                            std::process::exit(1);
                        }
                        return;
                    };

                    if let Some(pid) = preset_arg {
                        if let Some(preset) = cfg.launch_presets.iter().find(|p| p.id == pid).cloned() {
                            cfg.port = preset.port;
                            cfg.default_profile_id = preset.profile_id.clone();
                            cfg.profile_mode = if preset.profile_id == "system" {
                                crate::config::ProfileMode::System
                            } else {
                                crate::config::ProfileMode::Isolated
                            };
                            cfg.benchmark_unbounded_fps = preset.benchmark_unbounded_fps;
                            cfg.benchmark_disable_vsync = preset.benchmark_disable_vsync;
                            cfg.benchmark_window_size = preset.benchmark_window_size;
                            cfg.friend_mode = preset.friend_mode;
                            cfg.developer_mode = preset.developer_mode;
                            let _ = save_config_atomic(&st.config_path, &cfg);
                            if let Ok(mut g) = st.config.lock() {
                                *g = cfg.clone();
                            }
                        } else if serve_only {
                            eprintln!("INVALID_INPUT: Preset '{pid}' nebyl nalezen.");
                            std::process::exit(2);
                        }
                    }

                    if let Some(target) = launch_arg {
                        if let Some(valid) = validate_launch_target(&target, cfg.friend_mode) {
                            cfg.active_source = valid;
                            store_playable_selection(&st, &cfg);
                            if !serve_only {
                                launch_or_report(&app_handle, &st, &cfg).await;
                            }
                        } else if serve_only {
                            eprintln!("INVALID_INPUT: Neplatný cíl --launch={target}");
                            std::process::exit(2);
                        }
                    }

                    if serve_only {
                        match ensure_server_running_inner(&app_handle, &st, &cfg).await {
                            Ok((srv, _port)) => {
                                let payload = serde_json::json!({
                                    "port": srv.port,
                                    "url": srv.url,
                                    "pid": std::process::id(),
                                    "sourceId": srv.source_id,
                                });
                                println!("{payload}");
                            }
                            Err(err) => {
                                eprintln!("{}: {}", err.code, err.message);
                                let code = match err.code.as_str() {
                                    "PORT_IN_USE" => 10,
                                    "CHECKSUM_MISMATCH" => 11,
                                    "BUILD_FAILED" => 12,
                                    "INVALID_INPUT" => 2,
                                    _ => 1,
                                };
                                std::process::exit(code);
                            }
                        }
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Must be handled here: by the time of `ExitRequested` the window no longer exists.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let minimize_to_tray = state
                    .config
                    .lock()
                    .map(|c| c.minimize_to_tray_on_close)
                    .unwrap_or(false);
                if minimize_to_tray && !state.quitting.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_launcher_snapshot,
            update_config,
            select_dev_repo,
            refresh_dev_status,
            trigger_dev_build,
            cancel_build,
            list_remote_branches_cmd,
            check_updates_cmd,
            can_update_launcher_cmd,
            check_signed_launcher_update_cmd,
            install_signed_launcher_update_cmd,
            build_branch_snapshot_cmd,
            build_tag_snapshot_cmd,
            start_server_only,
            stop_server,
            launch_game,
            open_browser_check_cmd,
            find_games_cmd,
            import_found_game_cmd,
            show_found_game_cmd,
            changes_since_played_cmd,
            verify_installer_cmd,
            list_versions_cmd,
            import_zip_version,
            set_version_pinned_cmd,
            update_version_meta_cmd,
            cleanup_unpinned_versions_cmd,
            preview_branch_cleanup_cmd,
            confirm_branch_cleanup_cmd,
            fetch_github_releases_cmd,
            download_github_release_cmd,
            delete_version_cmd,
            verify_version_integrity_cmd,
            create_baseline_manifest_cmd,
            reinstall_version_cmd,
            uninstall_version_cmd,
            clear_git_cache_cmd,
            list_backups_cmd,
            import_backup_cmd,
            compare_versions_cmd,
            export_version_bundle_cmd,
            import_version_bundle_cmd,
            validate_data_dir_cmd,
            export_logs_cmd,
            set_backup_label_cmd,
            export_backup_cmd,
            delete_backup_cmd,
            read_benchmark_json_cmd,
            list_benchmarks_cmd,
            save_benchmark_cmd,
            delete_benchmark_cmd,
            export_diagnostics_cmd,
            create_desktop_shortcut_cmd,
            export_config_cmd,
            import_config_cmd,
            open_folder,
            open_release_url,
            get_hero_backdrop,
            fetch_diff_preview,
            get_logs,
            clear_logs,
            parse_release_notes,
        ])
        .build(tauri::generate_context!())
    {
        Ok(a) => a,
        Err(err) => {
            eprintln!("Failed to build Tauri application: {err}");
            std::process::exit(1);
        }
    };

    app.run(|app_handle, event| match event {
        RunEvent::ExitRequested { .. } => {
            let state = app_handle.state::<AppState>();
            flush_active_play_session(&state, None);
            let srv = state.server.clone();
            tauri::async_runtime::block_on(async move {
                if let Some(handle) = srv.lock().await.take() {
                    handle.stop().await;
                }
            });
        }
        // Clicking the Dock icon brings back a window hidden to the menu bar.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => {
            if let Some(win) = app_handle.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }
        RunEvent::Exit => {
            let state = app_handle.state::<AppState>();
            state.close_isolated_browsers();
            flush_active_play_session(&state, None);
            let srv = state.server.clone();
            let build = state.active_build.clone();
            tauri::async_runtime::block_on(async move {
                if let Some(handle) = srv.lock().await.take() {
                    handle.stop().await;
                }
                let _ = cancel_dev_build(&build).await;
            });
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_launcher_operations_coexist_but_updater_requires_exclusive_access() {
        let lock = AsyncRwLock::new(());
        let first_operation = try_launcher_operation_guard(&lock).expect("first operation guard");
        let second_operation = try_launcher_operation_guard(&lock).expect("second operation guard");
        assert!(try_launcher_update_guard(&lock).is_err());

        drop(first_operation);
        drop(second_operation);
        let update = try_launcher_update_guard(&lock).expect("exclusive update guard");
        assert!(try_launcher_operation_guard(&lock).is_err());
        drop(update);
        assert!(try_launcher_operation_guard(&lock).is_ok());
    }
    use tempfile::tempdir;

    #[test]
    fn sanitize_path_orders_longest_prefixes_first_and_only_replaces_username_segments() {
        let input = r"Chyba v C:\Users\dev\AppData\Local\TidelandLauncher a C:\Users\Dev\work\dev\dist (dev build)";
        let sanitized = sanitize_path_str_with(
            input,
            Some(r"C:\Users\dev\AppData\Local"),
            Some(r"C:\Users\dev\AppData\Roaming"),
            Some(r"C:\Users\dev"),
            Some("dev"),
        );

        assert!(sanitized.contains("<LOCALAPPDATA>\\TidelandLauncher"));
        assert!(sanitized.contains("<USERPROFILE>\\work\\<USER>\\dist"));
        assert!(sanitized.contains("(dev build)"));
        assert!(!sanitized.contains(r"C:\Users\dev"));
        assert!(!sanitized.contains(r"C:\Users\Dev"));
    }

    #[test]
    fn sanitize_unix_paths_hides_home_and_username() {
        let out = sanitize_unix_paths(
            "Chyba v /Users/roman/Library/Application Support/TidelandLauncher a /Volumes/roman/x",
            Some("/Users/roman/"),
            Some("roman"),
        );
        assert_eq!(
            out,
            "Chyba v <HOME>/Library/Application Support/TidelandLauncher a /Volumes/<USER>/x"
        );
    }

    #[test]
    fn installer_names_map_to_release_files() {
        let asset = |name: &str| super::installer_asset(name).map(|(_, asset)| asset);
        assert_eq!(asset("Tideland.Launcher_0.7.0_x64-setup.exe").as_deref(), Some("Tideland.Launcher_0.7.0_x64-setup.exe"));
        assert_eq!(asset("Tideland Launcher_0.7.0_x64-setup (1).exe").as_deref(), Some("Tideland.Launcher_0.7.0_x64-setup.exe"));
        assert_eq!(asset("Tideland.Launcher_0.7.0_universal.dmg").as_deref(), Some("Tideland.Launcher_0.7.0_universal.dmg"));
        for bad in ["setup.exe", "Tideland.Launcher_0.7_x64-setup.exe", "Tideland.Launcher_../../x_x64-setup.exe", "Tideland.Launcher_0.7.0_x64-setup.zip"] {
            assert_eq!(asset(bad), None, "{bad}");
        }
    }

    #[test]
    fn external_folder_is_played_only_while_it_exists() {
        let dir = tempfile::tempdir().expect("tempdir");
        let game = dir.path().join("dist");
        fs::create_dir_all(game.join("assets")).expect("assets");
        fs::write(game.join("index.html"), "<title>TIDELAND</title><script src=\"./assets/a.js\"></script>").expect("page");
        let cfg = LauncherConfig {
            active_source: "external".to_string(),
            external_game_path: Some(game.display().to_string()),
            ..Default::default()
        };
        assert_eq!(resolve_active_source_dirs(dir.path(), &cfg).expect("playable").2, game);
        fs::remove_file(game.join("index.html")).expect("remove");
        assert!(resolve_active_source_dirs(dir.path(), &cfg).is_err());
    }

    #[test]
    fn open_release_url_rejects_prefix_lookalikes() {
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/Tideland/releases/tag/v0.20.0"
        )
        .is_ok());
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/Tideland-Launcher/releases/latest"
        )
        .is_ok());
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.7.0/Tideland.Launcher_0.7.0_universal.dmg"
        )
        .is_ok());
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/TidelandEvil"
        )
        .is_err());
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/TidelandEvil/releases"
        )
        .is_err());
        assert!(validate_open_release_url(
            "https://user:pass@github.com/rsvora-bit/Tideland"
        )
        .is_err());
    }

    #[test]
    fn friend_mode_blocks_dev_source_but_allows_installed_version() {
        let dir = tempdir().expect("tempdir");
        let versions_dir = dir.path().join("versions");
        let vdir = versions_dir.join("main-abc1234");
        fs::create_dir_all(vdir.join("dist")).expect("mkdir");
        fs::write(vdir.join("dist").join("index.html"), "<html>ok</html>").expect("index");
        fs::write(
            vdir.join("meta.json"),
            r#"{"id":"main-abc1234","name":"Main","version":"0.20.0","source":"branch","installedAt":"2026-12-28 12:00:00","sizeBytes":15,"branch":"main"}"#,
        )
        .expect("meta");

        let blocked_cfg = LauncherConfig {
            active_source: "dev".to_string(),
            friend_mode: true,
            ..LauncherConfig::default()
        };
        let err = resolve_active_source_dirs(&versions_dir, &blocked_cfg)
            .expect_err("friend mode must reject dev source");
        assert_eq!(err.code, "INVALID_INPUT");

        let allowed_cfg = LauncherConfig {
            active_source: "version:main-abc1234".to_string(),
            friend_mode: true,
            ..LauncherConfig::default()
        };
        let resolved = resolve_active_source_dirs(&versions_dir, &allowed_cfg)
            .expect("friend mode must allow installed version");
        assert_eq!(resolved.0, "version:main-abc1234");
    }

    #[test]
    fn selection_never_falls_back_to_another_build() {
        let dir = tempdir().expect("tempdir");
        let versions_dir = dir.path().join("versions");
        for id in ["main-one", "main-two"] {
            let vdir = versions_dir.join(id);
            fs::create_dir_all(vdir.join("dist")).expect("mkdir");
            fs::write(vdir.join("dist").join("index.html"), "<html>ok</html>").expect("index");
            fs::write(
                vdir.join("meta.json"),
                format!(r#"{{"id":"{id}","name":"Main","version":"0.21.0","source":"branch","installedAt":"2026-12-31 12:00:00","sizeBytes":15,"branch":"main"}}"#),
            )
            .expect("meta");
        }
        let cfg = |source: &str| LauncherConfig {
            active_source: source.to_string(),
            developer_mode: false,
            friend_mode: false,
            ..LauncherConfig::default()
        };
        assert!(resolve_active_source_dirs(&versions_dir, &cfg("version:main-one")).is_ok());

        // A build without its page is not playable, although the other one is.
        fs::remove_file(versions_dir.join("main-one").join("dist").join("index.html")).expect("remove");
        let err = resolve_active_source_dirs(&versions_dir, &cfg("version:main-one"))
            .expect_err("a broken build must not start");
        assert_eq!(err.code, "NOT_FOUND");
        assert!(resolve_active_source_dirs(&versions_dir, &cfg("version:gone")).is_err());

        // The local folder needs developer mode and its own finished build.
        assert!(resolve_active_source_dirs(&versions_dir, &cfg("dev")).is_err());
        let repo = dir.path().join("repo");
        fs::create_dir_all(&repo).expect("repo");
        fs::write(repo.join("package.json"), r#"{"name":"tideland"}"#).expect("package");
        let dev = LauncherConfig {
            developer_mode: true,
            dev_repo_path: Some(repo.to_string_lossy().to_string()),
            ..cfg("dev")
        };
        assert!(resolve_active_source_dirs(&versions_dir, &dev).is_err());
    }
}
