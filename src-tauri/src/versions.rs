use crate::config::is_safe_identifier;
use crate::error::AppError;
use chrono::Local;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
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
    pub pinned: bool,
    #[serde(default)]
    pub release_notes: Option<String>,
    #[serde(default)]
    pub changelog_snapshot: Option<String>,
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
    pub pinned: bool,
    #[serde(default)]
    pub release_notes: Option<String>,
    #[serde(default)]
    pub changelog_snapshot: Option<String>,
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
    pub version_count: usize,
    pub unpinned_deletable_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GithubReleaseAssetInfo {
    pub name: String,
    pub download_url: String,
    pub size_bytes: u64,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub tag_name: String,
    pub asset_name: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<u8>,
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
}

pub fn list_installed_versions(versions_root: &Path) -> Result<Vec<InstalledVersion>, AppError> {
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
                    pinned: meta.pinned,
                    release_notes: meta.release_notes,
                    changelog_snapshot: meta.changelog_snapshot,
                });
            }
        }
    }

    list.sort_by(|a, b| b.installed_at.cmp(&a.installed_at));
    Ok(list)
}

pub struct VersionInstallOptions {
    pub display_name: Option<String>,
    pub version_label: Option<String>,
    pub source: VersionSource,
    pub release_tag: Option<String>,
    pub asset_name: Option<String>,
    pub branch: Option<String>,
    pub commit_sha: Option<String>,
    pub commit_message: Option<String>,
    pub pinned: bool,
    pub release_notes: Option<String>,
    pub changelog_snapshot: Option<String>,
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
                pinned: false,
                release_notes,
                changelog_snapshot: None,
            },
            true,
        )
    })();

    let _ = fs::remove_dir_all(&staging_dir);
    extract_result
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
        pinned: opts.pinned,
        release_notes: opts.release_notes,
        changelog_snapshot: opts.changelog_snapshot,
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
        pinned: meta.pinned,
        release_notes: meta.release_notes,
        changelog_snapshot: meta.changelog_snapshot,
    })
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
        pinned: meta.pinned,
        release_notes: meta.release_notes,
        changelog_snapshot: meta.changelog_snapshot,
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

pub fn compute_storage_sizes(versions_root: &Path, git_cache_dir: &Path) -> (u64, u64) {
    let versions_bytes = if versions_root.is_dir() {
        compute_dir_size(versions_root).unwrap_or(0)
    } else {
        0
    };
    let git_cache_bytes = if git_cache_dir.is_dir() {
        compute_dir_size(git_cache_dir).unwrap_or(0)
    } else {
        0
    };
    (versions_bytes, git_cache_bytes)
}

pub fn build_storage_usage_stats(
    installed: &[InstalledVersion],
    active_source: &str,
    versions_bytes: u64,
    git_cache_bytes: u64,
) -> StorageUsageStats {
    let version_count = installed.len();
    let unpinned_deletable_count = installed
        .iter()
        .filter(|v| !v.pinned && active_source != format!("version:{}", v.id))
        .count();

    StorageUsageStats {
        versions_bytes,
        git_cache_bytes,
        version_count,
        unpinned_deletable_count,
    }
}

#[cfg(test)]
pub fn storage_usage_stats(
    versions_root: &Path,
    git_cache_dir: &Path,
    active_source: &str,
) -> StorageUsageStats {
    let installed = list_installed_versions(versions_root).unwrap_or_default();
    let (versions_bytes, git_cache_bytes) = compute_storage_sizes(versions_root, git_cache_dir);
    build_storage_usage_stats(&installed, active_source, versions_bytes, git_cache_bytes)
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
                .or_else(|| {
                    r.assets
                        .iter()
                        .find(|a| a.name.to_ascii_lowercase().ends_with(".zip"))
                })
                .map(|a| GithubReleaseAssetInfo {
                    name: a.name.clone(),
                    download_url: a.browser_download_url.clone(),
                    size_bytes: a.size,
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

pub async fn download_github_release_asset(
    app: &AppHandle,
    versions_root: &Path,
    tag_name: &str,
    release_name: &str,
    asset_name: &str,
    download_url: &str,
    release_notes: Option<String>,
) -> Result<InstalledVersion, AppError> {
    let validated_url = validate_github_download_url(download_url)?;

    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("Nepodařilo se připravit složku pro stažení buildu.", err))?;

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

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .redirect(policy)
        .user_agent(LAUNCHER_USER_AGENT)
        .build()
        .map_err(|err| AppError::network("Nepodařilo se vytvořit HTTP klienta pro stahování.", err.to_string()))?;

    let resp = client.get(validated_url).send().await.map_err(|err| {
        AppError::network(
            "Nepodařilo se stáhnout build z GitHub Releases.",
            err.to_string(),
        )
    })?;

    if !resp.status().is_success() {
        return Err(AppError::network(
            format!("Stahování z GitHubu selhalo (HTTP {}).", resp.status().as_u16()),
            asset_name.to_string(),
        ));
    }

    let total_bytes = resp.content_length();
    let tmp_zip = versions_root.join(format!(".tmp-dl-{}.zip", next_unique_tag()));
    let _ = tokio::fs::remove_file(&tmp_zip).await;

    let download_res: Result<u64, AppError> = async {
        let mut out = tokio::fs::File::create(&tmp_zip)
            .await
            .map_err(|err| AppError::io("Nepodařilo se vytvořit dočasný soubor pro stažení.", err))?;
        let mut downloaded: u64 = 0;
        let mut stream = resp.bytes_stream();
        let mut last_emit = Instant::now() - Duration::from_millis(200);
        let mut last_percent: Option<u8> = None;

        while let Some(chunk_res) = stream.next().await {
            let chunk = chunk_res.map_err(|err| {
                AppError::network("Přerušeno stahování archivu z GitHubu.", err.to_string())
            })?;
            downloaded = downloaded.saturating_add(chunk.len() as u64);
            if downloaded > MAX_ZIP_TOTAL_BYTES {
                return Err(AppError::invalid_input(
                    "Stahovaný archiv překračuje povolený limit 1 GB.",
                    format!("downloaded={downloaded}"),
                ));
            }
            out.write_all(&chunk)
                .await
                .map_err(|err| AppError::io("Nepodařilo se zapsat stažená data na disk.", err))?;

            let percent = total_bytes
                .filter(|&t| t > 0)
                .map(|t| ((downloaded.saturating_mul(100)) / t).min(100) as u8);

            if percent != last_percent || last_emit.elapsed() >= Duration::from_millis(100) {
                last_percent = percent;
                last_emit = Instant::now();
                let _ = app.emit(
                    "download-progress",
                    DownloadProgressEvent {
                        tag_name: tag_name.to_string(),
                        asset_name: asset_name.to_string(),
                        downloaded_bytes: downloaded,
                        total_bytes,
                        percent,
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
        Ok(downloaded)
    }
    .await;

    let downloaded_bytes = match download_res {
        Ok(n) => n,
        Err(err) => {
            let _ = tokio::fs::remove_file(&tmp_zip).await;
            return Err(err);
        }
    };

    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            tag_name: tag_name.to_string(),
            asset_name: asset_name.to_string(),
            downloaded_bytes,
            total_bytes,
            percent: Some(100),
            phase: "extracting".to_string(),
        },
    );

    let tmp_zip_for_import = tmp_zip.clone();
    let versions_root_owned = versions_root.to_path_buf();
    let release_name_owned = release_name.to_string();
    let tag_name_owned = tag_name.to_string();
    let asset_name_owned = asset_name.to_string();

    let import_res = tokio::task::spawn_blocking(move || {
        import_zip_build(
            &tmp_zip_for_import,
            &versions_root_owned,
            Some(release_name_owned),
            Some(tag_name_owned.clone()),
            VersionSource::Github,
            Some(tag_name_owned),
            Some(asset_name_owned),
            release_notes,
        )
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
                phase: "done".to_string(),
            },
        );
    }

    import_res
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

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
}
