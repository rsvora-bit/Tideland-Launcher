use crate::error::AppError;
use chrono::{DateTime, Local, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

const MAX_SAVE_JSON_BYTES: u64 = 20 * 1024 * 1024;
static BACKUP_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

type BackupCacheMap = HashMap<PathBuf, (u64, u128, SaveBackupEntry)>;
static BACKUP_METADATA_CACHE: OnceLock<Mutex<BackupCacheMap>> = OnceLock::new();

fn backup_cache() -> &'static Mutex<BackupCacheMap> {
    BACKUP_METADATA_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBackupMetadata {
    pub seed: Option<i64>,
    pub save_version: Option<u64>,
    pub world_generation: Option<u64>,
    pub world_revision: Option<u64>,
    pub saved_at_label: Option<String>,
    pub structure_count: Option<usize>,
    pub recognized_tideland_save: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBackupEntry {
    pub id: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub modified_at: String,
    pub metadata: SaveBackupMetadata,
    #[serde(default)]
    pub label: Option<String>,
}

fn read_backup_labels(backups_root: &Path) -> std::collections::HashMap<String, String> {
    let path = backups_root.join(".labels.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return std::collections::HashMap::new();
    };
    serde_json::from_str::<std::collections::HashMap<String, String>>(raw.trim_start_matches('\u{FEFF}'))
        .unwrap_or_default()
}

pub fn set_backup_label(
    backups_root: &Path,
    id: &str,
    label: Option<String>,
) -> Result<(), AppError> {
    let _target = resolve_backup_path(backups_root, id)?;
    let mut labels = read_backup_labels(backups_root);
    let cleaned = label
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if let Some(val) = cleaned {
        labels.insert(id.to_string(), val);
    } else {
        labels.remove(id);
    }
    let json = serde_json::to_string_pretty(&labels)
        .map_err(|err| AppError::io("Nepodařilo se serializovat štítky záloh.", err))?;
    let tmp_path = backups_root.join(format!(".labels.{}.tmp", std::process::id()));
    fs::write(&tmp_path, json.as_bytes())
        .map_err(|err| AppError::io("Nepodařilo se zapsat štítky záloh.", err))?;
    fs::rename(&tmp_path, backups_root.join(".labels.json")).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        AppError::io("Nepodařilo se uložit štítky záloh.", err)
    })?;
    Ok(())
}

pub fn list_backups(backups_root: &Path) -> Result<Vec<SaveBackupEntry>, AppError> {
    if !backups_root.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(backups_root)
        .map_err(|err| AppError::io("Nepodařilo se načíst složku záloh savů.", err))?;

    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    let mut result = Vec::new();
    for entry_res in entries {
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with('.'))
            .unwrap_or(false)
        {
            continue;
        }
        let is_json = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("json"))
            .unwrap_or(false);
        if !is_json {
            continue;
        }
        seen_paths.insert(path.clone());
        if let Ok(item) = inspect_backup_file_cached(&path) {
            result.push(item);
        }
    }

    if let Ok(mut guard) = backup_cache().lock() {
        guard.retain(|cached_path, _| {
            !cached_path.starts_with(backups_root) || seen_paths.contains(cached_path)
        });
    }

    let labels = read_backup_labels(backups_root);
    for item in &mut result {
        item.label = labels.get(&item.id).cloned();
    }

    result.sort_by(|a, b| b.modified_at.cmp(&a.modified_at));
    Ok(result)
}

pub fn import_backup(source_path: &Path, backups_root: &Path) -> Result<SaveBackupEntry, AppError> {
    if !source_path.is_file() {
        return Err(AppError::not_found(
            "Vybraný soubor zálohy neexistuje.",
            source_path.display().to_string(),
        ));
    }

    let meta = fs::metadata(source_path)
        .map_err(|err| AppError::io("Nepodařilo se ověřit velikost souboru zálohy.", err))?;
    if meta.len() == 0 {
        return Err(AppError::invalid_input(
            "Vybraný .json soubor je prázdný.",
            source_path.display().to_string(),
        ));
    }
    if meta.len() > MAX_SAVE_JSON_BYTES {
        return Err(AppError::invalid_input(
            "Soubor zálohy je příliš velký (limit je 20 MB).",
            format!("size={} bytes", meta.len()),
        ));
    }

    let raw = fs::read_to_string(source_path).map_err(|err| {
        AppError::io("Soubor zálohy není čitelný jako text UTF-8.", err)
    })?;
    let clean_raw = raw.trim_start_matches('\u{FEFF}');
    let parsed: Value = serde_json::from_str(clean_raw).map_err(|err| {
        AppError::invalid_input(
            "Vybraný soubor není platný JSON.",
            err.to_string(),
        )
    })?;

    if !parsed.is_object() && !parsed.is_array() {
        return Err(AppError::invalid_input(
            "Soubor zálohy musí obsahovat JSON objekt nebo pole.",
            "Root JSON value is primitive",
        ));
    }

    fs::create_dir_all(backups_root)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit složku záloh savů.", err))?;

    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("tideland-save");
    let safe_stem = sanitize_file_stem(stem);
    let mut dest_name = format!("{safe_stem}.json");
    let mut dest_path = backups_root.join(&dest_name);
    if dest_path.exists() {
        let stamp = Local::now().format("%Y%m%d-%H%M%S");
        dest_name = format!("{safe_stem}-{stamp}.json");
        dest_path = backups_root.join(&dest_name);
        let mut idx = 1u32;
        while dest_path.exists() {
            dest_name = format!("{safe_stem}-{stamp}-{idx}.json");
            dest_path = backups_root.join(&dest_name);
            idx += 1;
        }
    }

    write_file_atomically(&dest_path, clean_raw.as_bytes())?;
    inspect_backup_file(&dest_path)
}

pub fn export_backup(
    backups_root: &Path,
    id: &str,
    dest_path: &Path,
) -> Result<(), AppError> {
    let source = resolve_backup_path(backups_root, id)?;
    if !source.is_file() {
        return Err(AppError::not_found(
            "Požadovaná záloha už neexistuje.",
            source.display().to_string(),
        ));
    }

    let bytes = fs::read(&source)
        .map_err(|err| AppError::io("Nepodařilo se přečíst uloženou zálohu.", err))?;
    write_file_atomically(dest_path, &bytes)
}

pub fn delete_backup(backups_root: &Path, id: &str) -> Result<(), AppError> {
    let target = resolve_backup_path(backups_root, id)?;
    if !target.is_file() {
        return Err(AppError::not_found(
            "Záloha ke smazání nebyla nalezena.",
            target.display().to_string(),
        ));
    }
    fs::remove_file(&target)
        .map_err(|err| AppError::io("Nepodařilo se smazat vybranou zálohu.", err))
}

fn resolve_backup_path(backups_root: &Path, id: &str) -> Result<PathBuf, AppError> {
    if id.is_empty()
        || id.contains("..")
        || id.contains('/')
        || id.contains('\\')
        || id.contains(':')
        || id.contains('\0')
        || !id.to_ascii_lowercase().ends_with(".json")
    {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor souboru zálohy.",
            id.to_string(),
        ));
    }

    if !backups_root.is_dir() {
        return Err(AppError::not_found(
            "Složka záloh savů neexistuje.",
            backups_root.display().to_string(),
        ));
    }

    let canon_root = fs::canonicalize(backups_root)
        .map_err(|err| AppError::io("Nepodařilo se ověřit složku záloh.", err))?;
    let candidate = canon_root.join(id);
    if !candidate.exists() {
        return Err(AppError::not_found(
            "Požadovaná záloha už neexistuje.",
            candidate.display().to_string(),
        ));
    }

    let canon_target = fs::canonicalize(&candidate)
        .map_err(|err| AppError::io("Nepodařilo se ověřit cestu zálohy.", err))?;
    if !canon_target.starts_with(&canon_root) {
        return Err(AppError::invalid_input(
            "Cesta zálohy míří mimo povolenou složku.",
            canon_target.display().to_string(),
        ));
    }

    Ok(canon_target)
}

fn inspect_backup_file_cached(path: &Path) -> Result<SaveBackupEntry, AppError> {
    let meta = fs::metadata(path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst metadata souboru zálohy.", err))?;
    let size_bytes = meta.len();
    let modified_nanos = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    if modified_nanos > 0 {
        if let Ok(guard) = backup_cache().lock() {
            if let Some((cached_size, cached_nanos, entry)) = guard.get(path) {
                if *cached_size == size_bytes && *cached_nanos == modified_nanos {
                    return Ok(entry.clone());
                }
            }
        }
    }

    let entry = inspect_backup_file_with_meta(path, &meta)?;
    if modified_nanos > 0 {
        if let Ok(mut guard) = backup_cache().lock() {
            guard.insert(path.to_path_buf(), (size_bytes, modified_nanos, entry.clone()));
        }
    }
    Ok(entry)
}

fn inspect_backup_file(path: &Path) -> Result<SaveBackupEntry, AppError> {
    let meta = fs::metadata(path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst metadata souboru zálohy.", err))?;
    inspect_backup_file_with_meta(path, &meta)
}

fn inspect_backup_file_with_meta(
    path: &Path,
    meta: &fs::Metadata,
) -> Result<SaveBackupEntry, AppError> {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| AppError::invalid_input("Neplatný název souboru.", path.display().to_string()))?
        .to_string();
    let modified_at = meta
        .modified()
        .ok()
        .map(|st| {
            let dt: DateTime<Local> = DateTime::from(st);
            dt.format("%Y-%m-%d %H:%M:%S").to_string()
        })
        .unwrap_or_else(|| "Neznámé datum".to_string());

    let raw = fs::read_to_string(path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst obsah zálohy.", err))?;
    let metadata = serde_json::from_str::<Value>(raw.trim_start_matches('\u{FEFF}'))
        .map(|v| extract_tideland_metadata(&v))
        .unwrap_or_else(|_| SaveBackupMetadata {
            seed: None,
            save_version: None,
            world_generation: None,
            world_revision: None,
            saved_at_label: None,
            structure_count: None,
            recognized_tideland_save: false,
        });

    Ok(SaveBackupEntry {
        id: file_name.clone(),
        file_name,
        size_bytes: meta.len(),
        modified_at,
        metadata,
        label: None,
    })
}

pub fn extract_tideland_metadata(root: &Value) -> SaveBackupMetadata {
    let state = root.get("state").filter(|s| s.is_object()).unwrap_or(root);

    let seed = state.get("seed").and_then(Value::as_i64);
    let save_version = state.get("version").and_then(Value::as_u64);
    let world_generation = state.get("worldGeneration").and_then(Value::as_u64);
    let world_revision = state.get("worldRevision").and_then(Value::as_u64);
    let structure_count = state
        .get("structures")
        .and_then(Value::as_array)
        .map(Vec::len);

    let saved_at_val = root
        .get("savedAt")
        .or_else(|| root.get("timestamp"))
        .or_else(|| state.get("savedAt"))
        .or_else(|| state.get("timestamp"));

    let saved_at_label = saved_at_val.and_then(format_timestamp_value);
    let recognized_tideland_save =
        seed.is_some() || world_revision.is_some() || save_version.is_some();

    SaveBackupMetadata {
        seed,
        save_version,
        world_generation,
        world_revision,
        saved_at_label,
        structure_count,
        recognized_tideland_save,
    }
}

fn format_timestamp_value(v: &Value) -> Option<String> {
    if let Some(s) = v.as_str() {
        let trimmed = s.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.chars().take(64).collect());
        }
    }
    if let Some(num) = v.as_i64() {
        if num <= 0 {
            return None;
        }
        // Treat values >= 1e12 as epoch milliseconds, >= 1e9 as epoch seconds.
        let dt_utc = if num >= 1_000_000_000_000 {
            Utc.timestamp_millis_opt(num).single()
        } else if num >= 1_000_000_000 {
            Utc.timestamp_opt(num, 0).single()
        } else {
            None
        };
        if let Some(dt) = dt_utc {
            return Some(
                dt.with_timezone(&Local)
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
            );
        }
    }
    None
}

fn sanitize_file_stem(stem: &str) -> String {
    let cleaned: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "tideland-save".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn write_file_atomically(dest_path: &Path, bytes: &[u8]) -> Result<(), AppError> {
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| AppError::io("Nepodařilo se vytvořit cílovou složku.", err))?;
    }
    let seq = BACKUP_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = match dest_path.file_name().and_then(|n| n.to_str()) {
        Some(name) => format!("{name}.tmp.{}.{seq}", std::process::id()),
        None => format!("backup.json.tmp.{}.{seq}", std::process::id()),
    };
    let tmp_path = dest_path.with_file_name(tmp_name);
    {
        let mut f = fs::File::create(&tmp_path)
            .map_err(|err| AppError::io("Nepodařilo se vytvořit dočasný soubor zálohy.", err))?;
        f.write_all(bytes)
            .map_err(|err| AppError::io("Nepodařilo se zapsat zálohu na disk.", err))?;
        f.sync_all()
            .map_err(|err| AppError::io("Nepodařilo se synchronizovat zápis zálohy.", err))?;
    }
    fs::rename(&tmp_path, dest_path).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        AppError::io("Nepodařilo se uložit soubor zálohy.", err)
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn valid_tideland_save_envelope_imports_with_metadata() {
        let dir = tempdir().expect("tempdir");
        let backups_dir = dir.path().join("save-backups");
        let src_file = dir.path().join("slot1.json");
        fs::write(
            &src_file,
            r#"{
                "savedAt": 1766940000000,
                "state": {
                    "version": 1,
                    "seed": 424242,
                    "worldGeneration": 5,
                    "worldRevision": 12,
                    "structures": [{"id": "structure-1"}]
                }
            }"#,
        )
        .expect("write");

        let entry = import_backup(&src_file, &backups_dir).expect("import");
        assert!(entry.metadata.recognized_tideland_save);
        assert_eq!(entry.metadata.seed, Some(424242));
        assert_eq!(entry.metadata.save_version, Some(1));
        assert_eq!(entry.metadata.world_generation, Some(5));
        assert_eq!(entry.metadata.world_revision, Some(12));
        assert_eq!(entry.metadata.structure_count, Some(1));
        assert!(entry.metadata.saved_at_label.is_some());
    }

    #[test]
    fn valid_non_tideland_json_imports_safely_without_crash() {
        let dir = tempdir().expect("tempdir");
        let backups_dir = dir.path().join("save-backups");
        let src_file = dir.path().join("custom.json");
        fs::write(&src_file, r#"{"hello": "world"}"#).expect("write");

        let entry = import_backup(&src_file, &backups_dir).expect("import");
        assert!(!entry.metadata.recognized_tideland_save);
        assert_eq!(entry.metadata.seed, None);
    }

    #[test]
    fn invalid_json_is_rejected() {
        let dir = tempdir().expect("tempdir");
        let backups_dir = dir.path().join("save-backups");
        let src_file = dir.path().join("bad.json");
        fs::write(&src_file, "{not valid json").expect("write");

        let err = import_backup(&src_file, &backups_dir).expect_err("must reject invalid json");
        assert_eq!(err.code, "INVALID_INPUT");
    }

    #[test]
    fn rejects_backup_ids_with_colon_or_traversal() {
        let dir = tempdir().expect("tempdir");
        let backups_dir = dir.path().join("save-backups");
        fs::create_dir_all(&backups_dir).expect("mkdir");

        let colon_err = delete_backup(&backups_dir, "C:slot1.json").expect_err("colon rejected");
        assert_eq!(colon_err.code, "INVALID_INPUT");

        let ads_err =
            export_backup(&backups_dir, "slot1.json::$DATA", &dir.path().join("out.json"))
                .expect_err("ads colon rejected");
        assert_eq!(ads_err.code, "INVALID_INPUT");

        let trav_err = delete_backup(&backups_dir, "../other.json").expect_err("traversal rejected");
        assert_eq!(trav_err.code, "INVALID_INPUT");
    }
}
