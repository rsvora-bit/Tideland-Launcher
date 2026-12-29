# Tideland Launcher v0.5.2

> **Edice:** Windows 10/11 (`v0.5.2`) · Plánovaná **macOS `v1.0`** edice (arm64/Intel `.dmg`) vychází ze stejného základu `src/` a platformní vrstvy `src-tauri/src/platform.rs`. · [Podmínky použití (`TERMS.md`)](TERMS.md)

Desktopový launcher a testovací nástroj pro hru **Tideland** (`rsvora-bit/Tideland`) postavený na **Tauri 2 (Rust)**, **React**, **TypeScript** a **Vite**.

## Stažení (Windows)

**[Stáhnout nejnovější verzi](https://github.com/rsvora-bit/Tideland-Launcher/releases/latest)** pro Windows 10/11 (x64):

- **`-setup.exe`** (doporučeno): běžný instalátor.
- **`.msi`**: balíček pro Windows Installer.

Ke každému souboru je na stránce vydání i kontrolní součet `.sha256`. Stažený soubor ověříš v PowerShellu a výsledek porovnáš s obsahem `.sha256`:

```powershell
Get-FileHash -Algorithm SHA256 .\Tideland.Launcher_0.5.2_x64-setup.exe
```

Instalátory nejsou digitálně podepsané, takže se může ozvat Windows SmartScreen. Používáním launcheru souhlasíš s [podmínkami použití (`TERMS.md`)](TERMS.md).

## Ukázky rozhraní

Snímky jsou z verze `v0.5.2`.

| Hlavní obrazovka | Průvodce prvním spuštěním |
| :---: | :---: |
| [![Hlavní obrazovka s kanály Main, Dev a Starší verze](./docs/screenshots/home-ready.png)](./docs/screenshots/home-ready.png) | [![Průvodce prvním spuštěním s podmínkami použití](./docs/screenshots/first-run-wizard.png)](./docs/screenshots/first-run-wizard.png) |
| Výběr kanálu Main / Dev / Starší verze a changelog | Souhlas s podmínkami, pak složka pro data a režim |
| **Knihovna verzí** | **Úložiště** |
| [![Knihovna verzí s větvemi, buildy a GitHub Releases](./docs/screenshots/versions-library.png)](./docs/screenshots/versions-library.png) | [![Úložiště s odznaky a porovnáním Slot Diff](./docs/screenshots/storage-view.png)](./docs/screenshots/storage-view.png) |
| Větve, nainstalované buildy a GitHub Releases | Odznaky Nejnovější / Aktivní / Připnuto a Slot Diff |

> **Poznámka k verzi:** Etapa 1 cílí na **Windows 10/11**. Podpora **macOS** (Apple Silicon i Intel) je připravena v architektuře pro Etapu 2 — viz [docs/ROADMAP.md](docs/ROADMAP.md).

## Proč launcher hru nevkládá do vlastního okna

WebGL2 hry náročné na GPU (kompilace shaderů, Pointer Lock, vysoké FPS pro benchmarky) se v desktopových WebView někdy chovají jinak než v běžném prohlížeči. Tideland Launcher proto:

1. Spravuje interní buildy větví (`main` / `dev/*`), lokální dev repozitář i importované `.zip` / GitHub Releases balíky.
2. Spouští rychlý paralelní HTTP server (`axum` + `tokio`) výhradně na `127.0.0.1:<port>` s `ETag` / `If-None-Match` (`304`) revalidací assetů, aby při přepínání verzí nikdy nezůstávaly staré `.glb` / `.webp` modely v cache prohlížeče.
3. Otevírá hru v systémovém **Google Chrome** (nebo **Microsoft Edge**) v bezrámečkovém režimu `--app=http://127.0.0.1:<port>/`.

## Funkce v0.3.0

- **Jasný Update Flow & 4fázový progress s ETA:** krok `1/4 → 4/4`, odhad zbývajícího času, automatická aktivace nově sestaveného slotu.
- **Záložka Úložiště & Integrita:** rozpis místa v MB/GB, volné místo na disku, `manifest.json` (SHA-256), ověření souborů, reinstalace, odinstalace a čištění `git-cache`.
- **Knihovna verzí & Profily:** pojmenované izolované profily prohlížeče, vlastní port a profil na slot, vlastní názvy, poznámky, vyhledávání, filtry a sledování herního času.
- **Benchmarky (A/B + historie):** porovnání dvou JSON exportů výkonu, ukládání běhů a SVG trendový graf FPS.
- **Desktop Polish:** Single Instance (`--launch=...`), System Tray, systémové notifikace, zástupce na plochu, export/import konfigurace a klávesové zkratky (`Ctrl+L`, `F5`, `Ctrl+Enter`).

- **Automatická ochrana portu & `Host` validace:** lokální server běží uvnitř procesu launcheru, při zavření vždy okamžitě uvolní port, přijímá pouze lokální `Host` hlavičku (`127.0.0.1:<port>` / `localhost:<port>`) a míchá ID aktivní verze do `ETag`.
- **Odolné git a síťové operace:** skryté spouštění příkazů bez interaktivní výzvy (`GIT_TERMINAL_PROMPT=0`), pevné timeouty i lossy UTF-8 čtení logů buildu.

- **Multi-branch buildy v interní `git-cache/`:** stahování a čisté sestavení větví `main` i `dev/*` ve vlastní složce `%LOCALAPPDATA%\TidelandLauncher\git-cache\`, bez jakéhokoli zásahu do tvého pracovního repozitáře `Tideland`.
- **Jednoklikové Aktualizovat & porovnání commitů:** porovnání sledovaných větví s nainstalovanými sloty, zobrazení nových commitů (`+N`), volitelný stav GitHub CI checků a tichá kontrola nových vydání `Tideland-Launcher`.
- **Více verzí vedle sebe, připnutí (`pinned`) a čištění:** rychlé přepínání slotů na Hlavní obrazovce, ochrana proti nekompatibilním savům (volitelně **Oddělený port kanálů** `main` vs. `dev`) a úklid nepřipnutých buildů.
- **Changelog 2.0:** bezpečný strukturovaný parser (`Přidáno`, `Opravy`, `Změny`, `Výkon`), inline čipy kódu, bezpečné odkazy na `rsvora-bit/Tideland`, přepínání mezi `Changelog`, `Release notes` a `Nové commity`, plus rozšířené zobrazení.
- **Režim pro kamaráda & Export diagnostiky:** zjednodušené rozhraní bez vývojářských přepínačů + export sanitizovaného diagnostického reportu (`.json` bez osobních cest).
- **Benchmark volby prohlížeče:** samostatné přepínače `--disable-frame-rate-limit`, `--disable-gpu-vsync` a volba rozlišení okna (`1280×720`, `1600×900`, `1920×1080`, `Maximalizované`).
- **Knihovna verzí & Savy:** import lokálních `.zip` archivů (s ochranou proti *zip-slip*), GitHub Releases náhled, správa `.json` záloh savů a pomocník exportu pro v0.20 (s poznámkou o vestavěném Export/Import `.json` ve hře od v0.21+).

## Požadavky (Windows)

- **Windows 10 / 11 (x64)**
- **WebView2 Runtime** (součást Windows 11, případně Microsoft Evergreen WebView2)
- **Google Chrome** nebo **Microsoft Edge** (případně vlastní `.exe` v Nastavení)
- **Git** a **Node.js 20+** (pro lokální buildy větví nebo dev repozitáře)
- Pro sestavení launcheru ze zdrojových kódů: Node.js, Rust (`x86_64-pc-windows-msvc`), MSVC Build Tools a Windows SDK.

## Vývoj a sestavení ze zdrojových kódů

```powershell
npm.cmd install
npx tsc --noEmit
npm.cmd run build
cargo test --manifest-path src-tauri/Cargo.toml
npx tauri build
```

Výstupní instalátory po `npx tauri build` najdeš v `src-tauri/target/release/bundle/`.

## Známá omezení

- **macOS (Etapa 2):** rozhraní v `platform.rs` je připraveno, vlastní macOS build a `.dmg` jsou plánovány v Etapě 2 ([docs/ROADMAP.md](docs/ROADMAP.md)).
- **Nepodepsaná binárka:** lokálně sestavené `.exe` a instalátory nemají komerční podpis kódu (*Code Signing*).
- **Benchmark flagy Chromu:** pokud už běží jiná instance Chromu bez odděleného profilu, Chrome může přepínače `--disable-frame-rate-limit` / `--disable-gpu-vsync` / `--window-size` ignorovat.
