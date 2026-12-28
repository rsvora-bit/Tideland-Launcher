# Tideland Launcher v0.1.0

Desktopový launcher a testovací nástroj pro hru **Tideland** (`rsvora-bit/Tideland`) postavený na **Tauri 2 (Rust)**, **React**, **TypeScript** a **Vite**.

> **Poznámka k verzi:** Etapa 1 cílí na **Windows 10/11**. Podpora **macOS** (Apple Silicon i Intel) je připravena v architektuře pro Etapu 2 — viz [docs/ROADMAP.md](docs/ROADMAP.md).

## Proč launcher hru nevkládá do vlastního okna

WebGL2 hry náročné na GPU (kompilace shaderů, Pointer Lock, vysoké FPS pro benchmarky) se v desktopových WebView někdy chovají jinak než v běžném prohlížeči. Tideland Launcher proto:

1. Spravuje lokální dev repozitář i importované/stažené buildy hry.
2. Spouští rychlý paralelní HTTP server (`axum` + `tokio`) výhradně na `127.0.0.1:<port>`.
3. Otevírá hru v systémovém **Google Chrome** (nebo **Microsoft Edge**) v bezrámečkovém režimu `--app=http://127.0.0.1:<port>/`.

## Požadavky (Windows)

- **Windows 10 / 11 (x64)**
- **WebView2 Runtime** (součást Windows 11, případně Microsoft Evergreen WebView2)
- **Google Chrome** nebo **Microsoft Edge** (případně vlastní cesta k prohlížeči v Nastavení)
- Pro sestavení ze zdrojových kódů:
  - **Node.js 20+** a **npm**
  - **Rust** (`rustc`, `cargo`, toolchain `x86_64-pc-windows-msvc`)
  - **Visual Studio Build Tools / Visual Studio C++** (MSVC linker + Windows SDK)
- Pro režim **Dev build** hry Tideland: lokální klon repozitáře `Tideland` a nainstalovaný Node.js/npm.

## Vývoj a sestavení ze zdrojových kódů

```powershell
# Instalace JS závislostí
npm.cmd install

# Kontrola TypeScriptu a build frontendu
npx tsc --noEmit
npm.cmd run build

# Spuštění jednotkových testů Rust backendu
cargo test --manifest-path src-tauri/Cargo.toml

# Vývojové spuštění launcheru (Tauri dev)
npx tauri dev

# Produkční instalátor (.exe / NSIS / MSI)
npx tauri build
```

Výstupní instalátory po `npx tauri build` najdeš v `src-tauri/target/release/bundle/`.

## Funkce v Etapě 1 (v0.1.0)

- **Hlavní obrazovka:** přehled aktivního kanálu (Dev build vs. nainstalované verze), kontrola commitu a data buildu, náhled pozadí `coast.webp` (pokud ho aktivní build obsahuje), bezpečně renderovaný přehled **Novinky** z `CHANGELOG.md` nebo release notes.
- **Knihovna verzí:**
  - import lokálního `.zip` buildu (s ochranou proti *zip-slip*, limitem velikosti/počtu souborů a ověřením `index.html`),
  - přehled verzí z **GitHub Releases** (`rsvora-bit/Tideland`) se stahováním `.zip` assetů s průběhem a srozumitelným stavem u releasů bez `dist.zip`,
  - aktivace a bezpečné mazání (chráněné proti smazání verze běžící na serveru).
- **Savy & Zálohy:**
  - správa `.json` záloh v `%LOCALAPPDATA%\TidelandLauncher\save-backups\`,
  - bezpečné načtení metadat savu (`seed`, `version`, `worldRevision`, datum uložení),
  - pomocník pro rychlý export savu z veřejné verze v0.20 z konzole prohlížeče (`localStorage`), bez nebezpečného sahání na zamčenou LevelDB databázi Chromu.
- **Nastavení:**
  - konfigurace portu (výchozí `4173`, bez tichého přepínání na jiný port kvůli vazbě `localStorage` na port),
  - volba prohlížeče (`Auto`, `Chrome`, `Edge`, `Vlastní .exe`),
  - režim profilu (**Systémový Chrome** sdílející savy pro daný port vs. **Oddělený profil** v `%LOCALAPPDATA%\TidelandLauncher\browser-profiles\isolated`),
  - testovací přepínač `--disable-frame-rate-limit` pro GPU benchmarky,
  - výběr složky dev repozitáře `Tideland` + spuštění `npm.cmd run build` se živými logy a možností zrušení,
  - automatické ukončení HTTP serveru při zavření launcheru.
- **Spodní Action Dock & Logy:** trvale dostupné ovládání spuštění hry (`HRÁT` / `SESTAVIT` / `ZASTAVIT SERVER`), přepínač profilu/portu a vysouvací panel logů (`LogDrawer`).

## Známá omezení v0.1.0

- **macOS (Etapa 2):** launcher je v Etapě 1 implementován pouze pro Windows; macOS větev v `platform.rs` je připravená jako rozhraní a vrací informaci o plánované Etapě 2.
- **GitHub Releases bez `dist.zip`:** pokud konkrétní release v `rsvora-bit/Tideland` nemá přiložený binární `.zip` balík (obsahuje pouze zdrojové kódy), zobrazí se stav *„Zatím bez připraveného dist.zip balíku“* a build je potřeba buď sestavit přes Dev režim, nebo naimportovat lokální `.zip`.
- **Nepodepsaná binárka:** lokálně sestavené `.exe` a instalátor nemají komerční podpis kódu (*Code Signing*), Windows SmartScreen může při prvním spuštění zobrazit upozornění.
- **Flag `--disable-frame-rate-limit`:** pokud už na pozadí běží jiná instance Chromu bez odděleného profilu, Chrome může tento přepínač při otevření nového okna ignorovat. Pro spolehlivý neomezený FPS benchmark použij **Oddělený profil** nebo nejprve zavři všechna okna Chromu.
