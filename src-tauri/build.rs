use std::error::Error;

const MACOS_CONFIG: &str = "tauri.macos.conf.json";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={MACOS_CONFIG}");
    println!("cargo:rustc-env=TIDELAND_EDITION_VERSION={}", edition_version()?);
    tauri_build::build();
    Ok(())
}

/// The macOS edition has its own version number, the other targets use the package version.
fn edition_version() -> Result<String, Box<dyn Error>> {
    if std::env::var("CARGO_CFG_TARGET_OS")? != "macos" {
        return Ok(std::env::var("CARGO_PKG_VERSION")?);
    }
    let config: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(MACOS_CONFIG)?)?;
    let version = config["version"]
        .as_str()
        .ok_or("tauri.macos.conf.json has no version")?;
    Ok(version.to_string())
}
