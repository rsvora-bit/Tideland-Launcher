use crate::config::is_safe_identifier;
use crate::error::AppError;
use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_BENCHMARK_JSON_BYTES: u64 = 10 * 1024 * 1024;
static BENCH_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedBenchmarkRun {
    pub id: String,
    pub label: String,
    pub version_tag: Option<String>,
    pub saved_at: String,
    pub data: Value,
}

pub fn read_benchmark_json(path: &Path) -> Result<Value, AppError> {
    if !path.is_file() {
        return Err(AppError::not_found(
            "Vybraný soubor benchmarku neexistuje.",
            path.display().to_string(),
        ));
    }
    let meta = fs::metadata(path)
        .map_err(|err| AppError::io("Nepodařilo se zjistit velikost souboru benchmarku.", err))?;
    if meta.len() == 0 {
        return Err(AppError::invalid_input(
            "Soubor benchmarku je prázdný.",
            path.display().to_string(),
        ));
    }
    if meta.len() > MAX_BENCHMARK_JSON_BYTES {
        return Err(AppError::invalid_input(
            "Soubor benchmarku překračuje limit 10 MB.",
            format!("size={}", meta.len()),
        ));
    }

    let raw = fs::read_to_string(path)
        .map_err(|err| AppError::io("Soubor benchmarku není čitelný jako UTF-8.", err))?;
    let val: Value = serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
        AppError::invalid_input("Soubor benchmarku není platný JSON.", err.to_string())
    })?;
    if !val.is_object() {
        return Err(AppError::invalid_input(
            "Kořenový prvek benchmarku musí být JSON objekt.",
            "Root JSON is not object",
        ));
    }
    Ok(val)
}

pub fn list_saved_benchmarks(dir: &Path) -> Result<Vec<SavedBenchmarkRun>, AppError> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let entries = fs::read_dir(dir)
        .map_err(|err| AppError::io("Nepodařilo se načíst složku benchmarků.", err))?;
    let mut out = Vec::new();
    for entry_res in entries {
        let Ok(entry) = entry_res else { continue };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("json")) != Some(true) {
            continue;
        }
        if fs::metadata(&path).map(|m| m.len() > MAX_BENCHMARK_JSON_BYTES).unwrap_or(true) {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(run) = serde_json::from_str::<SavedBenchmarkRun>(raw.trim_start_matches('\u{FEFF}')) {
                out.push(run);
            }
        }
    }
    out.sort_by(|a, b| a.saved_at.cmp(&b.saved_at));
    Ok(out)
}

pub fn save_benchmark_run(
    dir: &Path,
    label: String,
    version_tag: Option<String>,
    data: Value,
) -> Result<SavedBenchmarkRun, AppError> {
    if !data.is_object() {
        return Err(AppError::invalid_input(
            "Data benchmarku musí být JSON objekt.",
            "Benchmark data is not object",
        ));
    }
    fs::create_dir_all(dir)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit složku benchmarků.", err))?;

    let seq = BENCH_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let id = format!("bench-{stamp}-{seq}");
    let run = SavedBenchmarkRun {
        id: id.clone(),
        label: if label.trim().is_empty() {
            id.clone()
        } else {
            label.trim().to_string()
        },
        version_tag: version_tag.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        saved_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        data,
    };

    let json = serde_json::to_string_pretty(&run)
        .map_err(|err| AppError::io("Nepodařilo se serializovat benchmark.", err))?;
    if json.len() as u64 > MAX_BENCHMARK_JSON_BYTES {
        return Err(AppError::invalid_input(
            "Ukládaný benchmark překračuje limit 10 MB.",
            format!("size={}", json.len()),
        ));
    }
    let tmp = dir.join(format!("{id}.json.tmp.{}.{seq}", std::process::id()));
    let final_path = dir.join(format!("{id}.json"));
    let write_res = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()?;
        Ok(())
    })();
    write_res.and_then(|_| fs::rename(&tmp, &final_path)).map_err(|err| {
        let _ = fs::remove_file(&tmp);
        AppError::io("Nepodařilo se uložit benchmark.", err)
    })?;

    Ok(run)
}

pub fn delete_saved_benchmark(dir: &Path, id: &str) -> Result<(), AppError> {
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor benchmarku.",
            id.to_string(),
        ));
    }
    let target = dir.join(format!("{id}.json"));
    if !target.is_file() {
        return Err(AppError::not_found(
            "Záznam benchmarku nebyl nalezen.",
            target.display().to_string(),
        ));
    }
    fs::remove_file(&target)
        .map_err(|err| AppError::io("Nepodařilo se smazat záznam benchmarku.", err))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn rejects_invalid_or_oversized_benchmark_json() {
        let dir = tempdir().expect("tempdir");
        let bad = dir.path().join("bad.json");
        fs::write(&bad, "{not json").expect("write");
        assert!(read_benchmark_json(&bad).is_err());

        let arr = dir.path().join("arr.json");
        fs::write(&arr, "[1, 2, 3]").expect("write");
        assert!(read_benchmark_json(&arr).is_err());

        let ok = dir.path().join("ok.json");
        fs::write(&ok, r#"{"avgFps": 120.5, "p95Ms": 9.8}"#).expect("write");
        let parsed = read_benchmark_json(&ok).expect("ok");
        assert_eq!(parsed["avgFps"], 120.5);
    }
}
