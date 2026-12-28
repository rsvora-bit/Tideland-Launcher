# Plán dalšího vývoje — Etapa 2 (macOS)

Tato dokumentace popisuje připravené kroky pro portaci **Tideland Launcheru** na **macOS** bez nutnosti přepisovat jádro aplikace.

## Co je již připraveno z Etapy 1

- Oddělená vrstva OS v `src-tauri/src/platform.rs` obsahující `#[cfg(target_os = "macos")]` rozhraní.
- Čistý Rust HTTP server (`axum` + `tokio`), správa verzí, bezpečný unzip, zálohy savů i GitHub Releases klient jsou multiplatformní.
- Spouštění prohlížeče v `browser.rs` odděluje volbu argumentů (`--app=...`, `--user-data-dir=...`, `--disable-frame-rate-limit`) od detekce binárky OS.

## Úkoly pro Etapu 2 (macOS arm64 / Intel)

1. **Detekce a spouštění prohlížečů v `platform.rs` a `browser.rs`:**
   - Google Chrome: `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`
   - Microsoft Edge: `/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge`
   - Fallback poznámka pro Safari (Safari nepodporuje `--app` bez wrapperu; doporučený prohlížeč zůstane Chrome/Edge).
   - Volba pro GPU benchmarky na macOS: vedle `--disable-frame-rate-limit` ověřit i chování přepínače `--disable-gpu-vsync` u macOS Chromia (DisplayLink / ProMotion limity).
2. **Správce souborů a ukládání dat:**
   - `open_in_file_manager`: implementace přes `open <cesta>` (Finder).
   - Datový adresář launcheru: `~/Library/Application Support/cz.tideland.launcher/` (vhodné zvážit crate `dirs::data_local_dir()` místo ručního čtení proměnných prostředí napříč OS).
3. **Dev build (`dev_mode.rs`):**
   - Spouštění `npm` místo `npm.cmd` (bez Windows `CREATE_NO_WINDOW`).
   - Správné ukončení stromu procesů při zrušení buildu (`killpg` / signál procesu na macOS).
4. **Distribuce, DMG a Gatekeeper:**
   - Sestavení univerzálního balíku (`aarch64-apple-darwin` + `x86_64-apple-darwin`) přes `npx tauri build --target universal-apple-darwin`.
   - Vlastní ikona `.icns` a pozadí `.dmg` instalátoru.
   - Poznámka pro uživatele k Apple Gatekeeperu u nepodepsaného `.app` / `.dmg` (případně podpis přes Developer ID + `notarytool` v budoucnu).
