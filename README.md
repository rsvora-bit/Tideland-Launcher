# Tideland Launcher

Desktopový launcher a testovací nástroj pro hru **[Tideland](https://github.com/rsvora-bit/Tideland)** postavený na **Tauri 2 (Rust)**, **React**, **TypeScript** a **Vite**.

| Edice | Systém | Stažení |
| --- | --- | --- |
| Windows v0.8.0 | Windows 10/11 (x64) | [Stáhnout EXE](https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.8.0/Tideland.Launcher_0.8.0_x64-setup.exe) |
| macOS v0.8.0 | macOS 11 a novější (Apple Silicon i Intel) | [Stáhnout DMG](https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.8.0/Tideland.Launcher_0.8.0_universal.dmg) |

Obě edice vznikají ze stejného kódu. Používáním launcheru souhlasíš s [podmínkami použití (`TERMS.md`)](TERMS.md).

## Stažení

- **[Windows – EXE](https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.8.0/Tideland.Launcher_0.8.0_x64-setup.exe)**
- **[macOS – univerzální DMG](https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.8.0/Tideland.Launcher_0.8.0_universal.dmg)**

Vydání v0.8.0 obsahuje také technické soubory pro podepsané aktualizace a kontrolu integrity. Bez nich by nefungovala automatická aktualizace, proto ve vydání zůstávají. Pro běžnou instalaci stačí jeden z výše uvedených souborů. Viz [GitHub Releases](https://github.com/rsvora-bit/Tideland-Launcher/releases/tag/v0.8.0).

### Windows

Spusť EXE instalátor. Mluví česky nebo anglicky.

**SmartScreen a antivirus:** instalátor nemá placený certifikát vydavatele, proto ho Windows ani antiviry neznají.

- SmartScreen může napsat „Systém Windows ochránil váš počítač“. Pokračuje se přes **Další informace → Přesto spustit**.
- Avast a další antiviry mohou nový nepodepsaný program podržet, spustit v izolovaném prostředí nebo dát do karantény. Může jít o falešný poplach, launcher to ale zvenku nedokáže zaručit.
- Než cokoli povolíš, ověř, že máš soubor z tohoto repozitáře a že souhlasí jeho kontrolní součet. Antivirus kvůli launcheru nevypínej. Když součet nesouhlasí, soubor smaž.

Příkaz pro PowerShell, stažený instalátor musí být ve složce Stažené soubory. Správný soubor odpoví `OK`:

```powershell
$s = curl.exe -fsSL "https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.8.0/Tideland.Launcher_0.8.0_x64-setup.exe.sha256"; if (!$s) { 'SOUCET NELZE STAHNOUT' } elseif ((Get-FileHash "$HOME\Downloads\Tideland.Launcher_0.8.0_x64-setup.exe" -Algorithm SHA256).Hash -eq ($s -split '\s+')[0]) { 'OK' } else { 'NESOUHLASI' }
```

Od verze 0.8.0 stačí v launcheru stisknout **Ověřit SHA-256** a vybrat stažený instalátor. Součet potvrdí, že se soubor při stažení nepoškodil a je shodný s vydáním. Certifikát vydavatele nenahrazuje.

### macOS

Otevři DMG a přetáhni **Tideland Launcher** do složky **Aplikace**. Aplikace není notarizovaná u Applu, proto ji Gatekeeper při prvním spuštění zastaví. Povolíš ji v **Nastavení systému → Soukromí a zabezpečení → Přesto otevřít**. Gatekeeper celý nevypínej.

Kontrolní součet ověříš v Terminálu:

```bash
cd ~/Downloads && curl -fsSL "https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.8.0/Tideland.Launcher_0.8.0_universal.dmg.sha256" | shasum -a 256 -c -
```

### Git a Node.js

[Tideland v0.21.0](https://github.com/rsvora-bit/Tideland/releases/tag/v0.21.0) obsahuje `dist.zip` a `dist.zip.sha256`. Launcher může vydanou distribuci stáhnout přímo. Pro stažení vývojových větví, které se připravují přímo v počítači, potřebuješ **Git** a **Node.js 20 nebo novější**.

| | Windows | macOS |
| --- | --- | --- |
| Git | [git-scm.com](https://git-scm.com/) | v Terminálu `xcode-select --install` |
| Node.js 20+ | [nodejs.org](https://nodejs.org/) | [nodejs.org](https://nodejs.org/), Homebrew, nvm, fnm, Volta, asdf nebo mise |

## Bezpečnost aktualizací

Stažení hry ověřuje SHA-256 z GitHub Releases, pokud jej release poskytuje. ZIP se před instalací kontroluje proti nebezpečným cestám a limitům velikosti. Aktualizace stejné vývojové větve zachová ID spravovaného slotu a nastaví novou verzi i datum commitu. Připnuté verze se nepřepisují. Pokud je zapnuté **Ponechat jen nejnovější build větve**, po úspěšné aktualizaci a po zastavení hry se odstraní starší nepřipnuté buildy téže větve. Aktivní server a aktuálně vybraná verze zůstávají zachované. Před prvním úklidem launcher ukáže seznam buildů s velikostí a zeptá se. Do potvrzení se nová verze instaluje vedle staré. Když je tato volba vypnutá, starší buildy zůstávají v knihovně.

Kontrola vydání samotného launcheru používá podepsaný Tauri Updater, je omezena na jednu za 12 hodin a ručně ji lze spustit v nastavení. Instalace ověřuje podpis balíčku podle veřejného klíče v konfiguraci. Balíčky se sestavují ručně a vydání se nejprve vytvoří jako draft. Soukromý klíč je dostupný jen přes schvalované GitHub Actions prostředí `launcher-release`. Podrobný postup, záloha klíče a omezení Windows MSI/macOS instalace popisuje [dokumentace podepsaného updateru](docs/signed-updater.md).

## ZIP assety hry

Pro běžné instalace musí CI repozitáře Tideland připojit ke každému stabilnímu vydání archiv webové distribuce jako `.zip` asset a jeho SHA-256 uvést v GitHub asset digestu. Soubor .sha256 slouží k ruční kontrole. Launcher umí stahovat vývojové větve jako lokální build, ale tuto cestu ponechává v režimu pro vývojáře.

## Ukázky rozhraní

Snímky jsou z Windows edice `v0.5.2`. Na macOS je rozhraní stejné.

| Hlavní obrazovka | Průvodce prvním spuštěním |
| :---: | :---: |
| [![Hlavní obrazovka s kanály Main, Dev a Starší verze](./docs/screenshots/home-ready.png)](./docs/screenshots/home-ready.png) | [![Průvodce prvním spuštěním s podmínkami použití](./docs/screenshots/first-run-wizard.png)](./docs/screenshots/first-run-wizard.png) |
| Výběr kanálu Main / Dev / Starší verze a changelog | Souhlas s podmínkami, pak složka pro data a režim |
| **Knihovna verzí** | **Úložiště** |
| [![Knihovna verzí s větvemi, buildy a GitHub Releases](./docs/screenshots/versions-library.png)](./docs/screenshots/versions-library.png) | [![Úložiště s odznaky a porovnáním Slot Diff](./docs/screenshots/storage-view.png)](./docs/screenshots/storage-view.png) |
| Větve, nainstalované buildy a GitHub Releases | Odznaky Nejnovější / Aktivní / Připnuto a Slot Diff |

## Proč launcher hru nevkládá do vlastního okna

WebGL2 hry náročné na GPU (kompilace shaderů, Pointer Lock, vysoké FPS pro benchmarky) se v desktopových WebView někdy chovají jinak než v běžném prohlížeči. Tideland Launcher proto:

1. Spravuje interní buildy větví (`main` / `dev/*`), lokální dev repozitář i importované `.zip` / GitHub Releases balíky.
2. Spouští rychlý paralelní HTTP server (`axum` + `tokio`) výhradně na `127.0.0.1:<port>` s `ETag` / `If-None-Match` (`304`) revalidací assetů, aby při přepínání verzí nikdy nezůstávaly staré `.glb` / `.webp` modely v cache prohlížeče.
3. Otevírá hru v prohlížeči **Google Chrome** nebo **Microsoft Edge** (na macOS také **Brave**) v samostatném okně `--app=http://127.0.0.1:<port>/`.

## Funkce

- **Stahování s měřenou rychlostí:** procenta, stažený objem, skutečné MB/s za poslední tři sekundy a zbývající čas. Neznámé údaje launcher vynechá, nic neodhaduje naslepo.
- **Hra už v počítači:** launcher najde rozbalenou hru i archivy `.zip`, které v počítači máš, a rozbalenou spustí přímo z její složky.
- **HRÁT jen s připravenou hrou:** tlačítko se rozsvítí, jen když vybraná verze opravdu existuje, a vedle něj je napsáno, co se spustí. Když vybraná verze chybí, launcher nespustí jinou. Lokální vývojový build vyžaduje režim pro vývojáře.
- **Jasný Update Flow & 4fázový progress s ETA:** krok `1/4 → 4/4`, odhad zbývajícího času, automatická aktivace nově stažené větve.
- **Záložka Úložiště & Integrita:** rozpis místa v MB/GB, volné místo na disku, `manifest.json` (SHA-256), ověření souborů, reinstalace, odinstalace a čištění `git-cache`.
- **Knihovna verzí & Profily:** pojmenované izolované profily prohlížeče, vlastní port a profil na slot, vlastní názvy, poznámky, vyhledávání, filtry a sledování herního času.
- **Benchmarky (A/B + historie):** porovnání dvou JSON exportů výkonu, ukládání běhů, graf vývoje FPS a spuštění hry k měření v odděleném profilu.
- **Integrace do systému:** jediná běžící instance, ikona v oznamovací oblasti nebo řádku nabídek, notifikace, zástupce na plochu, export/import konfigurace a klávesové zkratky (`Ctrl+L`, `F5`, `Ctrl+Enter`; na macOS `⌘L` a `⌘Enter`).
- **Automatická ochrana portu & `Host` validace:** lokální server běží uvnitř procesu launcheru, při zavření vždy okamžitě uvolní port, přijímá pouze lokální `Host` hlavičku (`127.0.0.1:<port>` / `localhost:<port>`) a míchá ID aktivní verze do `ETag`.
- **Odolné git a síťové operace:** skryté spouštění příkazů bez interaktivní výzvy (`GIT_TERMINAL_PROMPT=0`), pevné timeouty i lossy UTF-8 čtení logů buildu.
- **Multi-branch buildy v interní `git-cache/`:** stahování a čisté sestavení větví `main` i `dev/*` ve vlastní [datové složce](#kde-jsou-data), bez jakéhokoli zásahu do tvého pracovního repozitáře `Tideland`.
- **Jednoklikové Aktualizovat & porovnání commitů:** porovnání sledovaných větví s nainstalovanými sloty, zobrazení nových commitů (`+N`), volitelný stav GitHub CI checků a tichá kontrola nových vydání `Tideland-Launcher`.
- **Více verzí vedle sebe, připnutí (`pinned`) a čištění:** rychlé přepínání slotů na Hlavní obrazovce, ochrana proti nekompatibilním savům (volitelně **Oddělený port kanálů** `main` vs. `dev`) a úklid nepřipnutých buildů.
- **Changelog 2.0:** bezpečný strukturovaný parser (`Přidáno`, `Opravy`, `Změny`, `Výkon`), inline čipy kódu, bezpečné odkazy na `rsvora-bit/Tideland`, přepínání mezi `Changelog`, `Release notes` a `Nové commity`, plus rozšířené zobrazení.
- **Režim pro kamaráda & Export diagnostiky:** zjednodušené rozhraní bez vývojářských přepínačů + export sanitizovaného diagnostického reportu (`.json` bez osobních cest).
- **Benchmark volby prohlížeče:** samostatné přepínače `--disable-frame-rate-limit`, `--disable-gpu-vsync` a volba rozlišení okna (`1280×720`, `1600×900`, `1920×1080`, `Maximalizované`).
- **Knihovna verzí & Savy:** import lokálních `.zip` archivů (s ochranou proti *zip-slip*), GitHub Releases náhled, správa `.json` záloh savů a pomocník exportu pro v0.20 (s poznámkou o vestavěném Export/Import `.json` ve hře od v0.21+).

## Kde jsou data

| Systém | Výchozí složka |
| --- | --- |
| Windows | `%LOCALAPPDATA%\TidelandLauncher` |
| macOS | `~/Library/Application Support/TidelandLauncher` |

Program se instaluje jinam (`%LOCALAPPDATA%\Tideland Launcher`), takže aktualizace přepíše jen jeho soubory. Verze hry, zálohy savů, profily prohlížeče a nastavení zůstanou.

Jinou složku si můžeš vybrat v průvodci prvním spuštěním. Kořen disku ani systémové složky launcher nepovolí. Když vlastní složka není dostupná, použije se výchozí a v logu je varování.

## Prohlížeče

| Prohlížeč | Windows | macOS | Vlastní okno `--app` a oddělený profil |
| --- | :---: | :---: | :---: |
| Google Chrome, Microsoft Edge | ano | ano | ano |
| Brave | jako vlastní `.exe` | ano | ano |
| Arc, Safari | ne | ano | ne, hra se otevře v běžném okně |
| Vlastní | `.exe` | `.app` | jen prohlížeče postavené na Chromiu |

Volba **Auto** bere první nalezený: Chrome, Edge a na macOS dále Brave, Arc, Safari a výchozí prohlížeč. Okna s odděleným profilem se na macOS zavřou spolu s launcherem. Prohlížeče s tvým běžným profilem launcher nezavírá.

## Příkazová řádka

| Přepínač | Co dělá |
| --- | --- |
| `--launch=version:<id>` nebo `--launch=dev` | vybere build a spustí hru |
| `--preset=<id>` | použije uloženou předvolbu |
| `--serve-only` | spustí jen server a vypíše JSON s portem, adresou a PID |

Na macOS je program uvnitř aplikace:

```bash
"/Applications/Tideland Launcher.app/Contents/MacOS/tideland-launcher" --serve-only --launch=version:<id>
```

Návratové kódy pro `--serve-only`: `10` obsazený port (ve Windows `v0.5.2` ještě `1`), `11` nesouhlasí kontrolní součet, `12` selhal build, `2` neplatný vstup, `1` jiná chyba.

## Požadavky

- **Windows 10/11 (x64)** s WebView2 Runtime (součást Windows 11), nebo **macOS 11 a novější**
- podporovaný [prohlížeč](#prohlížeče)
- [Git a Node.js 20+](#git-a-nodejs) pro sestavování větví

## Vývoj a sestavení ze zdrojových kódů

Potřebuješ Node.js 20+ a Rust. Na Windows navíc MSVC Build Tools a Windows SDK, na macOS Xcode Command Line Tools.

### Windows

```powershell
npm.cmd ci
npx tsc --noEmit
cargo test --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri build
```

Instalátory najdeš v `src-tauri/target/release/bundle/`. Jejich obrázky kreslí `scripts/generate-installer-art.mjs` při každém sestavení.

### macOS

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm ci
npx tsc --noEmit
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri:build:mac
```

`.app` a `.dmg` pro Apple Silicon i Intel najdeš v `src-tauri/target/universal-apple-darwin/release/bundle/`. Hotovou aplikaci ověří `scripts/macos-smoke-test.sh`. Stejný postup spouští workflow [`macos-build.yml`](.github/workflows/macos-build.yml).

Windows i macOS mají společnou verzi. Určují ji `package.json`, `src-tauri/Cargo.toml` a `src-tauri/tauri.conf.json`, všechny tři musí být stejné.

### Kontroly v GitHub Actions

Pull request spouští rychlé kontroly na Windows x64 a macOS Intel. Používají cache Node.js a Rustu a ověřují TypeScript, Node testy, frontend a Rust testy se zakázanými warningy. Plné Windows instalátory a univerzální macOS DMG se sestavují ručně přes `workflow_dispatch` až při finálním ověření. macOS balíček navíc projde zátěžovým testem portů a smoke testem na Intel i Apple Silicon. Tím se při každém commitu nespouštějí dva stejné Windows instalátory.

## Známá omezení

- **Podpis:** instalátory pro Windows nejsou podepsané, aplikace pro macOS má jen ad-hoc podpis bez notarizace.
- **Arc a Safari:** neumí `--app`, oddělený profil ani benchmark přepínače. Savy zůstávají v profilu prohlížeče.
- **Benchmark přepínače:** pokud už běží Chrome bez odděleného profilu, může `--disable-frame-rate-limit`, `--disable-gpu-vsync` a `--window-size` ignorovat.

Další plány jsou v [docs/ROADMAP.md](docs/ROADMAP.md).
