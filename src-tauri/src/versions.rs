use crate::config::is_safe_identifier;
use crate::error::AppError;
use base64::Engine;
use chrono::Local;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex as StdMutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;
use url::Url;
use zip::ZipArchive;

const MAX_ZIP_FILE_COUNT: usize = 10_000;
const MAX_ZIP_TOTAL_BYTES: u64 = 1_073_741_824; // 1 GiB
const MAX_ZIP_SINGLE_FILE_BYTES: u64 = 268_435_456; // 256 MiB
const GITHUB_RELEASES_URL: &str =
    "https://api.github.com/repos/rsvora-bit/Tideland/releases?per_page=15";
pub const LAUNCHER_USER_AGENT: &str = concat!("Tideland-Launcher/", env!("CARGO_PKG_VERSION"));

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);
static VERSION_REPLACE_LOCK: StdMutex<()> = StdMutex::new(());

const REPLACE_IN_PROGRESS: &str = ".replace-in-progress";
const REPLACE_COMMITTED: &str = ".replace-committed";
const REPLACE_OLD_DIST: &str = ".replace-old-dist";
const REPLACE_TEMP_DIST: &str = ".replace-tmp-dist";
const REPLACE_META_BACKUP: &str = ".replace-meta-backup";
const REPLACE_MANIFEST_BACKUP: &str = ".replace-manifest-backup";
const REPLACE_NO_MANIFEST: &str = ".replace-no-manifest";

fn write_synced_file(path: &Path, bytes: &[u8]) -> Result<(), AppError> {
    let mut file = fs::File::create(path)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit transakční soubor aktualizace.", err))?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|err| AppError::io("Nepodařilo se uložit transakční soubor aktualizace.", err))
}

fn recover_interrupted_version_directory(version_dir: &Path) -> Result<(), AppError> {
    let in_progress = version_dir.join(REPLACE_IN_PROGRESS);
    let committed = version_dir.join(REPLACE_COMMITTED);
    let old_dist = version_dir.join(REPLACE_OLD_DIST);
    let target_dist = version_dir.join("dist");
    if in_progress.is_file() {
        if committed.is_file() {
            if old_dist.exists() {
                // The update is finished, so a locked old folder must not hide the version.
                // The markers stay and the next read tries again.
                if let Err(err) = fs::remove_dir_all(&old_dist) {
                    eprintln!("WARN: cannot delete {} yet: {err}", old_dist.display());
                    return Ok(());
                }
            }
        } else if old_dist.exists() {
            if target_dist.exists() {
                fs::remove_dir_all(&target_dist).map_err(|err| {
                    AppError::io("Nepodařilo se vrátit původní distribuci.", err)
                })?;
            }
            fs::rename(&old_dist, &target_dist)
                .map_err(|err| AppError::io("Nepodařilo se obnovit původní distribuci.", err))?;
            let meta_backup = version_dir.join(REPLACE_META_BACKUP);
            if meta_backup.is_file() {
                fs::copy(&meta_backup, version_dir.join("meta.json")).map_err(|err| {
                    AppError::io("Nepodařilo se obnovit metadata původní verze.", err)
                })?;
            }
            let manifest_backup = version_dir.join(REPLACE_MANIFEST_BACKUP);
            if manifest_backup.is_file() {
                fs::copy(&manifest_backup, version_dir.join("manifest.json")).map_err(|err| {
                    AppError::io("Nepodařilo se obnovit manifest původní verze.", err)
                })?;
            } else if version_dir.join(REPLACE_NO_MANIFEST).is_file() {
                let _ = fs::remove_file(version_dir.join("manifest.json"));
            }
        }
    }
    for marker in [
        REPLACE_IN_PROGRESS,
        REPLACE_COMMITTED,
        REPLACE_META_BACKUP,
        REPLACE_MANIFEST_BACKUP,
        REPLACE_NO_MANIFEST,
    ] {
        let _ = fs::remove_file(version_dir.join(marker));
    }
    let temp_dist = version_dir.join(REPLACE_TEMP_DIST);
    if temp_dist.exists() {
        let _ = fs::remove_dir_all(temp_dist);
    }
    Ok(())
}

fn next_unique_tag() -> String {
    format!(
        "{}-{}",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    )
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum VersionSource {
    Zip,
    Github,
    Branch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledVersion {
    pub id: String,
    pub name: String,
    pub version: String,
    pub source: VersionSource,
    pub installed_at: String,
    pub size_bytes: u64,
    pub dist_path: String,
    #[serde(default)]
    pub release_tag: Option<String>,
    #[serde(default)]
    pub asset_name: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub commit_sha: Option<String>,
    #[serde(default)]
    pub commit_message: Option<String>,
    #[serde(default)]
    pub commit_date: Option<String>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub release_notes: Option<String>,
    #[serde(default)]
    pub changelog_snapshot: Option<String>,
    #[serde(default)]
    pub custom_label: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub last_played_at: Option<String>,
    #[serde(default)]
    pub play_count: u64,
    #[serde(default)]
    pub playtime_seconds: u64,
    #[serde(default)]
    pub checksum_status: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub file_count: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VersionMetadataFile {
    pub id: String,
    pub name: String,
    pub version: String,
    pub source: VersionSource,
    pub installed_at: String,
    pub size_bytes: u64,
    #[serde(default)]
    pub release_tag: Option<String>,
    #[serde(default)]
    pub asset_name: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub commit_sha: Option<String>,
    #[serde(default)]
    pub commit_message: Option<String>,
    #[serde(default)]
    pub commit_date: Option<String>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub release_notes: Option<String>,
    #[serde(default)]
    pub changelog_snapshot: Option<String>,
    #[serde(default)]
    pub custom_label: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub last_played_at: Option<String>,
    #[serde(default)]
    pub last_played_commit: Option<String>,
    #[serde(default)]
    pub play_count: u64,
    #[serde(default)]
    pub playtime_seconds: u64,
    #[serde(default)]
    pub checksum_status: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub file_count: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupSummary {
    pub deleted_count: usize,
    pub freed_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageUsageStats {
    pub versions_bytes: u64,
    pub git_cache_bytes: u64,
    #[serde(default)]
    pub git_cache_repo_bytes: u64,
    #[serde(default)]
    pub git_cache_worktree_bytes: u64,
    #[serde(default)]
    pub git_cache_node_modules_bytes: u64,
    #[serde(default)]
    pub save_backups_bytes: u64,
    #[serde(default)]
    pub browser_profiles_bytes: u64,
    #[serde(default)]
    pub total_app_bytes: u64,
    #[serde(default)]
    pub free_disk_bytes: Option<u64>,
    #[serde(default)]
    pub total_disk_bytes: Option<u64>,
    pub version_count: usize,
    pub unpinned_deletable_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestFileEntry {
    pub path: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionManifest {
    pub files: Vec<ManifestFileEntry>,
    pub total_bytes: u64,
    pub file_count: usize,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityReport {
    pub version_id: String,
    pub ok: bool,
    pub has_manifest: bool,
    pub checked_count: usize,
    pub missing_files: Vec<String>,
    pub corrupted_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GithubReleaseAssetInfo {
    pub name: String,
    pub download_url: String,
    pub size_bytes: u64,
    #[serde(default)]
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GithubReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub published_at: Option<String>,
    pub html_url: String,
    pub body: String,
    pub prerelease: bool,
    pub zip_asset: Option<GithubReleaseAssetInfo>,
    pub status_note: String,
    pub installed_version_id: Option<String>,
}

const MAX_DIFF_PREVIEW_BYTES: usize = 2 * 1024 * 1024;

fn is_trusted_diff_preview_url(url: &Url) -> bool {
    let path = url.path();
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && ((url.host_str() == Some("raw.githubusercontent.com")
            && path.starts_with("/rsvora-bit/Tideland/"))
            || (url.host_str() == Some("github.com")
                && path.starts_with("/rsvora-bit/Tideland/releases/download/")))
}

fn is_allowed_diff_preview_redirect(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && matches!(
            url.host_str(),
            Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com")
        )
}

pub async fn fetch_trusted_diff_preview(raw_url: &str) -> Result<String, AppError> {
    let url = Url::parse(raw_url)
        .map_err(|err| AppError::invalid_input("Neplatný odkaz náhledu.", err.to_string()))?;
    if !is_trusted_diff_preview_url(&url) {
        return Err(AppError::invalid_input(
            "Náhled lze načíst pouze z oficiálního repozitáře Tideland.",
            raw_url.to_string(),
        ));
    }
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|err| AppError::io("Nepodařilo se připravit stažení náhledu.", err))?;
    let mut response = client
        .get(url.clone())
        .header(reqwest::header::ACCEPT, "image/png,image/jpeg,image/webp")
        .send()
        .await
        .map_err(|err| AppError::io("Náhled změn se nepodařilo stáhnout.", err))?;
    if response.status().is_redirection() {
        let location = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::invalid_input("Přesměrování náhledu je neplatné.", "missing Location"))?;
        let target = url.join(location)
            .map_err(|err| AppError::invalid_input("Přesměrování náhledu je neplatné.", err.to_string()))?;
        if !is_allowed_diff_preview_redirect(&target) {
            return Err(AppError::invalid_input(
                "Přesměrování náhledu míří mimo důvěryhodné CDN GitHubu.",
                target.host_str().unwrap_or("unknown host").to_string(),
            ));
        }
        response = client
            .get(target)
            .header(reqwest::header::ACCEPT, "image/png,image/jpeg,image/webp")
            .send()
            .await
            .map_err(|err| AppError::io("Náhled změn se nepodařilo stáhnout.", err))?;
    }
    if !response.status().is_success()
        || response
            .content_length()
            .is_some_and(|size| size > MAX_DIFF_PREVIEW_BYTES as u64)
    {
        return Err(AppError::invalid_input(
            "Náhled má nepodporovaný stav nebo překračuje limit 2 MB.",
            response.status().to_string(),
        ));
    }
    let mime = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if !matches!(mime.as_str(), "image/png" | "image/jpeg" | "image/webp") {
        return Err(AppError::invalid_input(
            "Náhled není PNG, JPEG ani WebP obrázek.",
            mime,
        ));
    }
    let mut stream = response.bytes_stream();
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|err| AppError::io("Náhled změn se nepodařilo přečíst.", err))?;
        if bytes.len().saturating_add(chunk.len()) > MAX_DIFF_PREVIEW_BYTES {
            return Err(AppError::invalid_input(
                "Náhled překračuje limit 2 MB.",
                format!("more than {MAX_DIFF_PREVIEW_BYTES} bytes"),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Err(AppError::invalid_input("Náhled je prázdný.", "0 bytes".to_string()));
    }
    let valid_signature = match mime.as_str() {
        "image/png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/jpeg" => bytes.starts_with(&[0xff, 0xd8, 0xff]),
        "image/webp" => bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        _ => false,
    };
    if !valid_signature {
        return Err(AppError::invalid_input(
            "Obsah náhledu neodpovídá deklarovanému typu obrázku.",
            mime,
        ));
    }
    Ok(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub tag_name: String,
    pub asset_name: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<u8>,
    #[serde(default)]
    pub speed_bytes_per_sec: Option<u64>,
    #[serde(default)]
    pub eta_seconds: Option<u64>,
    pub phase: String, // "downloading" | "extracting" | "done"
}

#[derive(Debug, Deserialize)]
struct ApiGithubRelease {
    tag_name: String,
    name: Option<String>,
    published_at: Option<String>,
    html_url: String,
    body: Option<String>,
    prerelease: bool,
    draft: bool,
    #[serde(default)]
    assets: Vec<ApiGithubAsset>,
}

#[derive(Debug, Deserialize)]
struct ApiGithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}

pub fn parse_sha256_digest(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    let hex = s.strip_prefix("sha256:").unwrap_or(s).trim();
    if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(hex.to_ascii_lowercase())
    } else {
        None
    }
}

pub fn list_installed_versions(versions_root: &Path) -> Result<Vec<InstalledVersion>, AppError> {
    let _replace_guard = VERSION_REPLACE_LOCK.lock().map_err(|_| {
        AppError::new(
            "LOCK_ERROR",
            "Knihovna verzí je dočasně nedostupná.",
            "Version replacement lock is poisoned",
        )
    })?;
    list_installed_versions_unlocked(versions_root)
}

fn list_installed_versions_unlocked(
    versions_root: &Path,
) -> Result<Vec<InstalledVersion>, AppError> {
    if !versions_root.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(versions_root)
        .map_err(|err| AppError::io("Nepodařilo se načíst knihovnu verzí.", err))?;

    let mut list = Vec::new();
    for entry_res in entries {
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };
        let dir_path = entry.path();
        if !dir_path.is_dir() {
            continue;
        }
        let Some(dir_name) = dir_path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if dir_name.starts_with('.') || !is_safe_identifier(dir_name) {
            continue;
        }

        if let Err(err) = recover_interrupted_version_directory(&dir_path) {
            eprintln!(
                "WARN: skipping version folder {} after recovery failed: {}",
                dir_path.display(),
                err.message
            );
            continue;
        }

        let meta_path = dir_path.join("meta.json");
        let dist_dir = dir_path.join("dist");
        if !meta_path.is_file() || !dist_dir.join("index.html").is_file() {
            continue;
        }

        if let Ok(raw) = fs::read_to_string(&meta_path) {
            let clean_raw = raw.trim_start_matches('\u{FEFF}');
            if let Ok(meta) = serde_json::from_str::<VersionMetadataFile>(clean_raw) {
                if meta.id != dir_name {
                    continue;
                }
                list.push(InstalledVersion {
                    id: meta.id,
                    name: meta.name,
                    version: meta.version,
                    source: meta.source,
                    installed_at: meta.installed_at,
                    size_bytes: meta.size_bytes,
                    dist_path: dist_dir.to_string_lossy().to_string(),
                    release_tag: meta.release_tag,
                    asset_name: meta.asset_name,
                    branch: meta.branch,
                    commit_sha: meta.commit_sha,
                    commit_message: meta.commit_message,
                    commit_date: meta.commit_date,
                    pinned: meta.pinned,
                    release_notes: meta.release_notes,
                    changelog_snapshot: meta.changelog_snapshot,
                    custom_label: meta.custom_label,
                    note: meta.note,
                    last_played_at: meta.last_played_at,
                    play_count: meta.play_count,
                    playtime_seconds: meta.playtime_seconds,
                    checksum_status: meta.checksum_status,
                    sha256: meta.sha256,
                    file_count: meta.file_count,
                });
            }
        }
    }

    list.sort_by(|a, b| b.installed_at.cmp(&a.installed_at));
    Ok(list)
}

/// Unpinned branch builds that are neither the newest of their branch, preserved nor running.
fn obsolete_branch_versions(
    versions_root: &Path,
    preserve_ids: &[String],
    active_server_root: Option<&Path>,
) -> Result<Vec<InstalledVersion>, AppError> {
    let mut list = list_installed_versions_unlocked(versions_root)?;
    let active_root = active_server_root.and_then(|path| fs::canonicalize(path).ok());
    let mut newest_kept_by_branch = std::collections::HashSet::new();
    list.retain(|version| {
        if version.source != VersionSource::Branch || version.pinned {
            return false;
        }
        let Some(branch) = version.branch.as_deref() else {
            return false;
        };
        let active = active_root.as_ref().is_some_and(|active| {
            fs::canonicalize(&version.dist_path).ok().as_ref() == Some(active)
        });
        // Newest first: a preserved build also counts as the one kept for its branch.
        let newest = newest_kept_by_branch.insert(branch.to_string());
        !newest && !active && !preserve_ids.contains(&version.id)
    });
    Ok(list)
}

fn lock_version_changes() -> Result<std::sync::MutexGuard<'static, ()>, AppError> {
    VERSION_REPLACE_LOCK.lock().map_err(|_| {
        AppError::new(
            "LOCK_ERROR",
            "Knihovna verzí je dočasně nedostupná.",
            "Version cleanup lock is poisoned",
        )
    })
}

/// What an automatic cleanup would delete, for the confirmation dialog.
pub fn preview_obsolete_branch_versions(
    versions_root: &Path,
    preserve_ids: &[String],
    active_server_root: Option<&Path>,
) -> Result<Vec<InstalledVersion>, AppError> {
    let _guard = lock_version_changes()?;
    obsolete_branch_versions(versions_root, preserve_ids, active_server_root)
}

/// Deletes obsolete branch builds. `only_ids` limits the cleanup to builds the user has seen.
pub fn cleanup_obsolete_branch_versions(
    versions_root: &Path,
    preserve_ids: &[String],
    active_server_root: Option<&Path>,
    only_ids: Option<&[String]>,
) -> Result<CleanupSummary, AppError> {
    let _guard = lock_version_changes()?;
    let mut summary = CleanupSummary {
        deleted_count: 0,
        freed_bytes: 0,
    };
    for version in obsolete_branch_versions(versions_root, preserve_ids, active_server_root)? {
        if only_ids.is_some_and(|ids| !ids.contains(&version.id)) {
            continue;
        }
        delete_installed_version(versions_root, &version.id, active_server_root)?;
        summary.deleted_count += 1;
        summary.freed_bytes = summary.freed_bytes.saturating_add(version.size_bytes);
    }
    Ok(summary)
}

#[derive(Debug, Clone)]
pub struct VersionInstallOptions {
    pub display_name: Option<String>,
    pub version_label: Option<String>,
    pub source: VersionSource,
    pub release_tag: Option<String>,
    pub asset_name: Option<String>,
    pub branch: Option<String>,
    pub commit_sha: Option<String>,
    pub commit_message: Option<String>,
    pub commit_date: Option<String>,
    pub pinned: bool,
    pub release_notes: Option<String>,
    pub changelog_snapshot: Option<String>,
    pub sha256: Option<String>,
    pub checksum_status: Option<String>,
}

pub fn extract_zip_to_staging_dir(
    zip_path: &Path,
    versions_root: &Path,
) -> Result<(PathBuf, PathBuf), AppError> {
    if !zip_path.is_file() {
        return Err(AppError::not_found(
            "Vybraný .zip archiv neexistuje.",
            zip_path.display().to_string(),
        ));
    }

    let archive_meta = fs::metadata(zip_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst velikost .zip archivu.", err))?;
    if archive_meta.len() > MAX_ZIP_TOTAL_BYTES {
        return Err(AppError::invalid_input(
            "Archiv .zip překračuje povolený limit 1 GB.",
            format!("zip_size={}", archive_meta.len()),
        ));
    }
    check_free_disk_space_for_build(versions_root)?;
    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit složku verzí.", err))?;

    let staging_dir = versions_root.join(format!(".tmp-extract-staging-{}", next_unique_tag()));
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }
    fs::create_dir_all(&staging_dir)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit dočasnou složku pro rozbalení.", err))?;

    let extract_res = (|| -> Result<PathBuf, AppError> {
        let file = fs::File::open(zip_path)
            .map_err(|err| AppError::io("Nepodařilo se otevřít .zip archiv.", err))?;
        extract_zip_reader_safely(file, &staging_dir)?;
        detect_extracted_dist_root(&staging_dir)
    })();

    match extract_res {
        Ok(source_dist) => Ok((staging_dir, source_dist)),
        Err(err) => {
            let _ = fs::remove_dir_all(&staging_dir);
            Err(err)
        }
    }
}

pub fn import_zip_build(
    zip_path: &Path,
    versions_root: &Path,
    display_name: Option<String>,
    version_label: Option<String>,
    source: VersionSource,
    release_tag: Option<String>,
    asset_name: Option<String>,
    release_notes: Option<String>,
) -> Result<InstalledVersion, AppError> {
    if !zip_path.is_file() {
        return Err(AppError::not_found(
            "Vybraný .zip archiv neexistuje.",
            zip_path.display().to_string(),
        ));
    }

    let archive_meta = fs::metadata(zip_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst velikost .zip archivu.", err))?;
    if archive_meta.len() > MAX_ZIP_TOTAL_BYTES {
        return Err(AppError::invalid_input(
            "Archiv .zip překračuje povolený limit 1 GB.",
            format!("zip_size={}", archive_meta.len()),
        ));
    }
    check_free_disk_space_for_build(versions_root)?;

    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit složku verzí.", err))?;

    let stem = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("tideland-build");
    let raw_name = display_name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| stem.to_string());
    let version = version_label
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| raw_name.clone());

    let safe_id = allocate_unique_version_id(versions_root, &raw_name);
    let staging_dir = versions_root.join(format!(".tmp-extract-{}-{}", safe_id, next_unique_tag()));
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }
    fs::create_dir_all(&staging_dir)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit dočasnou složku pro rozbalení.", err))?;

    let extract_result = (|| -> Result<InstalledVersion, AppError> {
        let file = fs::File::open(zip_path)
            .map_err(|err| AppError::io("Nepodařilo se otevřít .zip archiv.", err))?;
        extract_zip_reader_safely(file, &staging_dir)?;

        let source_dist = detect_extracted_dist_root(&staging_dir)?;
        finalize_version_from_dir(
            &source_dist,
            versions_root,
            &safe_id,
            VersionInstallOptions {
                display_name: Some(raw_name),
                version_label: Some(version),
                source,
                release_tag,
                asset_name,
                branch: None,
                commit_sha: None,
                commit_message: None,
                commit_date: None,
                pinned: false,
                release_notes,
                changelog_snapshot: None,
                sha256: None,
                checksum_status: None,
            },
            true,
        )
    })();

    let _ = fs::remove_dir_all(&staging_dir);
    extract_result
}

/// Copies an unpacked build into the library. The original stays where it is.
pub fn import_game_folder(dir: &Path, versions_root: &Path, name: String) -> Result<InstalledVersion, AppError> {
    let size = compute_dir_size(dir)?;
    if size > MAX_ZIP_TOTAL_BYTES {
        return Err(AppError::invalid_input(
            "Složka se hrou překračuje povolený limit 1 GB.",
            format!("size={size}"),
        ));
    }
    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit složku verzí.", err))?;
    check_free_disk_space(versions_root, size.saturating_add(256 * 1024 * 1024))?;
    install_dist_dir_as_version(
        dir,
        versions_root,
        &name,
        VersionInstallOptions {
            display_name: Some(name.clone()),
            version_label: None,
            source: VersionSource::Zip,
            release_tag: None,
            asset_name: None,
            branch: None,
            commit_sha: None,
            commit_message: None,
            commit_date: None,
            pinned: false,
            release_notes: None,
            changelog_snapshot: None,
            sha256: None,
            checksum_status: None,
        },
    )
}

pub fn install_dist_dir_as_version(
    source_dist: &Path,
    versions_root: &Path,
    preferred_id_hint: &str,
    opts: VersionInstallOptions,
) -> Result<InstalledVersion, AppError> {
    if !source_dist.join("index.html").is_file() {
        return Err(AppError::invalid_input(
            "Sestavený build neobsahuje soubor index.html.",
            source_dist.display().to_string(),
        ));
    }
    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit složku verzí.", err))?;

    let safe_id = allocate_unique_version_id(versions_root, preferred_id_hint);
    let staging_dir = versions_root.join(format!(".tmp-copy-{}-{}", safe_id, next_unique_tag()));
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }
    fs::create_dir_all(&staging_dir)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit dočasnou složku pro kopii buildu.", err))?;

    let res = (|| -> Result<InstalledVersion, AppError> {
        copy_dir_recursive(source_dist, &staging_dir)?;
        finalize_version_from_dir(&staging_dir, versions_root, &safe_id, opts, true)
    })();

    let _ = fs::remove_dir_all(&staging_dir);
    res
}

fn finalize_version_from_dir(
    source_dist: &Path,
    versions_root: &Path,
    safe_id: &str,
    opts: VersionInstallOptions,
    move_source: bool,
) -> Result<InstalledVersion, AppError> {
    let size_bytes = compute_dir_size(source_dist)?;
    let target_dir = versions_root.join(safe_id);
    let target_dist = target_dir.join("dist");
    fs::create_dir_all(&target_dir)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit cílovou složku verze.", err))?;

    if move_source {
        if let Err(err) = fs::rename(source_dist, &target_dist) {
            let _ = fs::remove_dir_all(&target_dir);
            return Err(AppError::io(
                "Nepodařilo se přesunout build do knihovny verzí.",
                err,
            ));
        }
    } else if let Err(err) = copy_dir_recursive(source_dist, &target_dist) {
        let _ = fs::remove_dir_all(&target_dir);
        return Err(err);
    }

    let installed_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let name = opts
        .display_name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| safe_id.to_string());
    let version = opts
        .version_label
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| name.clone());

    let (file_count, _) = generate_and_write_manifest(&target_dir)?;

    let meta = VersionMetadataFile {
        id: safe_id.to_string(),
        name,
        version,
        source: opts.source,
        installed_at,
        size_bytes,
        release_tag: opts.release_tag,
        asset_name: opts.asset_name,
        branch: opts.branch,
        commit_sha: opts.commit_sha,
        commit_message: opts.commit_message,
        commit_date: opts.commit_date,
        pinned: opts.pinned,
        release_notes: opts.release_notes,
        changelog_snapshot: opts.changelog_snapshot,
        custom_label: None,
        note: None,
        last_played_at: None,
        last_played_commit: None,
        play_count: 0,
        playtime_seconds: 0,
        checksum_status: opts
            .checksum_status
            .or_else(|| Some(if opts.sha256.is_some() { "verified" } else { "unverified" }.to_string())),
        sha256: opts.sha256,
        file_count: Some(file_count),
    };

    write_version_meta_atomic(&target_dir, &meta).map_err(|err| {
        let _ = fs::remove_dir_all(&target_dir);
        err
    })?;

    Ok(InstalledVersion {
        id: meta.id,
        name: meta.name,
        version: meta.version,
        source: meta.source,
        installed_at: meta.installed_at,
        size_bytes: meta.size_bytes,
        dist_path: target_dist.to_string_lossy().to_string(),
        release_tag: meta.release_tag,
        asset_name: meta.asset_name,
        branch: meta.branch,
        commit_sha: meta.commit_sha,
        commit_message: meta.commit_message,
        commit_date: meta.commit_date,
        pinned: meta.pinned,
        release_notes: meta.release_notes,
        changelog_snapshot: meta.changelog_snapshot,
        custom_label: meta.custom_label,
        note: meta.note,
        last_played_at: meta.last_played_at,
        play_count: meta.play_count,
        playtime_seconds: meta.playtime_seconds,
        checksum_status: meta.checksum_status,
        sha256: meta.sha256,
        file_count: meta.file_count,
    })
}

pub fn sha256_file_hex(path: &Path) -> Result<String, AppError> {
    let mut file = fs::File::open(path)
        .map_err(|err| AppError::io("Nepodařilo se otevřít soubor pro výpočet SHA-256.", err))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|err| AppError::io("Chyba při čtení souboru pro SHA-256.", err))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{b:02x}");
    }
    Ok(hex)
}

pub fn generate_and_write_manifest(version_dir: &Path) -> Result<(usize, u64), AppError> {
    let dist_dir = version_dir.join("dist");
    if !dist_dir.is_dir() {
        return Err(AppError::not_found(
            "Složka dist/ ve verzi neexistuje.",
            dist_dir.display().to_string(),
        ));
    }

    let mut files: Vec<ManifestFileEntry> = Vec::new();
    let mut stack = vec![dist_dir.clone()];
    let mut total_bytes: u64 = 0;

    while let Some(current) = stack.pop() {
        let entries = fs::read_dir(&current)
            .map_err(|err| AppError::io("Nepodařilo se přečíst složku dist/.", err))?;
        for entry_res in entries {
            let entry =
                entry_res.map_err(|err| AppError::io("Chyba při čtení položky dist/.", err))?;
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            let path = entry.path();
            if ft.is_dir() {
                stack.push(path);
            } else if ft.is_file() {
                let rel = path
                    .strip_prefix(&dist_dir)
                    .map_err(|err| AppError::io("Chyba relativní cesty manifestu.", err))?;
                let rel_norm = rel.to_string_lossy().replace('\\', "/");
                let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                let sha256 = sha256_file_hex(&path)?;
                total_bytes = total_bytes.saturating_add(size_bytes);
                files.push(ManifestFileEntry {
                    path: rel_norm,
                    size_bytes,
                    sha256,
                });
            }
        }
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));
    let file_count = files.len();
    let manifest = VersionManifest {
        files,
        total_bytes,
        file_count,
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|err| AppError::io("Nepodařilo se serializovat manifest.json.", err))?;
    let tmp = version_dir.join(format!("manifest.json.tmp.{}", next_unique_tag()));
    let final_path = version_dir.join("manifest.json");
    let res = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()?;
        Ok(())
    })();
    res.and_then(|_| fs::rename(&tmp, &final_path)).map_err(|err| {
        let _ = fs::remove_file(&tmp);
        AppError::io("Nepodařilo se uložit manifest.json.", err)
    })?;

    Ok((file_count, total_bytes))
}

pub fn verify_version_integrity(
    versions_root: &Path,
    id: &str,
) -> Result<IntegrityReport, AppError> {
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    let dist_dir = version_dir.join("dist");
    if !dist_dir.is_dir() {
        return Err(AppError::not_found(
            "Vybraná verze v knihovně neexistuje.",
            version_dir.display().to_string(),
        ));
    }

    let manifest_path = version_dir.join("manifest.json");
    if !manifest_path.is_file() {
        return Ok(IntegrityReport {
            version_id: id.to_string(),
            ok: false,
            has_manifest: false,
            checked_count: 0,
            missing_files: Vec::new(),
            corrupted_files: Vec::new(),
        });
    }

    let raw = fs::read_to_string(&manifest_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst manifest.json.", err))?;
    let manifest: VersionManifest = serde_json::from_str(raw.trim_start_matches('\u{FEFF}'))
        .map_err(|err| AppError::invalid_input("Poškozený soubor manifest.json.", err.to_string()))?;

    let mut missing_files = Vec::new();
    let mut corrupted_files = Vec::new();
    let mut checked_count = 0usize;
    let mut has_index_html = false;
    let canon_dist = fs::canonicalize(&dist_dir)
        .map_err(|err| AppError::io("Nepodařilo se ověřit složku dist/.", err))?;

    'entry: for entry in &manifest.files {
        checked_count += 1;
        if entry.path == "index.html" {
            has_index_html = true;
        }
        let mut target = dist_dir.clone();
        for seg in entry.path.split('/') {
            if seg.is_empty()
                || seg == "."
                || seg == ".."
                || seg.contains('\\')
                || seg.contains(':')
                || seg.contains('\0')
            {
                corrupted_files.push(entry.path.clone());
                continue 'entry;
            }
            target.push(seg);
        }
        if let Ok(meta) = fs::symlink_metadata(&target) {
            if meta.file_type().is_symlink() {
                corrupted_files.push(entry.path.clone());
                continue 'entry;
            }
        }
        let Ok(canon_target) = fs::canonicalize(&target) else {
            missing_files.push(entry.path.clone());
            continue 'entry;
        };
        if !canon_target.starts_with(&canon_dist) || !canon_target.is_file() {
            corrupted_files.push(entry.path.clone());
            continue 'entry;
        }
        let actual_size = fs::metadata(&canon_target).map(|m| m.len()).unwrap_or(0);
        if actual_size != entry.size_bytes {
            corrupted_files.push(entry.path.clone());
            continue 'entry;
        }
        match sha256_file_hex(&canon_target) {
            Ok(actual_sha) if actual_sha == entry.sha256 => {}
            _ => corrupted_files.push(entry.path.clone()),
        }
    }

    if !has_index_html {
        missing_files.push("index.html".to_string());
    }

    let ok = missing_files.is_empty() && corrupted_files.is_empty();
    Ok(IntegrityReport {
        version_id: id.to_string(),
        ok,
        has_manifest: true,
        checked_count,
        missing_files,
        corrupted_files,
    })
}

pub fn create_baseline_manifest(
    versions_root: &Path,
    id: &str,
) -> Result<IntegrityReport, AppError> {
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    let (file_count, _) = generate_and_write_manifest(&version_dir)?;

    let meta_path = version_dir.join("meta.json");
    if meta_path.is_file() {
        if let Ok(raw) = fs::read_to_string(&meta_path) {
            if let Ok(mut meta) =
                serde_json::from_str::<VersionMetadataFile>(raw.trim_start_matches('\u{FEFF}'))
            {
                meta.file_count = Some(file_count);
                if meta.checksum_status.is_none() {
                    meta.checksum_status = Some("manifest".to_string());
                }
                let _ = write_version_meta_atomic(&version_dir, &meta);
            }
        }
    }

    verify_version_integrity(versions_root, id)
}

pub fn find_replaceable_branch_slot(
    versions_root: &Path,
    branch: &str,
    commit_sha: &str,
    replace_any_commit: bool,
    active_server_root: Option<&Path>,
) -> Option<InstalledVersion> {
    let installed = list_installed_versions(versions_root).ok()?;
    let canon_server = active_server_root.and_then(|p| fs::canonicalize(p).ok());
    installed.into_iter().find(|v| {
        !v.pinned
            && v.source == VersionSource::Branch
            && v.branch.as_deref() == Some(branch)
            && (replace_any_commit
                || v.commit_sha
                    .as_deref()
                    .is_some_and(|installed_sha| crate::branches::same_commit_sha(installed_sha, commit_sha)))
            && match &canon_server {
                Some(srv) => fs::canonicalize(&v.dist_path).ok().as_ref() != Some(srv),
                None => true,
            }
    })
}

pub fn replace_version_dist_preserving_meta(
    versions_root: &Path,
    id: &str,
    source_dist: &Path,
    move_source: bool,
    new_version: Option<String>,
    new_commit_sha: Option<String>,
    new_commit_message: Option<String>,
    new_commit_date: Option<String>,
    new_changelog_snapshot: Option<String>,
    new_checksum_status: Option<String>,
) -> Result<InstalledVersion, AppError> {
    let _replace_guard = VERSION_REPLACE_LOCK.lock().map_err(|_| {
        AppError::new(
            "LOCK_ERROR",
            "Aktualizace instalace je dočasně nedostupná.",
            "Version replacement lock is poisoned",
        )
    })?;
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    recover_interrupted_version_directory(&version_dir)?;
    let meta_path = version_dir.join("meta.json");
    if !meta_path.is_file() {
        return Err(AppError::not_found(
            "Cílová verze pro nahrazení neexistuje.",
            version_dir.display().to_string(),
        ));
    }

    let raw = fs::read_to_string(&meta_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("Poškozený meta.json verze.", err.to_string())
        })?;

    let size_bytes = compute_dir_size(source_dist)?;
    let tmp_dist = version_dir.join(REPLACE_TEMP_DIST);
    let old_dist = version_dir.join(REPLACE_OLD_DIST);
    let meta_backup = version_dir.join(REPLACE_META_BACKUP);
    let manifest_backup = version_dir.join(REPLACE_MANIFEST_BACKUP);
    let no_manifest = version_dir.join(REPLACE_NO_MANIFEST);
    let in_progress = version_dir.join(REPLACE_IN_PROGRESS);
    let committed = version_dir.join(REPLACE_COMMITTED);
    if old_dist.exists() {
        return Err(AppError::conflict(
            "Soubory z předchozí aktualizace ještě nejde smazat. Zkus to za chvíli znovu.",
            old_dist.display().to_string(),
        ));
    }
    if tmp_dist.exists() {
        fs::remove_dir_all(&tmp_dist)
            .map_err(|err| AppError::io("Nepodařilo se vyčistit předchozí dočasný build.", err))?;
    }
    if move_source {
        fs::rename(source_dist, &tmp_dist)
            .map_err(|err| AppError::io("Nepodařilo se přesunout nový dist/.", err))?;
    } else {
        copy_dir_recursive(source_dist, &tmp_dist)?;
    }

    let target_dist = version_dir.join("dist");
    let original_meta = fs::read(&meta_path)
        .map_err(|err| AppError::io("Nepodařilo se připravit zálohu metadat.", err))?;
    write_synced_file(&meta_backup, &original_meta)?;
    let manifest_path = version_dir.join("manifest.json");
    if manifest_path.is_file() {
        let original_manifest = fs::read(&manifest_path)
            .map_err(|err| AppError::io("Nepodařilo se připravit zálohu manifestu.", err))?;
        write_synced_file(&manifest_backup, &original_manifest)?;
    } else {
        write_synced_file(&no_manifest, b"1")?;
    }
    if let Err(err) = write_synced_file(&in_progress, b"replace") {
        let _ = fs::remove_dir_all(&tmp_dist);
        let _ = fs::remove_file(&meta_backup);
        let _ = fs::remove_file(&manifest_backup);
        let _ = fs::remove_file(&no_manifest);
        return Err(err);
    }
    if target_dist.exists() {
        fs::rename(&target_dist, &old_dist)
            .map_err(|err| {
                let _ = recover_interrupted_version_directory(&version_dir);
                AppError::io("Nepodařilo se připravit výměnu složky dist/.", err)
            })?;
    }

    if let Err(err) = fs::rename(&tmp_dist, &target_dist) {
        let _ = recover_interrupted_version_directory(&version_dir);
        return Err(AppError::io("Nepodařilo se aktivovat nový dist/.", err));
    }

    let (file_count, _) = match generate_and_write_manifest(&version_dir) {
        Ok(res) => res,
        Err(err) => {
            let _ = recover_interrupted_version_directory(&version_dir);
            return Err(err);
        }
    };

    meta.size_bytes = size_bytes;
    meta.installed_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    meta.file_count = Some(file_count);
    meta.sha256 = None;
    if let Some(version) = new_version {
        meta.version = version;
    }
    if let Some(new_sha) = new_commit_sha {
        let short = |sha: &str| format!("({})", sha.chars().take(7).collect::<String>());
        if let Some(old_sha) = meta.commit_sha.as_deref() {
            meta.name = meta.name.replace(&short(old_sha), &short(&new_sha));
        }
        meta.commit_sha = Some(new_sha);
    }
    if new_commit_message.is_some() {
        meta.commit_message = new_commit_message;
    }
    if new_commit_date.is_some() {
        meta.commit_date = new_commit_date;
    }
    if new_changelog_snapshot.is_some() {
        meta.changelog_snapshot = new_changelog_snapshot;
    }
    if new_checksum_status.is_some() {
        meta.checksum_status = new_checksum_status;
    }

    if let Err(err) = write_version_meta_atomic(&version_dir, &meta) {
        let _ = recover_interrupted_version_directory(&version_dir);
        return Err(err);
    }

    if let Err(err) = write_synced_file(&committed, b"committed") {
        let _ = recover_interrupted_version_directory(&version_dir);
        return Err(err);
    }
    recover_interrupted_version_directory(&version_dir)?;

    Ok(InstalledVersion {
        id: meta.id,
        name: meta.name,
        version: meta.version,
        source: meta.source,
        installed_at: meta.installed_at,
        size_bytes: meta.size_bytes,
        dist_path: target_dist.to_string_lossy().to_string(),
        release_tag: meta.release_tag,
        asset_name: meta.asset_name,
        branch: meta.branch,
        commit_sha: meta.commit_sha,
        commit_message: meta.commit_message,
        commit_date: meta.commit_date,
        pinned: meta.pinned,
        release_notes: meta.release_notes,
        changelog_snapshot: meta.changelog_snapshot,
        custom_label: meta.custom_label,
        note: meta.note,
        last_played_at: meta.last_played_at,
        play_count: meta.play_count,
        playtime_seconds: meta.playtime_seconds,
        checksum_status: meta.checksum_status,
        sha256: meta.sha256,
        file_count: meta.file_count,
    })
}

pub fn check_free_disk_space_for_build(app_data_dir: &Path) -> Result<(), AppError> {
    check_free_disk_space(app_data_dir, 1_073_741_824)
}

fn check_free_disk_space_for_download(app_data_dir: &Path, archive_bytes: u64) -> Result<(), AppError> {
    // Keep room for the archive plus the unpacked web build (conservatively 1.3x archive size).
    let required = required_download_space(archive_bytes);
    check_free_disk_space(app_data_dir, required)
}

fn required_download_space(archive_bytes: u64) -> u64 {
    archive_bytes.saturating_add(archive_bytes.saturating_mul(13) / 10)
        .max(1_073_741_824)
}

fn check_free_disk_space(app_data_dir: &Path, required: u64) -> Result<(), AppError> {
    let (free_opt, _) = crate::platform::disk_space_info(app_data_dir);
    if let Some(free) = free_opt {
        if free < required {
            return Err(AppError::invalid_input(
                format!(
                    "Na disku není dost místa. Je potřeba alespoň {:.2} GB, volných je {:.1} MB. Uvolněte místo před stažením.",
                    required as f64 / (1024.0 * 1024.0 * 1024.0),
                    free as f64 / (1024.0 * 1024.0)
                ),
                format!("free_disk_bytes={free};required_disk_bytes={required}"),
            ));
        }
    }
    Ok(())
}

fn write_version_meta_atomic(
    version_dir: &Path,
    meta: &VersionMetadataFile,
) -> Result<(), AppError> {
    let meta_json = serde_json::to_string_pretty(meta)
        .map_err(|err| AppError::io("Nepodařilo se serializovat meta.json verze.", err))?;
    let meta_tmp = version_dir.join(format!("meta.json.tmp.{}", next_unique_tag()));
    let meta_final = version_dir.join("meta.json");

    let write_res = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&meta_tmp)?;
        f.write_all(meta_json.as_bytes())?;
        f.sync_all()?;
        Ok(())
    })();

    write_res
        .and_then(|_| fs::rename(&meta_tmp, &meta_final))
        .map_err(|err| {
            let _ = fs::remove_file(&meta_tmp);
            AppError::io("Nepodařilo se uložit meta.json verze.", err)
        })
}

pub fn update_version_meta(
    versions_root: &Path,
    id: &str,
    custom_label: Option<String>,
    note: Option<String>,
) -> Result<InstalledVersion, AppError> {
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    let meta_path = version_dir.join("meta.json");
    if !meta_path.is_file() {
        return Err(AppError::not_found(
            "Vybraná verze v knihovně neexistuje.",
            version_dir.display().to_string(),
        ));
    }
    let raw = fs::read_to_string(&meta_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("Poškozený soubor meta.json verze.", err.to_string())
        })?;
    meta.custom_label = custom_label.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    meta.note = note.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    write_version_meta_atomic(&version_dir, &meta)?;

    Ok(InstalledVersion {
        id: meta.id,
        name: meta.name,
        version: meta.version,
        source: meta.source,
        installed_at: meta.installed_at,
        size_bytes: meta.size_bytes,
        dist_path: version_dir.join("dist").to_string_lossy().to_string(),
        release_tag: meta.release_tag,
        asset_name: meta.asset_name,
        branch: meta.branch,
        commit_sha: meta.commit_sha,
        commit_message: meta.commit_message,
        commit_date: meta.commit_date,
        pinned: meta.pinned,
        release_notes: meta.release_notes,
        changelog_snapshot: meta.changelog_snapshot,
        custom_label: meta.custom_label,
        note: meta.note,
        last_played_at: meta.last_played_at,
        play_count: meta.play_count,
        playtime_seconds: meta.playtime_seconds,
        checksum_status: meta.checksum_status,
        sha256: meta.sha256,
        file_count: meta.file_count,
    })
}

pub fn record_version_play_start(versions_root: &Path, id: &str) -> Result<(), AppError> {
    if !is_safe_identifier(id) {
        return Ok(());
    }
    let version_dir = versions_root.join(id);
    let meta_path = version_dir.join("meta.json");
    if !meta_path.is_file() {
        return Ok(());
    }
    let raw = fs::read_to_string(&meta_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("Poškozený soubor meta.json verze.", err.to_string())
        })?;
    meta.last_played_at = Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    meta.last_played_commit = meta.commit_sha.clone();
    meta.play_count = meta.play_count.saturating_add(1);
    write_version_meta_atomic(&version_dir, &meta)
}

/// The commit of this branch that was played last, in whichever slot.
pub fn last_played_commit(versions_root: &Path, branch: &str) -> Option<String> {
    let mut last: Option<(String, String)> = None;
    for dir in fs::read_dir(versions_root).ok()?.flatten().map(|e| e.path()) {
        let Some(meta) = fs::read_to_string(dir.join("meta.json"))
            .ok()
            .and_then(|raw| serde_json::from_str::<VersionMetadataFile>(raw.trim_start_matches('\u{FEFF}')).ok())
        else {
            continue;
        };
        let Some(played) = meta.last_played_at.filter(|_| meta.branch.as_deref() == Some(branch)) else {
            continue;
        };
        // Slots played before v0.8.0 have no note of the commit. It is known when they were not replaced since.
        let commit = meta.last_played_commit.or(if played >= meta.installed_at { meta.commit_sha } else { None });
        if let Some(commit) = commit {
            if last.as_ref().is_none_or(|(at, _)| *at < played) {
                last = Some((played, commit));
            }
        }
    }
    last.map(|(_, commit)| commit)
}

pub fn record_version_playtime(
    versions_root: &Path,
    id: &str,
    delta_seconds: u64,
) -> Result<(), AppError> {
    if delta_seconds == 0 || !is_safe_identifier(id) {
        return Ok(());
    }
    let version_dir = versions_root.join(id);
    let meta_path = version_dir.join("meta.json");
    if !meta_path.is_file() {
        return Ok(());
    }
    let raw = fs::read_to_string(&meta_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("Poškozený soubor meta.json verze.", err.to_string())
        })?;
    meta.playtime_seconds = meta.playtime_seconds.saturating_add(delta_seconds);
    write_version_meta_atomic(&version_dir, &meta)
}

pub fn set_version_pinned(
    versions_root: &Path,
    id: &str,
    pinned: bool,
) -> Result<InstalledVersion, AppError> {
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    let meta_path = version_dir.join("meta.json");
    if !meta_path.is_file() {
        return Err(AppError::not_found(
            "Vybraná verze v knihovně neexistuje.",
            version_dir.display().to_string(),
        ));
    }
    let raw = fs::read_to_string(&meta_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("Poškozený soubor meta.json verze.", err.to_string())
        })?;
    meta.pinned = pinned;
    write_version_meta_atomic(&version_dir, &meta)?;

    Ok(InstalledVersion {
        id: meta.id,
        name: meta.name,
        version: meta.version,
        source: meta.source,
        installed_at: meta.installed_at,
        size_bytes: meta.size_bytes,
        dist_path: version_dir.join("dist").to_string_lossy().to_string(),
        release_tag: meta.release_tag,
        asset_name: meta.asset_name,
        branch: meta.branch,
        commit_sha: meta.commit_sha,
        commit_message: meta.commit_message,
        commit_date: meta.commit_date,
        pinned: meta.pinned,
        release_notes: meta.release_notes,
        changelog_snapshot: meta.changelog_snapshot,
        custom_label: meta.custom_label,
        note: meta.note,
        last_played_at: meta.last_played_at,
        play_count: meta.play_count,
        playtime_seconds: meta.playtime_seconds,
        checksum_status: meta.checksum_status,
        sha256: meta.sha256,
        file_count: meta.file_count,
    })
}

pub fn cleanup_unpinned_versions(
    versions_root: &Path,
    active_source: &str,
    active_server_root: Option<&Path>,
) -> Result<CleanupSummary, AppError> {
    let installed = list_installed_versions(versions_root)?;
    let mut deleted_count = 0usize;
    let mut freed_bytes = 0u64;

    for ver in installed {
        if ver.pinned {
            continue;
        }
        if active_source == format!("version:{}", ver.id) {
            continue;
        }
        if delete_installed_version(versions_root, &ver.id, active_server_root).is_ok() {
            deleted_count += 1;
            freed_bytes = freed_bytes.saturating_add(ver.size_bytes);
        }
    }

    Ok(CleanupSummary {
        deleted_count,
        freed_bytes,
    })
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DetailedStorageSizes {
    pub versions_bytes: u64,
    pub git_cache_bytes: u64,
    pub git_cache_repo_bytes: u64,
    pub git_cache_worktree_bytes: u64,
    pub git_cache_node_modules_bytes: u64,
    pub save_backups_bytes: u64,
    pub browser_profiles_bytes: u64,
    pub free_disk_bytes: Option<u64>,
    pub total_disk_bytes: Option<u64>,
}

pub fn compute_detailed_storage_sizes(app_data_dir: &Path) -> DetailedStorageSizes {
    let versions_root = app_data_dir.join("versions");
    let git_cache_dir = app_data_dir.join("git-cache");
    let repo_dir = git_cache_dir.join("repo");
    let worktree_dir = git_cache_dir.join("build-worktree");
    let node_modules_dir = worktree_dir.join("node_modules");
    let backups_dir = app_data_dir.join("save-backups");
    let profiles_dir = app_data_dir.join("browser-profiles");

    let dir_size = |p: &Path| -> u64 {
        if p.is_dir() {
            compute_dir_size(p).unwrap_or(0)
        } else {
            0
        }
    };

    let versions_bytes = dir_size(&versions_root);
    let git_cache_repo_bytes = dir_size(&repo_dir);
    let git_cache_worktree_bytes = dir_size(&worktree_dir);
    let git_cache_node_modules_bytes = dir_size(&node_modules_dir);
    let git_cache_bytes = git_cache_repo_bytes.saturating_add(git_cache_worktree_bytes);
    let save_backups_bytes = dir_size(&backups_dir);
    let browser_profiles_bytes = dir_size(&profiles_dir);
    let (free_disk_bytes, total_disk_bytes) = crate::platform::disk_space_info(app_data_dir);

    DetailedStorageSizes {
        versions_bytes,
        git_cache_bytes,
        git_cache_repo_bytes,
        git_cache_worktree_bytes,
        git_cache_node_modules_bytes,
        save_backups_bytes,
        browser_profiles_bytes,
        free_disk_bytes,
        total_disk_bytes,
    }
}

pub fn build_storage_usage_stats(
    installed: &[InstalledVersion],
    active_source: &str,
    sizes: DetailedStorageSizes,
) -> StorageUsageStats {
    let version_count = installed.len();
    let unpinned_deletable_count = installed
        .iter()
        .filter(|v| !v.pinned && active_source != format!("version:{}", v.id))
        .count();

    let total_app_bytes = sizes
        .versions_bytes
        .saturating_add(sizes.git_cache_bytes)
        .saturating_add(sizes.save_backups_bytes)
        .saturating_add(sizes.browser_profiles_bytes);

    StorageUsageStats {
        versions_bytes: sizes.versions_bytes,
        git_cache_bytes: sizes.git_cache_bytes,
        git_cache_repo_bytes: sizes.git_cache_repo_bytes,
        git_cache_worktree_bytes: sizes.git_cache_worktree_bytes,
        git_cache_node_modules_bytes: sizes.git_cache_node_modules_bytes,
        save_backups_bytes: sizes.save_backups_bytes,
        browser_profiles_bytes: sizes.browser_profiles_bytes,
        total_app_bytes,
        free_disk_bytes: sizes.free_disk_bytes,
        total_disk_bytes: sizes.total_disk_bytes,
        version_count,
        unpinned_deletable_count,
    }
}

#[cfg(test)]
pub fn storage_usage_stats(
    versions_root: &Path,
    _git_cache_dir: &Path,
    active_source: &str,
) -> StorageUsageStats {
    let installed = list_installed_versions(versions_root).unwrap_or_default();
    let parent = versions_root.parent().unwrap_or(versions_root);
    let sizes = compute_detailed_storage_sizes(parent);
    build_storage_usage_stats(&installed, active_source, sizes)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), AppError> {
    fs::create_dir_all(dst)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit cílovou složku kopie.", err))?;
    let entries = fs::read_dir(src)
        .map_err(|err| AppError::io("Nepodařilo se přečíst zdrojovou složku buildu.", err))?;
    for entry_res in entries {
        let entry = entry_res
            .map_err(|err| AppError::io("Chyba při čtení položky buildu.", err))?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|err| AppError::io("Chyba při zjištění typu položky.", err))?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else if file_type.is_file() {
            fs::copy(&src_path, &dst_path)
                .map_err(|err| AppError::io("Nepodařilo se zkopírovat soubor buildu.", err))?;
        }
    }
    Ok(())
}

pub fn extract_zip_reader_safely<R: Read + Seek>(
    reader: R,
    dest_dir: &Path,
) -> Result<(), AppError> {
    let mut archive = ZipArchive::new(reader).map_err(|err| {
        AppError::invalid_input(
            "Soubor není platný .zip archiv nebo je poškozený.",
            err.to_string(),
        )
    })?;

    if archive.len() > MAX_ZIP_FILE_COUNT {
        return Err(AppError::invalid_input(
            format!("Archiv obsahuje příliš mnoho položek (limit je {MAX_ZIP_FILE_COUNT})."),
            format!("entries={}", archive.len()),
        ));
    }

    let canonical_dest = fs::canonicalize(dest_dir)
        .map_err(|err| AppError::io("Nepodařilo se zkanonikalizovat dočasnou složku.", err))?;

    let mut total_unpacked: u64 = 0;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx).map_err(|err| {
            AppError::invalid_input("Nepodařilo se přečíst položku v .zip archivu.", err.to_string())
        })?;

        let raw_name = entry.name().to_string();
        if raw_name.starts_with('/')
            || raw_name.contains('\\')
            || raw_name.contains("..")
            || raw_name.contains(':')
            || raw_name.contains('\0')
        {
            return Err(AppError::zip_slip(format!("Rejected raw entry name: {raw_name}")));
        }

        if let Some(mode) = entry.unix_mode() {
            // Reject symbolic links (S_IFLNK = 0o120000)
            if (mode & 0o170000) == 0o120000 {
                return Err(AppError::zip_slip(format!(
                    "Symlink entries are forbidden in zip builds: {raw_name}"
                )));
            }
        }

        let Some(rel_path) = entry.enclosed_name() else {
            return Err(AppError::zip_slip(format!(
                "enclosed_name() rejected entry: {raw_name}"
            )));
        };

        for comp in rel_path.components() {
            match comp {
                Component::Normal(_) => {}
                _ => {
                    return Err(AppError::zip_slip(format!(
                        "Unsafe path component in entry: {raw_name}"
                    )));
                }
            }
        }

        let target_path = canonical_dest.join(rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&target_path)
                .map_err(|err| AppError::io("Nepodařilo se vytvořit podsložku při rozbalování.", err))?;
            continue;
        }

        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).map_err(|err| {
                AppError::io("Nepodařilo se vytvořit nadřazenou složku při rozbalování.", err)
            })?;
            let canon_parent = fs::canonicalize(parent).map_err(|err| {
                AppError::io("Nepodařilo se ověřit cílovou podsložku rozbalení.", err)
            })?;
            if !canon_parent.starts_with(&canonical_dest) {
                return Err(AppError::zip_slip(format!(
                    "Parent escaped destination root: {raw_name}"
                )));
            }
        }

        let remaining_budget = MAX_ZIP_TOTAL_BYTES.saturating_sub(total_unpacked);
        let entry_cap = MAX_ZIP_SINGLE_FILE_BYTES.min(remaining_budget);

        let mut out_file = fs::File::create(&target_path)
            .map_err(|err| AppError::io("Nepodařilo se zapsat rozbalený soubor.", err))?;

        let copied = copy_bounded(&mut entry, &mut out_file, entry_cap)?;
        total_unpacked = total_unpacked.saturating_add(copied);
    }

    Ok(())
}

fn copy_bounded<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    max_bytes: u64,
) -> Result<u64, AppError> {
    let mut buf = [0u8; 32 * 1024];
    let mut written: u64 = 0;

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|err| AppError::io("Chyba při dekompresi dat z .zip archivu.", err))?;
        if n == 0 {
            break;
        }
        written = written.saturating_add(n as u64);
        if written > max_bytes {
            return Err(AppError::invalid_input(
                "Rozbalený obsah archivu překročil povolený bezpečnostní limit velikosti.",
                format!("written={written}, max_bytes={max_bytes}"),
            ));
        }
        writer
            .write_all(&buf[..n])
            .map_err(|err| AppError::io("Chyba při zápisu rozbaleného souboru.", err))?;
    }

    Ok(written)
}

fn detect_extracted_dist_root(staging_dir: &Path) -> Result<PathBuf, AppError> {
    if staging_dir.join("index.html").is_file() {
        return Ok(staging_dir.to_path_buf());
    }
    let nested_dist = staging_dir.join("dist");
    if nested_dist.join("index.html").is_file() {
        return Ok(nested_dist);
    }

    // Also allow a single wrapper directory (e.g. `Tideland-v0.20/dist/index.html` or `Tideland-v0.20/index.html`).
    if let Ok(entries) = fs::read_dir(staging_dir) {
        let mut dirs: Vec<PathBuf> = Vec::new();
        let mut has_other_files = false;
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str == "__MACOSX" || name_str == ".DS_Store" {
                continue;
            }
            if path.is_dir() {
                dirs.push(path);
            } else if path.is_file() {
                has_other_files = true;
            }
        }
        if !has_other_files && dirs.len() == 1 {
            if let Some(wrapper) = dirs.into_iter().next() {
                let wrapper_dist = wrapper.join("dist");
                if wrapper_dist.join("index.html").is_file() {
                    return Ok(wrapper_dist);
                }
                if wrapper.join("index.html").is_file() {
                    return Ok(wrapper);
                }
            }
        }
    }

    Err(AppError::invalid_input(
        "Archiv neobsahuje soubor index.html ani v kořeni, v podsložce dist/, ani v jedné obalové složce.",
        format!("Checked {}", staging_dir.display()),
    ))
}

pub fn delete_installed_version(
    versions_root: &Path,
    id: &str,
    active_server_root: Option<&Path>,
) -> Result<(), AppError> {
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze ke smazání.",
            id.to_string(),
        ));
    }

    let version_dir = versions_root.join(id);
    if !version_dir.is_dir() {
        return Err(AppError::not_found(
            "Vybraná verze v knihovně neexistuje.",
            version_dir.display().to_string(),
        ));
    }

    if let Some(active_root) = active_server_root {
        let canon_version = fs::canonicalize(&version_dir)
            .map_err(|err| AppError::io("Nepodařilo se ověřit cestu mazané verze.", err))?;
        let canon_server = fs::canonicalize(active_root).unwrap_or_else(|_| active_root.to_path_buf());
        if canon_server.starts_with(&canon_version) {
            return Err(AppError::conflict(
                "Tuto verzi nelze smazat, protože ji právě používá běžící server. Nejprve server zastavte.",
                format!("server_root={}", canon_server.display()),
            ));
        }
    }

    fs::remove_dir_all(&version_dir)
        .map_err(|err| AppError::io("Nepodařilo se smazat složku verze.", err))
}

pub fn validate_github_download_url(raw_url: &str) -> Result<Url, AppError> {
    let parsed = Url::parse(raw_url).map_err(|err| {
        AppError::invalid_input("Neplatná URL adresa pro stažení buildu.", err.to_string())
    })?;

    if parsed.scheme() != "https" {
        return Err(AppError::invalid_input(
            "Stahování je povoleno výhradně přes zabezpečené HTTPS spojení.",
            raw_url.to_string(),
        ));
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::invalid_input(
            "URL adresa pro stažení nesmí obsahovat přihlašovací údaje.",
            "URL contains credentials",
        ));
    }

    let path = parsed.path();
    let allowed_path = match parsed.host_str().unwrap_or("") {
        "github.com" => path.starts_with("/rsvora-bit/Tideland/"),
        "api.github.com" => path.starts_with("/repos/rsvora-bit/Tideland/"),
        other => {
            return Err(AppError::invalid_input(
                "Stahování buildu je povoleno pouze z domény github.com nebo api.github.com.",
                format!("Rejected host: {other}"),
            ));
        }
    };

    if !allowed_path {
        return Err(AppError::invalid_input(
            "Stahování buildu je povoleno výhradně z repozitáře rsvora-bit/Tideland.",
            format!("Rejected path: {path}"),
        ));
    }

    Ok(parsed)
}

fn is_allowed_github_redirect_host(host: &str) -> bool {
    host == "github.com"
        || host == "api.github.com"
        || host == "objects.githubusercontent.com"
        || host == "release-assets.githubusercontent.com"
        || host.ends_with(".githubusercontent.com")
}

pub async fn fetch_github_releases(
    installed: &[InstalledVersion],
) -> Result<Vec<GithubReleaseInfo>, AppError> {
    let client = crate::branches::shared_http_client()?;

    let resp = client
        .get(GITHUB_RELEASES_URL)
        .timeout(Duration::from_secs(10))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|err| {
            AppError::network(
                "Nepodařilo se připojit k GitHub Releases (zkontrolujte internetové připojení).",
                err.to_string(),
            )
        })?;

    if !resp.status().is_success() {
        let status = resp.status();
        let detail = resp.text().await.unwrap_or_default();
        return Err(AppError::network(
            format!("GitHub API vrátilo chybu HTTP {}.", status.as_u16()),
            detail.chars().take(300).collect::<String>(),
        ));
    }

    let releases: Vec<ApiGithubRelease> = resp.json().await.map_err(|err| {
        AppError::network(
            "Odpověď z GitHub API má nečekaný formát.",
            err.to_string(),
        )
    })?;

    let result = releases
        .into_iter()
        .filter(|r| !r.draft)
        .map(|r| {
            let preferred_zip = r
                .assets
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case("dist.zip"))
                .map(|a| GithubReleaseAssetInfo {
                    name: a.name.clone(),
                    download_url: a.browser_download_url.clone(),
                    size_bytes: a.size,
                    sha256: parse_sha256_digest(a.digest.as_deref()),
                });

            let status_note = if let Some(asset) = &preferred_zip {
                format!("Připraveno ke stažení ({})", asset.name)
            } else {
                "Zatím bez připraveného dist.zip balíku".to_string()
            };

            let installed_version_id = installed
                .iter()
                .find(|v| v.release_tag.as_deref() == Some(r.tag_name.as_str()))
                .map(|v| v.id.clone());

            GithubReleaseInfo {
                tag_name: r.tag_name.clone(),
                name: r.name.unwrap_or_else(|| r.tag_name.clone()),
                published_at: r.published_at,
                html_url: r.html_url,
                body: r.body.unwrap_or_default(),
                prerelease: r.prerelease,
                zip_asset: preferred_zip,
                status_note,
                installed_version_id,
            }
        })
        .collect();

    Ok(result)
}

/// Follows redirects only inside GitHub.
pub fn github_download_client() -> Result<reqwest::Client, AppError> {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() > 5 {
            return attempt.error("Příliš mnoho přesměrování při stahování z GitHubu.");
        }
        let url = attempt.url();
        let host = url.host_str().unwrap_or("");
        if url.scheme() == "https" && is_allowed_github_redirect_host(host) {
            attempt.follow()
        } else {
            attempt.error("Přesměrování směřuje mimo povolené domény GitHubu.")
        }
    });

    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .redirect(policy)
        .user_agent(LAUNCHER_USER_AGENT)
        .build()
        .map_err(|err| AppError::network("Nepodařilo se vytvořit HTTP klienta pro stahování.", err.to_string()))
}

/// What an interrupted download left behind, with its checksum so far.
fn hash_partial(path: &Path) -> (Sha256, u64) {
    let mut hasher = Sha256::new();
    let mut have = 0;
    let mut buf = vec![0u8; 1024 * 1024];
    let Ok(mut file) = fs::File::open(path) else { return (hasher, 0) };
    loop {
        match file.read(&mut buf) {
            Ok(0) => return (hasher, have),
            Ok(n) => {
                hasher.update(&buf[..n]);
                have += n as u64;
            }
            Err(_) => return (Sha256::new(), 0),
        }
    }
}

/// At most one unfinished download stays on the disk; it can have hundreds of megabytes.
fn remove_other_partials(versions_root: &Path, keep: Option<&Path>) {
    let Ok(entries) = fs::read_dir(versions_root) else { return };
    for path in entries.flatten().map(|e| e.path()) {
        let is_partial = path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(".partial-") && n.ends_with(".zip"));
        if is_partial && keep != Some(path.as_path()) {
            let _ = fs::remove_file(path);
        }
    }
}

pub async fn download_github_release_asset(
    app: &AppHandle,
    versions_root: &Path,
    tag_name: &str,
    release_name: &str,
    asset_name: &str,
    download_url: &str,
    release_notes: Option<String>,
    expected_sha256: Option<&str>,
    expected_size_bytes: Option<u64>,
) -> Result<InstalledVersion, AppError> {
    let validated_url = validate_github_download_url(download_url)?;
    check_free_disk_space_for_download(versions_root, expected_size_bytes.unwrap_or(0))?;

    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("Nepodařilo se připravit složku pro stažení buildu.", err))?;

    let client = github_download_client()?;

    // Only a file with a known checksum may be continued; the checksum proves the parts fit together.
    let digest = expected_sha256.and_then(|s| parse_sha256_digest(Some(s)));
    let partial = digest.as_ref().map(|d| versions_root.join(format!(".partial-{d}.zip")));
    remove_other_partials(versions_root, partial.as_deref());
    let (mut hasher, mut have) = match partial.clone() {
        Some(path) => tokio::task::spawn_blocking(move || hash_partial(&path))
            .await
            .unwrap_or_else(|_| (Sha256::new(), 0)),
        None => (Sha256::new(), 0),
    };
    if expected_size_bytes.is_some_and(|size| have >= size) {
        (hasher, have) = (Sha256::new(), 0);
    }
    let mut request = client.get(validated_url);
    if have > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={have}-"));
    }
    let resp = request.send().await.map_err(|err| {
        AppError::network(
            "Nepodařilo se stáhnout build z GitHub Releases.",
            err.to_string(),
        )
    })?;
    let continues = have > 0
        && resp.status() == reqwest::StatusCode::PARTIAL_CONTENT
        && resp
            .headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|range| range.starts_with(&format!("bytes {have}-")));
    if !continues {
        (hasher, have) = (Sha256::new(), 0);
    }

    if !resp.status().is_success() {
        return Err(AppError::network(
            format!("Stahování z GitHubu selhalo (HTTP {}).", resp.status().as_u16()),
            asset_name.to_string(),
        ));
    }

    let total_bytes = resp.content_length().map(|rest| rest + have);
    if let Some(raw_expected) = expected_sha256 {
        if parse_sha256_digest(Some(raw_expected)).is_none() {
            return Err(AppError::invalid_input(
                "Neplatný formát SHA-256 kontrolního součtu.",
                raw_expected.to_string(),
            ));
        }
    }

    let tmp_zip = partial
        .clone()
        .unwrap_or_else(|| versions_root.join(format!(".tmp-dl-{}.zip", next_unique_tag())));
    if !continues {
        let _ = tokio::fs::remove_file(&tmp_zip).await;
    }

    let download_res: Result<(u64, String), AppError> = async {
        let mut out = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&tmp_zip)
            .await
            .map_err(|err| AppError::io("Nepodařilo se vytvořit dočasný soubor pro stažení.", err))?;
        let mut downloaded: u64 = have;
        let mut stream = resp.bytes_stream();
        let mut last_emit = Instant::now() - Duration::from_millis(200);
        let mut last_downloaded: u64 = have;
        let mut ema_speed: Option<f64> = None;
        let mut last_percent: Option<u8> = None;

        loop {
            let next_chunk = next_chunk_with_idle_timeout(&mut stream, Duration::from_secs(90)).await?;
            let Some(chunk_res) = next_chunk else { break; };
            let chunk = chunk_res.map_err(|err| {
                AppError::network("Stahování z GitHubu se přerušilo.", err.to_string())
            })?;
            downloaded = downloaded.saturating_add(chunk.len() as u64);
            if downloaded > MAX_ZIP_TOTAL_BYTES {
                return Err(AppError::invalid_input(
                    "Stahovaný archiv překračuje povolený limit 1 GB.",
                    format!("downloaded={downloaded}"),
                ));
            }
            hasher.update(&chunk);
            out.write_all(&chunk)
                .await
                .map_err(|err| AppError::io("Nepodařilo se zapsat stažená data na disk.", err))?;

            let percent = total_bytes
                .filter(|&t| t > 0)
                .map(|t| ((downloaded.saturating_mul(100)) / t).min(100) as u8);

            if percent != last_percent || last_emit.elapsed() >= Duration::from_millis(100) {
                let elapsed_ms = last_emit.elapsed().as_millis() as u64;
                let delta_bytes = downloaded.saturating_sub(last_downloaded);
                let speed = if elapsed_ms >= 50 {
                    let inst = (delta_bytes as f64 * 1000.0) / (elapsed_ms as f64);
                    let smoothed = match ema_speed {
                        Some(prev) => prev * 0.7 + inst * 0.3,
                        None => inst,
                    };
                    ema_speed = Some(smoothed);
                    last_downloaded = downloaded;
                    last_emit = Instant::now();
                    Some(smoothed.round() as u64)
                } else {
                    ema_speed.map(|s| s.round() as u64)
                };
                last_percent = percent;
                let eta_seconds = match (total_bytes, speed) {
                    (Some(tot), Some(spd)) if spd > 0 && tot > downloaded => {
                        Some((tot - downloaded) / spd)
                    }
                    _ => None,
                };
                let _ = app.emit(
                    "download-progress",
                    DownloadProgressEvent {
                        tag_name: tag_name.to_string(),
                        asset_name: asset_name.to_string(),
                        downloaded_bytes: downloaded,
                        total_bytes,
                        percent,
                        speed_bytes_per_sec: speed,
                        eta_seconds,
                        phase: "downloading".to_string(),
                    },
                );
            }
        }

        out.flush()
            .await
            .map_err(|err| AppError::io("Nepodařilo se zapsat dočasný .zip soubor.", err))?;
        out.sync_all()
            .await
            .map_err(|err| AppError::io("Nepodařilo se uložit stažený .zip soubor.", err))?;
        let digest = hasher.finalize();
        let mut hex = String::with_capacity(64);
        for b in digest {
            use std::fmt::Write;
            let _ = write!(hex, "{b:02x}");
        }
        Ok((downloaded, hex))
    }
    .await;

    let (downloaded_bytes, actual_sha256) = match download_res {
        Ok(pair) => pair,
        Err(err) => {
            // A lost connection keeps what has arrived; the next attempt continues from there.
            if partial.is_none() || err.code != "NETWORK_ERROR" {
                let _ = tokio::fs::remove_file(&tmp_zip).await;
            }
            return Err(err);
        }
    };

    if let Some(expected) = expected_sha256.and_then(|s| parse_sha256_digest(Some(s))) {
        if actual_sha256 != expected {
            let _ = tokio::fs::remove_file(&tmp_zip).await;
            return Err(AppError::new(
                "CHECKSUM_MISMATCH",
                "Stažený archiv neprošel kontrolou SHA-256 (soubor je poškozený nebo změněný).",
                format!("expected={expected}, actual={actual_sha256}"),
            ));
        }
    }

    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            tag_name: tag_name.to_string(),
            asset_name: asset_name.to_string(),
            downloaded_bytes,
            total_bytes,
            percent: Some(100),
            speed_bytes_per_sec: None,
            eta_seconds: None,
            phase: "extracting".to_string(),
        },
    );

    let tmp_zip_for_import = tmp_zip.clone();
    let versions_root_owned = versions_root.to_path_buf();
    let release_name_owned = release_name.to_string();
    let tag_name_owned = tag_name.to_string();
    let asset_name_owned = asset_name.to_string();
    let actual_sha256_owned = actual_sha256.clone();
    let checksum_status_owned = if expected_sha256.is_some() {
        "verified".to_string()
    } else {
        "unverified".to_string()
    };

    let import_res = tokio::task::spawn_blocking(move || {
        let mut temp_ver = import_zip_build(
            &tmp_zip_for_import,
            &versions_root_owned,
            Some(release_name_owned),
            Some(tag_name_owned.clone()),
            VersionSource::Github,
            Some(tag_name_owned),
            Some(asset_name_owned),
            release_notes,
        )?;
        let ver_dir = versions_root_owned.join(&temp_ver.id);
        let meta_path = ver_dir.join("meta.json");
        if let Ok(raw) = fs::read_to_string(&meta_path) {
            if let Ok(mut meta) =
                serde_json::from_str::<VersionMetadataFile>(raw.trim_start_matches('\u{FEFF}'))
            {
                meta.sha256 = Some(actual_sha256_owned.clone());
                meta.checksum_status = Some(checksum_status_owned.clone());
                let _ = write_version_meta_atomic(&ver_dir, &meta);
            }
        }
        temp_ver.sha256 = Some(actual_sha256_owned);
        temp_ver.checksum_status = Some(checksum_status_owned);
        Ok(temp_ver)
    })
    .await
    .map_err(|err| AppError::io("Selhalo rozbalení staženého buildu na vlákně.", err))?;

    let _ = fs::remove_file(&tmp_zip);

    if import_res.is_ok() {
        let _ = app.emit(
            "download-progress",
            DownloadProgressEvent {
                tag_name: tag_name.to_string(),
                asset_name: asset_name.to_string(),
                downloaded_bytes,
                total_bytes,
                percent: Some(100),
                speed_bytes_per_sec: None,
                eta_seconds: None,
                phase: "done".to_string(),
            },
        );
    }

    import_res
}

async fn next_chunk_with_idle_timeout<S>(
    stream: &mut S,
    idle_timeout: Duration,
) -> Result<Option<S::Item>, AppError>
where
    S: futures_util::Stream + Unpin,
{
    tokio::time::timeout(idle_timeout, stream.next())
        .await
        .map_err(|_| AppError::network(
            "Stahování bylo příliš dlouho neaktivní. Zkontrolujte připojení a zkuste to znovu.",
            "download idle timeout",
        ))
}

fn allocate_unique_version_id(versions_root: &Path, label: &str) -> String {
    let mut base: String = label
        .to_ascii_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    while base.contains("--") {
        base = base.replace("--", "-");
    }
    let trimmed = base.trim_matches('-').chars().take(48).collect::<String>();
    let slug = if trimmed.is_empty() {
        "build".to_string()
    } else {
        trimmed
    };

    if !versions_root.join(&slug).exists() {
        return slug;
    }

    let mut suffix = 2u32;
    loop {
        let candidate = format!("{slug}-{suffix}");
        if !versions_root.join(&candidate).exists() {
            return candidate;
        }
        suffix += 1;
    }
}

fn compute_dir_size(dir: &Path) -> Result<u64, AppError> {
    let mut total: u64 = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let entries = fs::read_dir(&current)
            .map_err(|err| AppError::io("Nepodařilo se spočítat velikost buildu.", err))?;
        for entry_res in entries {
            let entry = entry_res
                .map_err(|err| AppError::io("Chyba při čtení složky buildu.", err))?;
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                stack.push(entry.path());
            } else if ft.is_file() {
                if let Ok(meta) = entry.metadata() {
                    total = total.saturating_add(meta.len());
                }
            }
        }
    }
    Ok(total)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleExportResult {
    pub path: String,
    pub size_bytes: u64,
    pub sha256: String,
}

fn add_dir_to_zip<W: std::io::Write + std::io::Seek>(
    zip: &mut zip::ZipWriter<W>,
    base_dir: &Path,
    current_dir: &Path,
    prefix: &str,
) -> Result<(), AppError> {
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let entries = fs::read_dir(current_dir)
        .map_err(|err| AppError::io("Nepodařilo se přečíst složku pro export balíčku.", err))?;
    for entry in entries {
        let entry = entry.map_err(|err| AppError::io("Chyba při čtení položky balíčku.", err))?;
        let path = entry.path();
        let ft = entry
            .file_type()
            .map_err(|err| AppError::io("Chyba při čtení typu položky.", err))?;
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            add_dir_to_zip(zip, base_dir, &path, prefix)?;
        } else if ft.is_file() {
            let rel = path
                .strip_prefix(base_dir)
                .map_err(|err| AppError::io("Chyba relativní cesty v balíčku.", err.to_string()))?;
            let zip_name = format!("{}/{}", prefix, rel.to_string_lossy().replace('\\', "/"));
            zip.start_file(zip_name, options)
                .map_err(|err| AppError::io("Nepodařilo se přidat soubor do .zip balíčku.", err))?;
            let mut f = fs::File::open(&path)
                .map_err(|err| AppError::io("Nepodařilo se otevřít soubor pro export.", err))?;
            std::io::copy(&mut f, zip)
                .map_err(|err| AppError::io("Nepodařilo se zapsat soubor do .zip balíčku.", err))?;
        }
    }
    Ok(())
}

pub fn export_version_bundle(
    versions_root: &Path,
    version_id: &str,
    dest_zip_path: &Path,
) -> Result<BundleExportResult, AppError> {
    if !is_safe_identifier(version_id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze pro export.",
            version_id.to_string(),
        ));
    }
    let version_dir = versions_root.join(version_id);
    let dist_dir = version_dir.join("dist");
    if !dist_dir.join("index.html").is_file() {
        return Err(AppError::not_found(
            "Vybraná verze neobsahuje platný build (dist/index.html).",
            dist_dir.display().to_string(),
        ));
    }

    let parent = dest_zip_path.parent().ok_or_else(|| {
        AppError::invalid_input("Neplatná cílová cesta pro export balíčku.", dest_zip_path.display().to_string())
    })?;
    fs::create_dir_all(parent)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit cílovou složku pro export.", err))?;

    let tmp_zip = parent.join(format!(".bundle-{}.zip.tmp", next_unique_tag()));
    let write_res = (|| -> Result<(), AppError> {
        let file = fs::File::create(&tmp_zip)
            .map_err(|err| AppError::io("Nepodařilo se vytvořit dočasný .zip balíček.", err))?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        for sidecar in ["meta.json", "manifest.json"] {
            let p = version_dir.join(sidecar);
            if p.is_file() {
                zip.start_file(sidecar, options)
                    .map_err(|err| AppError::io("Nepodařilo se přidat metadata do balíčku.", err))?;
                let mut f = fs::File::open(&p)
                    .map_err(|err| AppError::io("Nepodařilo se otevřít metadata pro export.", err))?;
                std::io::copy(&mut f, &mut zip)
                    .map_err(|err| AppError::io("Nepodařilo se zapsat metadata do balíčku.", err))?;
            }
        }

        add_dir_to_zip(&mut zip, &dist_dir, &dist_dir, "dist")?;
        zip.finish()
            .map_err(|err| AppError::io("Nepodařilo se dokončit .zip balíček.", err))?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_zip);
        return Err(err);
    }

    fs::rename(&tmp_zip, dest_zip_path).map_err(|err| {
        let _ = fs::remove_file(&tmp_zip);
        AppError::io("Nepodařilo se uložit exportovaný .zip balíček.", err)
    })?;

    let size_bytes = fs::metadata(dest_zip_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst velikost balíčku.", err))?
        .len();
    let sha256 = sha256_file_hex(dest_zip_path)?;

    Ok(BundleExportResult {
        path: dest_zip_path.display().to_string(),
        size_bytes,
        sha256,
    })
}

pub fn import_version_bundle(
    bundle_zip_path: &Path,
    versions_root: &Path,
) -> Result<InstalledVersion, AppError> {
    let (staging_dir, source_dist) = extract_zip_to_staging_dir(bundle_zip_path, versions_root)?;
    let meta_path = staging_dir.join("meta.json");
    if !meta_path.is_file() {
        let _ = fs::remove_dir_all(&staging_dir);
        return import_zip_build(
            bundle_zip_path,
            versions_root,
            None,
            None,
            VersionSource::Zip,
            None,
            None,
            None,
        );
    }

    let res = (|| -> Result<InstalledVersion, AppError> {
        let raw = fs::read_to_string(&meta_path)
            .map_err(|err| AppError::io("Nepodařilo se přečíst meta.json z balíčku.", err))?;
        let meta: VersionMetadataFile =
            serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
                AppError::invalid_input("Poškozený meta.json v balíčku.", err.to_string())
            })?;
        let safe_id = allocate_unique_version_id(versions_root, &meta.name);
        finalize_version_from_dir(
            &source_dist,
            versions_root,
            &safe_id,
            VersionInstallOptions {
                display_name: Some(meta.name),
                version_label: Some(meta.version),
                source: meta.source,
                release_tag: meta.release_tag,
                asset_name: meta.asset_name,
                branch: meta.branch,
                commit_sha: meta.commit_sha,
                commit_message: meta.commit_message,
                commit_date: meta.commit_date,
                pinned: false,
                release_notes: meta.release_notes,
                changelog_snapshot: meta.changelog_snapshot,
                sha256: meta.sha256,
                checksum_status: meta.checksum_status,
            },
            true,
        )
    })();

    let _ = fs::remove_dir_all(&staging_dir);
    res
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionDiffReport {
    pub id_a: String,
    pub id_b: String,
    pub added_files: Vec<String>,
    pub removed_files: Vec<String>,
    pub changed_files: Vec<String>,
    pub size_bytes_a: u64,
    pub size_bytes_b: u64,
    pub size_delta_bytes: i64,
    pub file_count_a: usize,
    pub file_count_b: usize,
    pub installed_at_a: String,
    pub installed_at_b: String,
    pub commit_sha_a: Option<String>,
    pub commit_sha_b: Option<String>,
}

fn load_manifest_for_diff(version_dir: &Path) -> Result<VersionManifest, AppError> {
    let manifest_path = version_dir.join("manifest.json");
    if manifest_path.is_file() {
        let raw = fs::read_to_string(&manifest_path)
            .map_err(|err| AppError::io("Nepodařilo se přečíst manifest.json.", err))?;
        return serde_json::from_str::<VersionManifest>(raw.trim_start_matches('\u{FEFF}'))
            .map_err(|err| AppError::invalid_input("Poškozený manifest.json.", err.to_string()));
    }
    Err(AppError::not_found(
        "Pro porovnání musí mít oba buildy vytvořený manifest.json (spusťte Ověřit soubory).",
        manifest_path.display().to_string(),
    ))
}

pub fn compare_versions(
    versions_root: &Path,
    id_a: &str,
    id_b: &str,
) -> Result<VersionDiffReport, AppError> {
    if !is_safe_identifier(id_a) || !is_safe_identifier(id_b) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze pro porovnání.",
            format!("{id_a} vs {id_b}"),
        ));
    }
    let dir_a = versions_root.join(id_a);
    let dir_b = versions_root.join(id_b);

    let read_meta = |d: &Path| -> Result<VersionMetadataFile, AppError> {
        let raw = fs::read_to_string(d.join("meta.json"))
            .map_err(|err| AppError::io("Nepodařilo se přečíst meta.json verze.", err))?;
        serde_json::from_str::<VersionMetadataFile>(raw.trim_start_matches('\u{FEFF}'))
            .map_err(|err| AppError::invalid_input("Poškozený meta.json verze.", err.to_string()))
    };

    let meta_a = read_meta(&dir_a)?;
    let meta_b = read_meta(&dir_b)?;
    let man_a = load_manifest_for_diff(&dir_a)?;
    let man_b = load_manifest_for_diff(&dir_b)?;

    let map_a: std::collections::HashMap<String, &ManifestFileEntry> =
        man_a.files.iter().map(|f| (f.path.clone(), f)).collect();
    let map_b: std::collections::HashMap<String, &ManifestFileEntry> =
        man_b.files.iter().map(|f| (f.path.clone(), f)).collect();

    let mut added_files = Vec::new();
    let mut removed_files = Vec::new();
    let mut changed_files = Vec::new();

    for (path, entry_b) in &map_b {
        match map_a.get(path) {
            None => added_files.push(path.clone()),
            Some(entry_a) => {
                if entry_a.sha256 != entry_b.sha256 || entry_a.size_bytes != entry_b.size_bytes {
                    changed_files.push(path.clone());
                }
            }
        }
    }
    for path in map_a.keys() {
        if !map_b.contains_key(path) {
            removed_files.push(path.clone());
        }
    }

    added_files.sort();
    removed_files.sort();
    changed_files.sort();

    let size_delta_bytes = (man_b.total_bytes as i64).saturating_sub(man_a.total_bytes as i64);

    Ok(VersionDiffReport {
        id_a: id_a.to_string(),
        id_b: id_b.to_string(),
        added_files,
        removed_files,
        changed_files,
        size_bytes_a: man_a.total_bytes,
        size_bytes_b: man_b.total_bytes,
        size_delta_bytes,
        file_count_a: man_a.file_count,
        file_count_b: man_b.file_count,
        installed_at_a: meta_a.installed_at,
        installed_at_b: meta_b.installed_at,
        commit_sha_a: meta_a.commit_sha,
        commit_sha_b: meta_b.commit_sha,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use tokio::io::AsyncReadExt;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    #[test]
    fn diff_previews_are_limited_to_official_https_repository_paths() {
        assert!(is_trusted_diff_preview_url(
            &Url::parse("https://raw.githubusercontent.com/rsvora-bit/Tideland/main/docs/preview.webp").unwrap()
        ));
        assert!(is_trusted_diff_preview_url(
            &Url::parse("https://github.com/rsvora-bit/Tideland/releases/download/v1/preview.png").unwrap()
        ));
        assert!(!is_trusted_diff_preview_url(
            &Url::parse("https://raw.githubusercontent.com/attacker/Tideland/main/preview.png").unwrap()
        ));
        assert!(!is_trusted_diff_preview_url(
            &Url::parse("http://raw.githubusercontent.com/rsvora-bit/Tideland/main/preview.png").unwrap()
        ));
        assert!(!is_trusted_diff_preview_url(
            &Url::parse("https://github.com/rsvora-bit/Tideland.evil/releases/download/v1/preview.png").unwrap()
        ));
    }

    #[test]
    fn game_download_space_covers_archive_and_extracted_build_size() {
        let archive = 541 * 1024 * 1024;
        assert!(required_download_space(archive) >= archive + 626 * 1024 * 1024);
        assert_eq!(required_download_space(0), 1024 * 1024 * 1024);
    }

    #[tokio::test]
    async fn slow_local_http_download_survives_a_long_total_transfer() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind local server");
        let address = listener.local_addr().expect("local address");
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept client");
            let mut request = [0u8; 1024];
            let _ = socket.read(&mut request).await;
            socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\na").await.expect("send first byte");
            socket.flush().await.expect("flush first byte");
            tokio::time::sleep(Duration::from_millis(250)).await;
            socket.write_all(b"b").await.expect("send second byte");
        });
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(2))
            .build().expect("build test client");
        let response = client.get(format!("http://{address}/large.zip")).send().await.expect("request local server");
        let mut chunks = response.bytes_stream();
        let first = next_chunk_with_idle_timeout(&mut chunks, Duration::from_secs(2)).await.expect("first chunk timeout").expect("first chunk").expect("first response bytes");
        let second = next_chunk_with_idle_timeout(&mut chunks, Duration::from_secs(2)).await.expect("slow second chunk timeout").expect("second chunk").expect("second response bytes");
        assert_eq!([first.as_ref(), second.as_ref()].concat(), b"ab");
        server.await.expect("server finishes");
    }

    fn write_test_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let file = fs::File::create(path).expect("create zip");
        let mut writer = ZipWriter::new(file);
        for (name, data) in entries {
            writer
                .start_file(*name, SimpleFileOptions::default())
                .expect("start_file");
            writer.write_all(data).expect("write_all");
        }
        writer.finish().expect("finish");
    }

    #[test]
    fn rejects_zip_slip_traversal_entries() {
        let dir = tempdir().expect("tempdir");
        let zip_path = dir.path().join("evil.zip");
        let versions_root = dir.path().join("versions");

        write_test_zip(
            &zip_path,
            &[
                ("index.html", b"<html>ok</html>"),
                ("../evil.txt", b"pwned"),
            ],
        );

        let err = import_zip_build(
            &zip_path,
            &versions_root,
            None,
            None,
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect_err("zip-slip must fail");
        assert_eq!(err.code, "ZIP_SLIP");
        assert!(!dir.path().join("evil.txt").exists());
    }

    #[test]
    fn rejects_zip_missing_index_html() {
        let dir = tempdir().expect("tempdir");
        let zip_path = dir.path().join("noindex.zip");
        let versions_root = dir.path().join("versions");

        write_test_zip(&zip_path, &[("assets/tree.glb", b"glb")]);

        let err = import_zip_build(
            &zip_path,
            &versions_root,
            None,
            None,
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect_err("missing index.html must fail");
        assert_eq!(err.code, "INVALID_INPUT");
    }

    #[test]
    fn imports_valid_zip_with_root_or_dist_subfolder() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");

        let zip_root = dir.path().join("v1.zip");
        write_test_zip(
            &zip_root,
            &[
                ("index.html", b"<html>v1</html>"),
                ("assets/app.js", b"console.log(1)"),
            ],
        );
        let v1 = import_zip_build(
            &zip_root,
            &versions_root,
            Some("v0.19.0".to_string()),
            Some("0.19.0".to_string()),
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect("import v1");
        assert!(Path::new(&v1.dist_path).join("index.html").is_file());

        let zip_dist = dir.path().join("v2.zip");
        write_test_zip(
            &zip_dist,
            &[
                ("dist/index.html", b"<html>v2</html>"),
                ("dist/assets/rapier.wasm", b"wasm"),
            ],
        );
        let v2 = import_zip_build(
            &zip_dist,
            &versions_root,
            Some("v0.20.0".to_string()),
            Some("0.20.0".to_string()),
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect("import v2");
        assert!(Path::new(&v2.dist_path).join("index.html").is_file());
        assert!(Path::new(&v2.dist_path)
            .join("assets")
            .join("rapier.wasm")
            .is_file());
    }

    #[test]
    fn refuses_deleting_version_currently_served_by_server() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let zip_path = dir.path().join("build.zip");
        write_test_zip(&zip_path, &[("index.html", b"<html>run</html>")]);

        let installed = import_zip_build(
            &zip_path,
            &versions_root,
            Some("running-ver".to_string()),
            None,
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect("import");

        let err = delete_installed_version(
            &versions_root,
            &installed.id,
            Some(Path::new(&installed.dist_path)),
        )
        .expect_err("must block delete while active");
        assert_eq!(err.code, "CONFLICT");

        delete_installed_version(&versions_root, &installed.id, None).expect("delete once stopped");
    }

    #[test]
    fn validates_github_urls_strictly() {
        assert!(validate_github_download_url(
            "https://github.com/rsvora-bit/Tideland/releases/download/v0.20.0/dist.zip"
        )
        .is_ok());
        assert!(validate_github_download_url(
            "https://api.github.com/repos/rsvora-bit/Tideland/releases/assets/12345"
        )
        .is_ok());
        assert!(validate_github_download_url(
            "http://github.com/rsvora-bit/Tideland/releases/download/v0.20.0/dist.zip"
        )
        .is_err());
        assert!(validate_github_download_url("https://evil.example.com/dist.zip").is_err());
        assert!(validate_github_download_url(
            "https://github.com/other-user/OtherRepo/releases/download/v1.0/dist.zip"
        )
        .is_err());
        assert!(validate_github_download_url(
            "https://github.com/rsvora-bit/TidelandEvil/releases/download/v1.0/dist.zip"
        )
        .is_err());
        assert!(validate_github_download_url(
            "https://user:secret@github.com/rsvora-bit/Tideland/releases/download/v0.20.0/dist.zip"
        )
        .is_err());
    }

    #[test]
    fn skips_meta_json_whose_id_mismatches_directory_name_and_excludes_active_from_unpinned_count() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let bad_dir = versions_root.join("folder-a");
        fs::create_dir_all(bad_dir.join("dist")).expect("mkdir");
        fs::write(bad_dir.join("dist").join("index.html"), "<html>bad</html>").expect("html");
        fs::write(
            bad_dir.join("meta.json"),
            r#"{"id":"other-id","name":"Mismatch","version":"0.20.0","source":"zip","installedAt":"2026-12-28 12:00:00","sizeBytes":10}"#,
        )
        .expect("meta");

        let zip_ok = dir.path().join("ok.zip");
        write_test_zip(&zip_ok, &[("index.html", b"<html>ok</html>")]);
        let installed = import_zip_build(
            &zip_ok,
            &versions_root,
            Some("ok-ver".to_string()),
            Some("0.20.0".to_string()),
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect("import ok");

        let list = list_installed_versions(&versions_root).expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, installed.id);

        let stats_active =
            storage_usage_stats(&versions_root, dir.path(), &format!("version:{}", installed.id));
        assert_eq!(stats_active.unpinned_deletable_count, 0);

        let stats_other = storage_usage_stats(&versions_root, dir.path(), "dev");
        assert_eq!(stats_other.unpinned_deletable_count, 1);
    }

    #[test]
    fn rejects_backslash_inside_zip_entry_name() {
        let dir = tempdir().expect("tempdir");
        let zip_path = dir.path().join("backslash.zip");
        let versions_root = dir.path().join("versions");

        write_test_zip(
            &zip_path,
            &[
                ("index.html", b"<html>ok</html>"),
                ("assets\\evil.txt", b"bad"),
            ],
        );

        let err = import_zip_build(
            &zip_path,
            &versions_root,
            None,
            None,
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect_err("backslash in entry must fail");
        assert_eq!(err.code, "ZIP_SLIP");
    }

    #[test]
    fn imports_zip_wrapped_in_single_top_folder() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");

        let zip_wrapped = dir.path().join("wrapped-dist.zip");
        write_test_zip(
            &zip_wrapped,
            &[
                ("Tideland-v0.20/dist/index.html", b"<html>wrapped-dist</html>"),
                ("Tideland-v0.20/dist/assets/tree.glb", b"glb"),
            ],
        );

        let installed = import_zip_build(
            &zip_wrapped,
            &versions_root,
            Some("v0.20-wrapped".to_string()),
            Some("0.20.0".to_string()),
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect("import wrapped dist");
        assert!(Path::new(&installed.dist_path).join("index.html").is_file());
        assert!(Path::new(&installed.dist_path)
            .join("assets")
            .join("tree.glb")
            .is_file());

        let zip_wrapped_direct = dir.path().join("wrapped-direct.zip");
        write_test_zip(
            &zip_wrapped_direct,
            &[("Tideland-v0.21/index.html", b"<html>wrapped-direct</html>")],
        );
        let installed2 = import_zip_build(
            &zip_wrapped_direct,
            &versions_root,
            Some("v0.21-wrapped".to_string()),
            Some("0.21.0".to_string()),
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect("import wrapped direct");
        assert!(Path::new(&installed2.dist_path).join("index.html").is_file());
    }

    #[test]
    fn legacy_v010_meta_json_deserializes_cleanly() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let vdir = versions_root.join("legacy-v19");
        fs::create_dir_all(vdir.join("dist")).expect("mkdir");
        fs::write(vdir.join("dist").join("index.html"), "<html>ok</html>").expect("index");
        fs::write(
            vdir.join("meta.json"),
            r#"{"id":"legacy-v19","name":"Tideland v0.19","version":"0.19.0","source":"zip","installedAt":"2026-12-28 12:00:00","sizeBytes":15,"releaseTag":null,"assetName":"v19.zip"}"#,
        )
        .expect("meta");

        let list = list_installed_versions(&versions_root).expect("list");
        assert_eq!(list.len(), 1);
        assert!(!list[0].pinned);
        assert_eq!(list[0].branch, None);
        assert_eq!(list[0].commit_sha, None);
    }

    #[test]
    fn manifest_integrity_detects_ok_missing_and_corrupted_files() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let zip_path = dir.path().join("v.zip");
        write_test_zip(
            &zip_path,
            &[
                ("index.html", b"<html>ok</html>"),
                ("assets/app.js", b"console.log(1);"),
            ],
        );
        let installed = import_zip_build(
            &zip_path,
            &versions_root,
            Some("integrity-test".to_string()),
            Some("0.3.0".to_string()),
            VersionSource::Zip,
            None,
            None,
            None,
        )
        .expect("import");

        let ok_rep = verify_version_integrity(&versions_root, &installed.id).expect("verify ok");
        assert!(ok_rep.ok);
        assert!(ok_rep.has_manifest);
        assert_eq!(ok_rep.checked_count, 2);

        fs::write(Path::new(&installed.dist_path).join("assets").join("app.js"), b"tampered").expect("tamper");
        let bad_rep = verify_version_integrity(&versions_root, &installed.id).expect("verify bad");
        assert!(!bad_rep.ok);
        assert_eq!(bad_rep.corrupted_files, vec!["assets/app.js"]);

        fs::remove_file(Path::new(&installed.dist_path).join("assets").join("app.js")).expect("rm");
        let miss_rep = verify_version_integrity(&versions_root, &installed.id).expect("verify missing");
        assert!(!miss_rep.ok);
        assert_eq!(miss_rep.missing_files, vec!["assets/app.js"]);
    }

    #[test]
    fn smart_replace_preserves_meta_and_respects_pinned() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let src_dist = dir.path().join("src_dist");
        fs::create_dir_all(&src_dist).expect("mkdir");
        fs::write(src_dist.join("index.html"), "<html>v1</html>").expect("write");

        let installed = install_dist_dir_as_version(
            &src_dist,
            &versions_root,
            "main-abc1234",
            VersionInstallOptions {
                display_name: Some("Main".to_string()),
                version_label: Some("0.3.0".to_string()),
                source: VersionSource::Branch,
                release_tag: None,
                asset_name: None,
                branch: Some("main".to_string()),
                commit_sha: Some("abc1234567".to_string()),
                commit_message: None,
                commit_date: None,
                pinned: false,
                release_notes: None,
                changelog_snapshot: None,
                sha256: None,
                checksum_status: None,
            },
        )
        .expect("install");

        update_version_meta(
            &versions_root,
            &installed.id,
            Some("Moje poznamka".to_string()),
            Some("Test".to_string()),
        )
        .expect("update meta");
        record_version_play_start(&versions_root, &installed.id).expect("play");

        // A newer commit reuses the stable ID only when keep-latest is enabled.
        let same_commit = find_replaceable_branch_slot(
            &versions_root,
            "main",
            "abc1234567",
            false,
            None,
        );
        assert_eq!(same_commit.as_ref().map(|version| version.id.as_str()), Some(installed.id.as_str()));
        assert!(find_replaceable_branch_slot(
            &versions_root,
            "main",
            "def7654321",
            true,
            Some(Path::new(&installed.dist_path)),
        )
        .is_none());
        assert!(find_replaceable_branch_slot(&versions_root, "main", "def7654321", false, None).is_none());
        let found = find_replaceable_branch_slot(&versions_root, "main", "def7654321", true, None);
        assert_eq!(found.as_ref().map(|version| version.id.as_str()), Some(installed.id.as_str()));

        fs::write(src_dist.join("index.html"), "<html>v2</html>").expect("write v2");
        let replaced = replace_version_dist_preserving_meta(
            &versions_root,
            &installed.id,
            &src_dist,
            false,
            Some("0.20.0".to_string()),
            Some("def7654321".to_string()),
            None,
            Some("2026-12-29 12:34".to_string()),
            None,
            Some("manifest".to_string()),
        )
        .expect("replace");
        assert_eq!(replaced.id, installed.id);
        assert_eq!(replaced.custom_label.as_deref(), Some("Moje poznamka"));
        assert_eq!(replaced.play_count, 1);
        assert_eq!(replaced.commit_sha.as_deref(), Some("def7654321"));
        assert_eq!(replaced.version, "0.20.0");
        assert_eq!(replaced.commit_date.as_deref(), Some("2026-12-29 12:34"));

        set_version_pinned(&versions_root, &installed.id, true).expect("pin");
        assert!(find_replaceable_branch_slot(&versions_root, "main", "abc1234567", true, None).is_none());
    }

    #[test]
    fn update_leaves_one_unpinned_build_per_branch_and_renames_it() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let source = dir.path().join("source");
        fs::create_dir_all(&source).expect("mkdir source");
        fs::write(source.join("index.html"), "build").expect("write source");
        let install = |branch: &str, sha: &str| {
            install_dist_dir_as_version(
                &source,
                &versions_root,
                &format!("{branch}-{sha}"),
                VersionInstallOptions {
                    display_name: Some(format!("{branch} ({sha})")),
                    version_label: Some("0.19.0".to_string()),
                    source: VersionSource::Branch,
                    release_tag: None,
                    asset_name: None,
                    branch: Some(branch.to_string()),
                    commit_sha: Some(sha.to_string()),
                    commit_message: None,
                    commit_date: None,
                    pinned: false,
                    release_notes: None,
                    changelog_snapshot: None,
                    sha256: None,
                    checksum_status: None,
                },
            )
            .expect("install")
        };
        let duplicate = install("main", "aaaaaaa");
        let current = install("main", "bbbbbbb");
        let updated = replace_version_dist_preserving_meta(
            &versions_root,
            &current.id,
            &source,
            false,
            Some("0.20.0".to_string()),
            Some("ccccccc3dddddddd".to_string()),
            None,
            None,
            None,
            None,
        )
        .expect("update");
        assert_eq!(updated.name, "main (ccccccc)");

        // The freshly updated build is the one passed as preserved, as the real update does.
        // Its timestamp may equal the duplicate's, so make the order explicit.
        let meta_path = versions_root.join(&duplicate.id).join("meta.json");
        let mut meta: serde_json::Value =
            serde_json::from_slice(&fs::read(&meta_path).expect("read")).expect("parse");
        meta["installedAt"] = "2026-01-01 00:00:00".into();
        fs::write(&meta_path, meta.to_string()).expect("write");
        let preserve = [current.id.clone()];
        let preview =
            preview_obsolete_branch_versions(&versions_root, &preserve, None).expect("preview");
        let preview_ids: Vec<String> = preview.iter().map(|version| version.id.clone()).collect();
        assert_eq!(preview_ids, vec![duplicate.id.clone()]);
        assert!(preview[0].size_bytes > 0);
        assert_eq!(list_installed_versions(&versions_root).expect("list").len(), 2);

        // Only builds shown to the user are deleted.
        let unseen =
            cleanup_obsolete_branch_versions(&versions_root, &preserve, None, Some(&[]))
                .expect("nothing confirmed");
        assert_eq!(unseen.deleted_count, 0);
        let removed =
            cleanup_obsolete_branch_versions(&versions_root, &preserve, None, Some(&preview_ids))
                .expect("cleanup");
        assert_eq!((removed.deleted_count, removed.freed_bytes), (1, preview[0].size_bytes));
        assert_eq!(list_installed_versions(&versions_root).expect("list").len(), 1);
    }

    #[test]
    fn branch_cleanup_keeps_pinned_and_running_versions_then_removes_inactive_duplicate() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let source = dir.path().join("source");
        fs::create_dir_all(&source).expect("mkdir source");
        fs::write(source.join("index.html"), "branch build").expect("write source");

        let make_branch = |id: &str, sha: &str| {
            install_dist_dir_as_version(
                &source,
                &versions_root,
                id,
                VersionInstallOptions {
                    display_name: Some(id.to_string()),
                    version_label: Some("0.6.0".to_string()),
                    source: VersionSource::Branch,
                    release_tag: None,
                    asset_name: None,
                    branch: Some("main".to_string()),
                    commit_sha: Some(sha.to_string()),
                    commit_message: None,
                    commit_date: None,
                    pinned: false,
                    release_notes: None,
                    changelog_snapshot: None,
                    sha256: None,
                    checksum_status: None,
                },
            )
            .expect("install branch")
        };
        let old = make_branch("main-old", "oldsha123456");
        let newest = make_branch("main-new", "newsha123456");
        let pinned = make_branch("main-pinned", "pinsha123456");
        for (version, installed_at) in [
            (&old, "2026-01-01 00:00:00"),
            (&newest, "2026-12-29 00:00:00"),
            (&pinned, "2025-01-01 00:00:00"),
        ] {
            let meta_path = versions_root.join(&version.id).join("meta.json");
            let mut value: serde_json::Value =
                serde_json::from_slice(&fs::read(&meta_path).expect("read meta")).expect("parse meta");
            value["installedAt"] = serde_json::Value::String(installed_at.to_string());
            fs::write(&meta_path, serde_json::to_vec_pretty(&value).expect("serialize meta"))
                .expect("write meta");
        }
        set_version_pinned(&versions_root, &pinned.id, true).expect("pin old version");

        let cleanup = |preserve: &[String], active: Option<&Path>| {
            cleanup_obsolete_branch_versions(&versions_root, preserve, active, None)
                .expect("cleanup")
                .deleted_count
        };
        assert_eq!(cleanup(std::slice::from_ref(&old.id), None), 0, "selected build stays");
        assert_eq!(cleanup(&[], Some(Path::new(&old.dist_path))), 0, "running build stays");
        assert_eq!(list_installed_versions(&versions_root).unwrap().len(), 3);
        assert_eq!(cleanup(&[], None), 1);
        let remaining = list_installed_versions(&versions_root).expect("remaining versions");
        assert!(remaining.iter().any(|version| version.id == newest.id));
        assert!(remaining.iter().any(|version| version.id == pinned.id && version.pinned));
        assert!(!remaining.iter().any(|version| version.id == old.id));
    }

    #[test]
    fn damaged_recovery_folder_does_not_hide_other_installed_versions() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let source = dir.path().join("source");
        fs::create_dir_all(&source).expect("mkdir source");
        fs::write(source.join("index.html"), "valid version").expect("write source");
        let good = install_dist_dir_as_version(
            &source,
            &versions_root,
            "good-version",
            VersionInstallOptions {
                display_name: Some("Good".to_string()),
                version_label: Some("0.6.0".to_string()),
                source: VersionSource::Branch,
                release_tag: None,
                asset_name: None,
                branch: Some("main".to_string()),
                commit_sha: Some("goodsha123456".to_string()),
                commit_message: None,
                commit_date: None,
                pinned: false,
                release_notes: None,
                changelog_snapshot: None,
                sha256: None,
                checksum_status: None,
            },
        )
        .expect("install good version");

        let damaged = versions_root.join("damaged-version");
        fs::create_dir_all(damaged.join("dist")).expect("mkdir damaged");
        fs::write(damaged.join(".replace-in-progress"), b"replace").expect("journal");
        fs::write(damaged.join(".replace-committed"), b"committed").expect("commit marker");
        fs::write(damaged.join(".replace-old-dist"), b"not a directory").expect("bad backup");

        let installed = list_installed_versions(&versions_root).expect("list remains available");
        assert_eq!(installed.len(), 1);
        assert_eq!(installed[0].id, good.id);
    }

    #[test]
    fn finished_update_stays_usable_when_old_files_cannot_be_deleted() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let slot = versions_root.join("main-abc1234");
        fs::create_dir_all(slot.join("dist")).expect("dist");
        fs::write(slot.join("dist/index.html"), "new").expect("index");
        fs::write(
            slot.join("meta.json"),
            r#"{"id":"main-abc1234","name":"Main","version":"0.20.0","source":"branch","installedAt":"2026-12-29 12:00:00","sizeBytes":3,"branch":"main"}"#,
        )
        .expect("meta");
        fs::write(slot.join(REPLACE_IN_PROGRESS), "replace").expect("marker");
        fs::write(slot.join(REPLACE_COMMITTED), "committed").expect("marker");
        // A file here makes remove_dir_all fail, like a locked folder on Windows.
        fs::write(slot.join(REPLACE_OLD_DIST), "locked").expect("old dist");

        assert_eq!(list_installed_versions(&versions_root).expect("list").len(), 1);
        // The markers stay, so the old files can never be mistaken for a backup to restore.
        assert!(slot.join(REPLACE_COMMITTED).is_file());
        let source = dir.path().join("source");
        fs::create_dir_all(&source).expect("source");
        fs::write(source.join("index.html"), "newer").expect("source index");
        let replace = || {
            replace_version_dist_preserving_meta(
                &versions_root, "main-abc1234", &source, false, None, None, None, None, None, None,
            )
        };
        assert!(replace().is_err());
        assert_eq!(fs::read_to_string(slot.join("dist/index.html")).expect("dist"), "new");

        fs::remove_file(slot.join(REPLACE_OLD_DIST)).expect("unlock");
        replace().expect("replace after unlock");
        assert_eq!(fs::read_to_string(slot.join("dist/index.html")).expect("dist"), "newer");
        assert!(!slot.join(REPLACE_COMMITTED).exists());
    }

    #[test]
    fn interrupted_branch_replacement_rolls_back_on_next_library_read() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let src_dist = dir.path().join("src_dist");
        fs::create_dir_all(&src_dist).expect("mkdir source");
        fs::write(src_dist.join("index.html"), "previous build").expect("source file");
        let installed = install_dist_dir_as_version(
            &src_dist,
            &versions_root,
            "main-managed",
            VersionInstallOptions {
                display_name: Some("Main".to_string()),
                version_label: Some("0.6.0".to_string()),
                source: VersionSource::Branch,
                release_tag: None,
                asset_name: None,
                branch: Some("main".to_string()),
                commit_sha: Some("oldsha123456".to_string()),
                commit_message: None,
                commit_date: None,
                pinned: false,
                release_notes: None,
                changelog_snapshot: None,
                sha256: None,
                checksum_status: None,
            },
        )
        .expect("install");
        let version_dir = versions_root.join(&installed.id);
        fs::copy(version_dir.join("meta.json"), version_dir.join(REPLACE_META_BACKUP))
            .expect("backup metadata");
        fs::copy(version_dir.join("manifest.json"), version_dir.join(REPLACE_MANIFEST_BACKUP))
            .expect("backup manifest");
        fs::rename(version_dir.join("dist"), version_dir.join(REPLACE_OLD_DIST))
            .expect("old dist moved");
        fs::create_dir_all(version_dir.join("dist")).expect("new dist");
        fs::write(version_dir.join("dist/index.html"), "incomplete new build").expect("new file");
        fs::write(version_dir.join(REPLACE_IN_PROGRESS), b"replace").expect("journal");

        let recovered = list_installed_versions(&versions_root).expect("recover on read");
        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].id, installed.id);
        assert_eq!(fs::read_to_string(version_dir.join("dist/index.html")).unwrap(), "previous build");
        assert!(verify_version_integrity(&versions_root, &installed.id).unwrap().ok);
        assert!(!version_dir.join(REPLACE_IN_PROGRESS).exists());
    }

    #[test]
    fn verify_integrity_rejects_traversal_in_manifest_and_parses_sha256_digest() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let vdir = versions_root.join("slot-trav");
        fs::create_dir_all(vdir.join("dist")).expect("mkdir");
        fs::write(vdir.join("dist").join("index.html"), "<html>ok</html>").expect("html");
        fs::write(
            vdir.join("manifest.json"),
            r#"{"files":[{"path":"../evil.js","sizeBytes":4,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}],"totalBytes":4,"fileCount":1,"createdAt":"2026-12-28 12:00:00"}"#,
        )
        .expect("manifest");

        let rep = verify_version_integrity(&versions_root, "slot-trav").expect("verify");
        assert!(!rep.ok);
        assert!(rep.corrupted_files.contains(&"../evil.js".to_string()));
        assert!(rep.missing_files.contains(&"index.html".to_string()));

        assert_eq!(
            parse_sha256_digest(Some("sha256:AABBCCDD00112233445566778899AABBCCDDEEFF00112233445566778899AABB")).as_deref(),
            Some("aabbccdd00112233445566778899aabbccddeeff00112233445566778899aabb")
        );
        assert!(parse_sha256_digest(Some("sha256:short")).is_none());
    }

    #[test]
    fn last_played_commit_survives_an_update_and_stays_with_its_branch() {
        let dir = tempdir().expect("tempdir");
        let dist = dir.path().join("src");
        fs::create_dir_all(&dist).expect("dist");
        fs::write(dist.join("index.html"), "one").expect("page");
        let root = dir.path().join("versions");
        let built = import_game_folder(&dist, &root, "Main".to_string()).expect("import");
        assert!(dist.join("index.html").is_file(), "the original stays");
        let path = root.join(&built.id).join("meta.json");
        let edit = |change: &dyn Fn(&mut VersionMetadataFile)| {
            let mut meta: VersionMetadataFile = serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("meta");
            change(&mut meta);
            fs::write(&path, serde_json::to_string(&meta).expect("json")).expect("write");
        };
        edit(&|m| {
            m.branch = Some("main".to_string());
            m.commit_sha = Some("a".repeat(40));
        });
        assert_eq!(last_played_commit(&root, "main"), None);

        record_version_play_start(&root, &built.id).expect("play");
        edit(&|m| m.commit_sha = Some("b".repeat(40)));
        assert_eq!(last_played_commit(&root, "main"), Some("a".repeat(40)));
        assert_eq!(last_played_commit(&root, "dev/other"), None);
    }

    #[test]
    fn only_one_unfinished_download_is_kept() {
        let dir = tempdir().expect("tempdir");
        let keep = dir.path().join(".partial-aa.zip");
        fs::write(&keep, b"abc").expect("write");
        fs::write(dir.path().join(".partial-bb.zip"), b"old").expect("write");
        fs::write(dir.path().join("other.zip"), b"x").expect("write");
        remove_other_partials(dir.path(), Some(&keep));
        assert!(keep.is_file() && dir.path().join("other.zip").is_file());
        assert!(!dir.path().join(".partial-bb.zip").exists());
        let (mut hasher, have) = hash_partial(&keep);
        assert_eq!(have, 3);
        hasher.update(b"def");
        assert_eq!(hasher.finalize(), Sha256::digest(b"abcdef"));
    }

    #[test]
    fn export_and_import_version_bundle_roundtrip() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let src_dist = dir.path().join("src_dist");
        fs::create_dir_all(&src_dist).expect("mkdir");
        fs::write(src_dist.join("index.html"), "<html>bundle</html>").expect("write");

        let installed = install_dist_dir_as_version(
            &src_dist,
            &versions_root,
            "bundle-src",
            VersionInstallOptions {
                display_name: Some("Bundle Src".to_string()),
                version_label: Some("0.4.0".to_string()),
                source: VersionSource::Branch,
                release_tag: None,
                asset_name: None,
                branch: Some("main".to_string()),
                commit_sha: Some("1234567890".to_string()),
                commit_message: Some("init".to_string()),
                commit_date: None,
                pinned: false,
                release_notes: None,
                changelog_snapshot: None,
                sha256: None,
                checksum_status: None,
            },
        )
        .expect("install");

        let bundle_zip = dir.path().join("out").join("tideland-bundle.zip");
        let exported = export_version_bundle(&versions_root, &installed.id, &bundle_zip)
            .expect("export bundle");
        assert!(exported.size_bytes > 0);
        assert_eq!(exported.sha256.len(), 64);

        let imported = import_version_bundle(&bundle_zip, &versions_root).expect("import bundle");
        assert_ne!(imported.id, installed.id);
        assert_eq!(imported.branch.as_deref(), Some("main"));
        assert!(Path::new(&imported.dist_path).join("index.html").is_file());
    }

    #[test]
    fn compare_versions_detects_added_removed_changed_files() {
        let dir = tempdir().expect("tempdir");
        let versions_root = dir.path().join("versions");
        let dist_a = dir.path().join("dist_a");
        let dist_b = dir.path().join("dist_b");
        fs::create_dir_all(&dist_a).expect("mkdir a");
        fs::create_dir_all(&dist_b).expect("mkdir b");

        fs::write(dist_a.join("index.html"), "<html>A</html>").expect("write");
        fs::write(dist_a.join("old.js"), "old").expect("write");

        fs::write(dist_b.join("index.html"), "<html>B-changed</html>").expect("write");
        fs::write(dist_b.join("new.js"), "new").expect("write");

        let opts_a = VersionInstallOptions {
            display_name: Some("A".to_string()),
            version_label: Some("1.0".to_string()),
            source: VersionSource::Zip,
            release_tag: None,
            asset_name: None,
            branch: None,
            commit_sha: None,
            commit_message: None,
            commit_date: None,
            pinned: false,
            release_notes: None,
            changelog_snapshot: None,
            sha256: None,
            checksum_status: None,
        };
        let opts_b = VersionInstallOptions {
            display_name: Some("B".to_string()),
            ..opts_a.clone()
        };
        let va = install_dist_dir_as_version(&dist_a, &versions_root, "slot-a", opts_a)
            .expect("install a");
        let vb = install_dist_dir_as_version(&dist_b, &versions_root, "slot-b", opts_b)
            .expect("install b");

        let diff = compare_versions(&versions_root, &va.id, &vb.id).expect("compare");
        assert_eq!(diff.added_files, vec!["new.js".to_string()]);
        assert_eq!(diff.removed_files, vec!["old.js".to_string()]);
        assert_eq!(diff.changed_files, vec!["index.html".to_string()]);
    }
}
