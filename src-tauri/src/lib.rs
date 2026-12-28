mod backups;
mod browser;
mod changelog;
mod config;
mod dev_mode;
mod error;
mod platform;
mod server;
mod versions;

use backups::{delete_backup, export_backup, import_backup, list_backups, SaveBackupEntry};
use base64::Engine;
use browser::{launch_browser_app, BrowserLaunchResult};
use changelog::{preview_release_notes, read_dev_changelog, ChangelogPreview};
use config::{load_config_from_path, save_config_atomic, LauncherConfig};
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
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Mutex as AsyncMutex;
use versions::{
    delete_installed_version, download_github_release_asset, fetch_github_releases,
    import_zip_build, list_installed_versions, GithubReleaseInfo, InstalledVersion, VersionSource,
};

const MAX_LOG_ENTRIES: usize = 500;
const MAX_BACKDROP_BYTES: u64 = 10 * 1024 * 1024;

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
    pub config: LauncherConfig,
    pub server: ServerStatus,
    pub dev_status: DevRepoStatus,
    pub versions: Vec<InstalledVersion>,
    pub backups: Vec<SaveBackupEntry>,
    pub browsers: BrowserDetection,
    pub changelog: Option<ChangelogPreview>,
    pub build_running: bool,
    pub data_dir: String,
    pub isolated_profile_dir: String,
    pub config_warning: Option<String>,
}

struct LogStore {
    next_id: u64,
    entries: VecDeque<LogEntry>,
}

pub struct AppState {
    pub app_data_dir: PathBuf,
    pub config_path: PathBuf,
    pub config: Mutex<LauncherConfig>,
    pub initial_warning: Mutex<Option<String>>,
    pub server: Arc<AsyncMutex<Option<ServerHandle>>>,
    pub active_build: Arc<AsyncMutex<Option<ActiveBuildHandle>>>,
    logs: Arc<Mutex<LogStore>>,
}

impl AppState {
    fn initialize() -> Result<Self, AppError> {
        let app_data_dir = platform::app_data_root()?;
        fs::create_dir_all(&app_data_dir)
            .and_then(|_| fs::create_dir_all(app_data_dir.join("versions")))
            .and_then(|_| fs::create_dir_all(app_data_dir.join("save-backups")))
            .and_then(|_| fs::create_dir_all(app_data_dir.join("browser-profiles")))
            .map_err(|err| {
                AppError::io("Nepodařilo se připravit datovou složku launcheru.", err)
            })?;

        let config_path = app_data_dir.join("config.json");
        let loaded = load_config_from_path(&config_path);

        let mut initial_logs = VecDeque::with_capacity(MAX_LOG_ENTRIES);
        let mut next_id = 1u64;
        initial_logs.push_back(LogEntry {
            id: next_id,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            level: "info".to_string(),
            message: format!("Tideland Launcher inicializován ({})", app_data_dir.display()),
        });
        next_id += 1;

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
            config: Mutex::new(loaded.config),
            initial_warning: Mutex::new(loaded.warning),
            server: Arc::new(AsyncMutex::new(None)),
            active_build: Arc::new(AsyncMutex::new(None)),
            logs: Arc::new(Mutex::new(LogStore {
                next_id,
                entries: initial_logs,
            })),
        })
    }

    pub fn versions_dir(&self) -> PathBuf {
        self.app_data_dir.join("versions")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.app_data_dir.join("save-backups")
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
}

fn read_config_clone(state: &AppState) -> Result<LauncherConfig, AppError> {
    state
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| AppError::new("LOCK_ERROR", "Chyba přístupu ke konfiguraci.", "Mutex poisoned"))
}

fn resolve_active_source(
    state: &AppState,
    config: &LauncherConfig,
) -> Result<(String, String, PathBuf), AppError> {
    if config.active_source == "dev" {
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
                "Dev build zatím nebyl sestaven (chybí dist/index.html). Klikněte na Sestavit.",
                dist_dir.display().to_string(),
            ));
        }
        return Ok(("dev".to_string(), "Dev build (lokální repozitář)".to_string(), dist_dir));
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

    let versions = list_installed_versions(&state.versions_dir())?;
    let found = versions
        .into_iter()
        .find(|v| v.id == version_id)
        .ok_or_else(|| {
            AppError::not_found(
                "Vybraná verze hry už v knihovně není dostupná.",
                version_id.to_string(),
            )
        })?;

    Ok((
        format!("version:{}", found.id),
        format!("{} ({})", found.name, found.version),
        PathBuf::from(found.dist_path),
    ))
}

#[tauri::command]
async fn get_launcher_snapshot(state: State<'_, AppState>) -> Result<LauncherSnapshot, AppError> {
    let config = read_config_clone(&state)?;
    let server_status = {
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
            })
    };

    let dev_repo_path = config.dev_repo_path.clone();
    let versions_dir = state.versions_dir();
    let backups_dir = state.backups_dir();

    let (dev_status, versions, backups, browsers, changelog) =
        tokio::task::spawn_blocking(move || -> Result<_, AppError> {
            let dev_status = inspect_dev_repo(dev_repo_path.as_deref());
            let versions = list_installed_versions(&versions_dir)?;
            let backups = list_backups(&backups_dir)?;
            let browsers = platform::detect_browsers()?;
            let changelog = if dev_status.valid {
                dev_repo_path
                    .as_deref()
                    .and_then(|p| read_dev_changelog(Path::new(p)).ok().flatten())
            } else {
                None
            };
            Ok((dev_status, versions, backups, browsers, changelog))
        })
        .await
        .map_err(|err| AppError::io("Chyba při načítání stavu launcheru na pozadí.", err))??;

    let build_running = state.active_build.lock().await.is_some();
    let config_warning = state
        .initial_warning
        .lock()
        .ok()
        .and_then(|mut g| g.take());

    Ok(LauncherSnapshot {
        config,
        server: server_status,
        dev_status,
        versions,
        backups,
        browsers,
        changelog,
        build_running,
        data_dir: state.app_data_dir.to_string_lossy().to_string(),
        isolated_profile_dir: state.isolated_profile_dir().to_string_lossy().to_string(),
        config_warning,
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
            AppError::new("LOCK_ERROR", "Chyba při uložení konfigurace do paměti.", "Mutex poisoned")
        })?;
        *guard = config.clone();
    }

    if previous.active_source != config.active_source || previous.port != config.port {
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
            "Konfigurace uložena (zdroj={}, port={}, profil={:?}).",
            config.active_source, config.port, config.profile_mode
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
async fn trigger_dev_build(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let cfg = read_config_clone(&state)?;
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

    let logs_arc = state.logs.clone();
    let app_for_log = app.clone();
    let sink = Arc::new(move |level: &str, line: &str| {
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
    });

    start_dev_build(
        app,
        PathBuf::from(repo_str),
        state.active_build.clone(),
        sink,
    )
    .await
}

#[tauri::command]
async fn cancel_build(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    cancel_dev_build(&state.active_build).await?;
    state.append_log(Some(&app), "warn", "Požadováno zrušení běžícího buildu.");
    Ok(())
}

async fn ensure_server_running_inner(
    app: &AppHandle,
    state: &AppState,
    config: &LauncherConfig,
) -> Result<ServerStatus, AppError> {
    let (source_id, source_label, dist_dir) = resolve_active_source(state, config)?;
    let canon_dist = fs::canonicalize(&dist_dir).map_err(|err| {
        AppError::io("Nepodařilo se zkanonikalizovat složku buildu.", err)
    })?;

    let mut srv_guard = state.server.lock().await;
    if let Some(existing) = srv_guard.as_ref() {
        if existing.port == config.port
            && existing.source_id == source_id
            && existing.root_dir == canon_dist
        {
            return Ok(existing.status());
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

    let handle = start_server(canon_dist, config.port, source_id, source_label.clone()).await?;
    let status = handle.status();
    *srv_guard = Some(handle);
    state.append_log(
        Some(app),
        "info",
        &format!(
            "Lokální HTTP server spuštěn na http://127.0.0.1:{}/ ({source_label})",
            config.port
        ),
    );
    Ok(status)
}

#[tauri::command]
async fn start_server_only(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ServerStatus, AppError> {
    let cfg = read_config_clone(&state)?;
    ensure_server_running_inner(&app, &state, &cfg).await
}

#[tauri::command]
async fn stop_server(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ServerStatus, AppError> {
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
    Ok(ServerStatus {
        running: false,
        port: None,
        url: None,
        source_id: None,
        source_label: None,
        root_dir: None,
        started_at: None,
    })
}

#[tauri::command]
async fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<BrowserLaunchResult, AppError> {
    let cfg = read_config_clone(&state)?;
    let _server = ensure_server_running_inner(&app, &state, &cfg).await?;
    let result = launch_browser_app(
        &state.app_data_dir,
        cfg.port,
        cfg.browser_choice,
        cfg.custom_browser_path.as_deref(),
        cfg.profile_mode,
        cfg.benchmark_unbounded_fps,
    )?;

    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Spuštěn {} (PID {}) v režimu --app={} (profil: {:?}, bez limitu FPS: {}).",
            result.browser_name,
            result.pid,
            result.url,
            result.profile_mode,
            result.benchmark_unbounded_fps
        ),
    );
    Ok(result)
}

#[tauri::command]
async fn list_versions_cmd(state: State<'_, AppState>) -> Result<Vec<InstalledVersion>, AppError> {
    list_installed_versions(&state.versions_dir())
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
        )
    })
    .await
    .map_err(|err| AppError::io("Chyba při rozbalování .zip buildu na pozadí.", err))??;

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
async fn fetch_github_releases_cmd(
    state: State<'_, AppState>,
) -> Result<Vec<GithubReleaseInfo>, AppError> {
    let installed = list_installed_versions(&state.versions_dir())?;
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
) -> Result<InstalledVersion, AppError> {
    state.append_log(
        Some(&app),
        "info",
        &format!("Zahájeno stahování {asset_name} pro release {tag_name}…"),
    );
    let installed = download_github_release_asset(
        &app,
        &state.versions_dir(),
        &tag_name,
        &release_name,
        &asset_name,
        &download_url,
    )
    .await?;
    state.append_log(
        Some(&app),
        "info",
        &format!("Release {tag_name} úspěšně nainstalován jako {}.", installed.id),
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
    delete_installed_version(&state.versions_dir(), &id, active_root.as_deref())?;

    let mut cfg = read_config_clone(&state)?;
    if cfg.active_source == format!("version:{id}") {
        cfg.active_source = "dev".to_string();
        save_config_atomic(&state.config_path, &cfg)?;
        if let Ok(mut guard) = state.config.lock() {
            *guard = cfg;
        }
    }

    state.append_log(
        Some(&app),
        "info",
        &format!("Odstraněna verze z knihovny: {id}"),
    );
    Ok(())
}

#[tauri::command]
async fn list_backups_cmd(state: State<'_, AppState>) -> Result<Vec<SaveBackupEntry>, AppError> {
    list_backups(&state.backups_dir())
}

#[tauri::command]
async fn import_backup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    source_path: String,
) -> Result<SaveBackupEntry, AppError> {
    let entry = import_backup(Path::new(source_path.trim()), &state.backups_dir())?;
    state.append_log(
        Some(&app),
        "info",
        &format!("Naimportována záloha savu: {}", entry.file_name),
    );
    Ok(entry)
}

#[tauri::command]
async fn export_backup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    dest_path: String,
) -> Result<(), AppError> {
    export_backup(&state.backups_dir(), &id, Path::new(dest_path.trim()))?;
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
    delete_backup(&state.backups_dir(), &id)?;
    state.append_log(Some(&app), "info", &format!("Smazána záloha savu: {id}"));
    Ok(())
}

#[tauri::command]
async fn open_folder(state: State<'_, AppState>, target: String) -> Result<(), AppError> {
    let path = match target.as_str() {
        "data" => state.app_data_dir.clone(),
        "backups" => state.backups_dir(),
        "versions" => state.versions_dir(),
        "isolatedProfile" => {
            let p = state.isolated_profile_dir();
            fs::create_dir_all(&p)
                .map_err(|err| AppError::io("Nepodařilo se připravit složku odděleného profilu.", err))?;
            p
        }
        "devRepo" => {
            let cfg = read_config_clone(&state)?;
            let raw = cfg.dev_repo_path.ok_or_else(|| {
                AppError::not_found("Cesta k dev repozitáři není nastavena.", "devRepoPath is None")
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

#[tauri::command]
async fn open_release_url(app: AppHandle, url: String) -> Result<(), AppError> {
    let parsed = url::Url::parse(url.trim()).map_err(|err| {
        AppError::invalid_input("Neplatný odkaz na release.", err.to_string())
    })?;
    if parsed.scheme() != "https"
        || parsed.host_str() != Some("github.com")
        || !parsed.path().starts_with("/rsvora-bit/Tideland")
    {
        return Err(AppError::invalid_input(
            "Otevírání odkazů je omezeno na repozitář rsvora-bit/Tideland.",
            url,
        ));
    }

    app.opener()
        .open_url(parsed.as_str(), None::<&str>)
        .map_err(|err| AppError::io("Nepodařilo se otevřít stránku release v prohlížeči.", err))
}

#[tauri::command]
async fn get_hero_backdrop(state: State<'_, AppState>) -> Result<Option<String>, AppError> {
    let cfg = read_config_clone(&state)?;
    let mut candidates: Vec<PathBuf> = Vec::new();

    if cfg.active_source == "dev" {
        if let Some(repo) = cfg.dev_repo_path.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let root = PathBuf::from(repo);
            candidates.push(root.join("dist").join("assets").join("world-art").join("ui-v19").join("coast.webp"));
            candidates.push(root.join("dist").join("assets").join("coast.webp"));
            candidates.push(root.join("public").join("assets").join("world-art").join("ui-v19").join("coast.webp"));
            candidates.push(root.join("public").join("assets").join("coast.webp"));
            candidates.push(root.join("public").join("coast.webp"));
        }
    } else if let Some(version_id) = cfg.active_source.strip_prefix("version:") {
        if config::is_safe_identifier(version_id) {
            let dist = state.versions_dir().join(version_id).join("dist");
            candidates.push(dist.join("assets").join("world-art").join("ui-v19").join("coast.webp"));
            candidates.push(dist.join("assets").join("coast.webp"));
            candidates.push(dist.join("coast.webp"));
        }
    }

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
        // Basic RIFF....WEBP magic verification
        if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
            let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
            return Ok(Some(format!("data:image/webp;base64,{encoded}")));
        }
    }

    Ok(None)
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
fn parse_release_notes(tag: String, body: String) -> ChangelogPreview {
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
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(initial_state)
        .invoke_handler(tauri::generate_handler![
            get_launcher_snapshot,
            update_config,
            select_dev_repo,
            refresh_dev_status,
            trigger_dev_build,
            cancel_build,
            start_server_only,
            stop_server,
            launch_game,
            list_versions_cmd,
            import_zip_version,
            fetch_github_releases_cmd,
            download_github_release_cmd,
            delete_version_cmd,
            list_backups_cmd,
            import_backup_cmd,
            export_backup_cmd,
            delete_backup_cmd,
            open_folder,
            open_release_url,
            get_hero_backdrop,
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
        RunEvent::ExitRequested { .. } | RunEvent::Exit => {
            let state = app_handle.state::<AppState>();
            let auto_stop = state
                .config
                .lock()
                .map(|c| c.auto_stop_server_on_exit)
                .unwrap_or(true);
            let is_final_exit = matches!(event, RunEvent::Exit);

            if auto_stop || is_final_exit {
                let srv = state.server.clone();
                let build = state.active_build.clone();
                tauri::async_runtime::block_on(async move {
                    if let Some(handle) = srv.lock().await.take() {
                        handle.stop().await;
                    }
                    if is_final_exit {
                        let _ = cancel_dev_build(&build).await;
                    }
                });
            }
        }
        _ => {}
    });
}
