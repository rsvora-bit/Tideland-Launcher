# Launcher audit

### package.json
```
{
  "name": "tideland-launcher",
  "private": true,
  "version": "0.6.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc --noEmit && vite build",
    "preview": "vite preview",
    "tauri": "tauri",
    "clean:debug": "powershell -NoProfile -Command \"if (Test-Path 'src-tauri\\target\\debug') { Remove-Item -Recurse -Force 'src-tauri\\target\\debug' }\"",
    "tauri:build:mac": "tauri build --target universal-apple-darwin",
    "tauri:build:clean": "npx tauri build && npm run clean:debug"
  },
  "dependencies": {
    "@fontsource/barlow-condensed": "^6.0.1",
    "@fontsource/inter": "^6.0.1",
    "@fontsource/jetbrains-mono": "^6.0.1",
    "@tauri-apps/api": "^2.9.0",
    "@tauri-apps/plugin-dialog": "^2.7.0",
    "@tauri-apps/plugin-opener": "^2.5.3",
    "react": "^19.2.0",
    "react-dom": "^19.2.0"
  },
  "devDependencies": {
    "@tauri-apps/cli": "^2.10.1",
    "@types/react": "^19.2.0",
    "@types/react-dom": "^19.2.0",
    "@vitejs/plugin-react": "^5.1.0",
    "typescript": "^5.8.0",
    "vite": "^7.3.0"
  }
}

```

### tsconfig.json
```
{
  "compilerOptions": {
    "target": "ES2022",
    "useDefineForClassFields": true,
    "lib": ["ES2022", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "skipLibCheck": true,
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "resolveJsonModule": true,
    "isolatedModules": true,
    "noEmit": true,
    "jsx": "react-jsx",
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true,
    "noUncheckedIndexedAccess": true
  },
  "include": ["src"]
}

```

### README.md
```
# Tideland Launcher

DesktopovĂ˝ launcher a testovacĂ­ nĂˇstroj pro hru **[Tideland](https://github.com/rsvora-bit/Tideland)** postavenĂ˝ na **Tauri 2 (Rust)**, **React**, **TypeScript** a **Vite**.

| Edice | SystĂ©m | BalĂ­ÄŤky | Stav |
| --- | --- | --- | --- |
| **Windows `v0.6.0`** | Windows 10/11 (x64) | `.exe`, `.msi` | vĂ˝vojovĂˇ vÄ›tev, nevydĂˇno (poslednĂ­ veĹ™ejnĂˇ verze je [v0.5.2](https://github.com/rsvora-bit/Tideland-Launcher/releases/tag/v0.5.2)) |
| **macOS `v0.6.0`** | macOS 11 a novÄ›jĹˇĂ­ (Apple Silicon i Intel) | `.dmg`, `.app` | vĂ˝vojovĂˇ vÄ›tev, nevydĂˇno (prvnĂ­ vydĂˇnĂ­ pro macOS) |

ObÄ› edice vznikajĂ­ ze stejnĂ©ho kĂłdu. PouĹľĂ­vĂˇnĂ­m launcheru souhlasĂ­Ĺˇ s [podmĂ­nkami pouĹľitĂ­ (`TERMS.md`)](TERMS.md).

## StaĹľenĂ­

VĹˇechny balĂ­ÄŤky jsou na strĂˇnce [GitHub Releases](https://github.com/rsvora-bit/Tideland-Launcher/releases). Ke kaĹľdĂ©mu patĹ™Ă­ soubor `.sha256` s kontrolnĂ­m souÄŤtem.

### Windows `v0.5.2`

- **`Tideland.Launcher_0.5.2_x64-setup.exe`** (doporuÄŤeno): bÄ›ĹľnĂ˝ instalĂˇtor.
- **`Tideland.Launcher_0.5.2_x64_en-US.msi`**: balĂ­ÄŤek pro Windows Installer.

KontrolnĂ­ souÄŤet ovÄ›Ĺ™Ă­Ĺˇ v PowerShellu a porovnĂˇĹˇ s obsahem `.sha256`:

```powershell
Get-FileHash -Algorithm SHA256 .\Tideland.Launcher_0.5.2_x64-setup.exe
```

InstalĂˇtory nejsou digitĂˇlnÄ› podepsanĂ©, takĹľe se mĹŻĹľe ozvat Windows SmartScreen.

### macOS `v0.6.0`

BalĂ­ÄŤek `Tideland.Launcher_0.6.0_universal.dmg` se na GitHub Releases objevĂ­ s vydĂˇnĂ­m edice. Do tĂ© doby si aplikaci mĹŻĹľeĹˇ [sestavit ze zdrojovĂ˝ch kĂłdĹŻ](#macos).

1. OvÄ›Ĺ™ kontrolnĂ­ souÄŤet v TerminĂˇlu a porovnej ho s obsahem `.sha256`:

   ```bash
   shasum -a 256 ~/Downloads/Tideland.Launcher_0.6.0_universal.dmg
   ```

2. OtevĹ™i `.dmg` a pĹ™etĂˇhni **Tideland Launcher** do sloĹľky **Aplikace**.
3. Aplikace nenĂ­ notarizovanĂˇ u Applu, proto ji macOS napoprvĂ© zablokuje. Povol ji v **NastavenĂ­ systĂ©mu â†’ SoukromĂ­ a zabezpeÄŤenĂ­ â†’ PĹ™esto otevĹ™Ă­t**.

### Git a Node.js

Pro bÄ›ĹľnĂ© hranĂ­ launcher pouĹľĂ­vĂˇ ZIP asset vydĂˇnĂ­ hry. AktuĂˇlnĂ­ veĹ™ejnĂˇ vydĂˇnĂ­ Tidelandu ale ĹľĂˇdnĂ˝ ZIP asset neobsahujĂ­, takĹľe pĹ™Ă­mĂ© staĹľenĂ­ stabilnĂ­ho buildu zatĂ­m nenĂ­ k dispozici. VĂ˝vojovĂ© vÄ›tve lze sestavit v reĹľimu pro vĂ˝vojĂˇĹ™e pomocĂ­ **Gitu** a **Node.js 20 nebo novÄ›jĹˇĂ­**.

| | Windows | macOS |
| --- | --- | --- |
| Git | [git-scm.com](https://git-scm.com/) | v TerminĂˇlu `xcode-select --install` |
| Node.js 20+ | [nodejs.org](https://nodejs.org/) | [nodejs.org](https://nodejs.org/), Homebrew, nvm, fnm, Volta, asdf nebo mise |

## BezpeÄŤnost aktualizacĂ­

StaĹľenĂ­ hry ovÄ›Ĺ™uje SHA-256 z GitHub Releases, pokud jej release poskytuje. ZIP se pĹ™ed instalacĂ­ kontroluje proti nebezpeÄŤnĂ˝m cestĂˇm a limitĹŻm velikosti. Aktualizace stejnĂ© vĂ˝vojovĂ© vÄ›tve zachovĂˇ ID spravovanĂ©ho slotu a nastavĂ­ novou verzi i datum commitu. PĹ™ipnutĂ© verze se nepĹ™episujĂ­. Pokud je zapnutĂ© **Ponechat jen nejnovÄ›jĹˇĂ­ build vÄ›tve**, po ĂşspÄ›ĹˇnĂ© aktualizaci a po zastavenĂ­ hry se odstranĂ­ starĹˇĂ­ nepĹ™ipnutĂ© buildy tĂ©Ĺľe vÄ›tve. AktivnĂ­ server a aktuĂˇlnÄ› vybranĂˇ verze zĹŻstĂˇvajĂ­ zachovanĂ©. PĹ™ed prvnĂ­m Ăşklidem launcher ukĂˇĹľe seznam buildĹŻ s velikostĂ­ a zeptĂˇ se. Do potvrzenĂ­ se novĂˇ verze instaluje vedle starĂ©. KdyĹľ je tato volba vypnutĂˇ, starĹˇĂ­ buildy zĹŻstĂˇvajĂ­ v knihovnÄ›.

Kontrola vydĂˇnĂ­ samotnĂ©ho launcheru pouĹľĂ­vĂˇ podepsanĂ˝ Tauri Updater, je omezena na jednu za 12 hodin a ruÄŤnÄ› ji lze spustit v nastavenĂ­. Instalace ovÄ›Ĺ™uje podpis balĂ­ÄŤku podle veĹ™ejnĂ©ho klĂ­ÄŤe v konfiguraci. BalĂ­ÄŤky se sestavujĂ­ ruÄŤnÄ› a vydĂˇnĂ­ se nejprve vytvoĹ™Ă­ jako draft. SoukromĂ˝ klĂ­ÄŤ je dostupnĂ˝ jen pĹ™es schvalovanĂ© GitHub Actions prostĹ™edĂ­ `launcher-release`. PodrobnĂ˝ postup, zĂˇloha klĂ­ÄŤe a omezenĂ­ Windows MSI/macOS instalace popisuje [dokumentace podepsanĂ©ho updateru](docs/signed-updater.md).

## ZIP assety hry

Pro bÄ›ĹľnĂ© instalace musĂ­ CI repozitĂˇĹ™e Tideland pĹ™ipojit ke kaĹľdĂ©mu stabilnĂ­mu vydĂˇnĂ­ archiv webovĂ© distribuce jako `.zip` asset a jeho SHA-256 uvĂ©st v GitHub asset digestu nebo pĹ™iloĹľenĂ©m kontrolnĂ­m souÄŤtu. Launcher umĂ­ stahovat vĂ˝vojovĂ© vÄ›tve jako lokĂˇlnĂ­ build, ale tuto cestu ponechĂˇvĂˇ v reĹľimu pro vĂ˝vojĂˇĹ™e.

## UkĂˇzky rozhranĂ­

SnĂ­mky jsou z Windows edice `v0.5.2`. Na macOS je rozhranĂ­ stejnĂ©.

| HlavnĂ­ obrazovka | PrĹŻvodce prvnĂ­m spuĹˇtÄ›nĂ­m |
| :---: | :---: |
| [![HlavnĂ­ obrazovka s kanĂˇly Main, Dev a StarĹˇĂ­ verze](./docs/screenshots/home-ready.png)](./docs/screenshots/home-ready.png) | [![PrĹŻvodce prvnĂ­m spuĹˇtÄ›nĂ­m s podmĂ­nkami pouĹľitĂ­](./docs/screenshots/first-run-wizard.png)](./docs/screenshots/first-run-wizard.png) |
| VĂ˝bÄ›r kanĂˇlu Main / Dev / StarĹˇĂ­ verze a changelog | Souhlas s podmĂ­nkami, pak sloĹľka pro data a reĹľim |
| **Knihovna verzĂ­** | **ĂšloĹľiĹˇtÄ›** |
| [![Knihovna verzĂ­ s vÄ›tvemi, buildy a GitHub Releases](./docs/screenshots/versions-library.png)](./docs/screenshots/versions-library.png) | [![ĂšloĹľiĹˇtÄ› s odznaky a porovnĂˇnĂ­m Slot Diff](./docs/screenshots/storage-view.png)](./docs/screenshots/storage-view.png) |
| VÄ›tve, nainstalovanĂ© buildy a GitHub Releases | Odznaky NejnovÄ›jĹˇĂ­ / AktivnĂ­ / PĹ™ipnuto a Slot Diff |

## ProÄŤ launcher hru nevklĂˇdĂˇ do vlastnĂ­ho okna

WebGL2 hry nĂˇroÄŤnĂ© na GPU (kompilace shaderĹŻ, Pointer Lock, vysokĂ© FPS pro benchmarky) se v desktopovĂ˝ch WebView nÄ›kdy chovajĂ­ jinak neĹľ v bÄ›ĹľnĂ©m prohlĂ­ĹľeÄŤi. Tideland Launcher proto:

1. Spravuje internĂ­ buildy vÄ›tvĂ­ (`main` / `dev/*`), lokĂˇlnĂ­ dev repozitĂˇĹ™ i importovanĂ© `.zip` / GitHub Releases balĂ­ky.
2. SpouĹˇtĂ­ rychlĂ˝ paralelnĂ­ HTTP server (`axum` + `tokio`) vĂ˝hradnÄ› na `127.0.0.1:<port>` s `ETag` / `If-None-Match` (`304`) revalidacĂ­ assetĹŻ, aby pĹ™i pĹ™epĂ­nĂˇnĂ­ verzĂ­ nikdy nezĹŻstĂˇvaly starĂ© `.glb` / `.webp` modely v cache prohlĂ­ĹľeÄŤe.
3. OtevĂ­rĂˇ hru v prohlĂ­ĹľeÄŤi **Google Chrome** nebo **Microsoft Edge** (na macOS takĂ© **Brave**) v samostatnĂ©m oknÄ› `--app=http://127.0.0.1:<port>/`.

## Funkce

- **JasnĂ˝ Update Flow & 4fĂˇzovĂ˝ progress s ETA:** krok `1/4 â†’ 4/4`, odhad zbĂ˝vajĂ­cĂ­ho ÄŤasu, automatickĂˇ aktivace novÄ› sestavenĂ©ho slotu.
- **ZĂˇloĹľka ĂšloĹľiĹˇtÄ› & Integrita:** rozpis mĂ­sta v MB/GB, volnĂ© mĂ­sto na disku, `manifest.json` (SHA-256), ovÄ›Ĺ™enĂ­ souborĹŻ, reinstalace, odinstalace a ÄŤiĹˇtÄ›nĂ­ `git-cache`.
- **Knihovna verzĂ­ & Profily:** pojmenovanĂ© izolovanĂ© profily prohlĂ­ĹľeÄŤe, vlastnĂ­ port a profil na slot, vlastnĂ­ nĂˇzvy, poznĂˇmky, vyhledĂˇvĂˇnĂ­, filtry a sledovĂˇnĂ­ hernĂ­ho ÄŤasu.
- **Benchmarky (A/B + historie):** porovnĂˇnĂ­ dvou JSON exportĹŻ vĂ˝konu, uklĂˇdĂˇnĂ­ bÄ›hĹŻ a SVG trendovĂ˝ graf FPS.
- **Integrace do systĂ©mu:** jedinĂˇ bÄ›ĹľĂ­cĂ­ instance, ikona v oznamovacĂ­ oblasti nebo Ĺ™Ăˇdku nabĂ­dek, notifikace, zĂˇstupce na plochu, export/import konfigurace a klĂˇvesovĂ© zkratky (`Ctrl+L`, `F5`, `Ctrl+Enter`; na macOS `âŚL` a `âŚEnter`).
- **AutomatickĂˇ ochrana portu & `Host` validace:** lokĂˇlnĂ­ server bÄ›ĹľĂ­ uvnitĹ™ procesu launcheru, pĹ™i zavĹ™enĂ­ vĹľdy okamĹľitÄ› uvolnĂ­ port, pĹ™ijĂ­mĂˇ pouze lokĂˇlnĂ­ `Host` hlaviÄŤku (`127.0.0.1:<port>` / `localhost:<port>`) a mĂ­chĂˇ ID aktivnĂ­ verze do `ETag`.
- **OdolnĂ© git a sĂ­ĹĄovĂ© operace:** skrytĂ© spouĹˇtÄ›nĂ­ pĹ™Ă­kazĹŻ bez interaktivnĂ­ vĂ˝zvy (`GIT_TERMINAL_PROMPT=0`), pevnĂ© timeouty i lossy UTF-8 ÄŤtenĂ­ logĹŻ buildu.
- **Multi-branch buildy v internĂ­ `git-cache/`:** stahovĂˇnĂ­ a ÄŤistĂ© sestavenĂ­ vÄ›tvĂ­ `main` i `dev/*` ve vlastnĂ­ [datovĂ© sloĹľce](#kde-jsou-data), bez jakĂ©hokoli zĂˇsahu do tvĂ©ho pracovnĂ­ho repozitĂˇĹ™e `Tideland`.
- **JednoklikovĂ© Aktualizovat & porovnĂˇnĂ­ commitĹŻ:** porovnĂˇnĂ­ sledovanĂ˝ch vÄ›tvĂ­ s nainstalovanĂ˝mi sloty, zobrazenĂ­ novĂ˝ch commitĹŻ (`+N`), volitelnĂ˝ stav GitHub CI checkĹŻ a tichĂˇ kontrola novĂ˝ch vydĂˇnĂ­ `Tideland-Launcher`.
- **VĂ­ce verzĂ­ vedle sebe, pĹ™ipnutĂ­ (`pinned`) a ÄŤiĹˇtÄ›nĂ­:** rychlĂ© pĹ™epĂ­nĂˇnĂ­ slotĹŻ na HlavnĂ­ obrazovce, ochrana proti nekompatibilnĂ­m savĹŻm (volitelnÄ› **OddÄ›lenĂ˝ port kanĂˇlĹŻ** `main` vs. `dev`) a Ăşklid nepĹ™ipnutĂ˝ch buildĹŻ.
- **Changelog 2.0:** bezpeÄŤnĂ˝ strukturovanĂ˝ parser (`PĹ™idĂˇno`, `Opravy`, `ZmÄ›ny`, `VĂ˝kon`), inline ÄŤipy kĂłdu, bezpeÄŤnĂ© odkazy na `rsvora-bit/Tideland`, pĹ™epĂ­nĂˇnĂ­ mezi `Changelog`, `Release notes` a `NovĂ© commity`, plus rozĹˇĂ­Ĺ™enĂ© zobrazenĂ­.
- **ReĹľim pro kamarĂˇda & Export diagnostiky:** zjednoduĹˇenĂ© rozhranĂ­ bez vĂ˝vojĂˇĹ™skĂ˝ch pĹ™epĂ­naÄŤĹŻ + export sanitizovanĂ©ho diagnostickĂ©ho reportu (`.json` bez osobnĂ­ch cest).
- **Benchmark volby prohlĂ­ĹľeÄŤe:** samostatnĂ© pĹ™epĂ­naÄŤe `--disable-frame-rate-limit`, `--disable-gpu-vsync` a volba rozliĹˇenĂ­ okna (`1280Ă—720`, `1600Ă—900`, `1920Ă—1080`, `MaximalizovanĂ©`).
- **Knihovna verzĂ­ & Savy:** import lokĂˇlnĂ­ch `.zip` archivĹŻ (s ochranou proti *zip-slip*), GitHub Releases nĂˇhled, sprĂˇva `.json` zĂˇloh savĹŻ a pomocnĂ­k exportu pro v0.20 (s poznĂˇmkou o vestavÄ›nĂ©m Export/Import `.json` ve hĹ™e od v0.21+).

## Kde jsou data

| SystĂ©m | VĂ˝chozĂ­ sloĹľka |
| --- | --- |
| Windows | `%LOCALAPPDATA%\TidelandLauncher` |
| macOS | `~/Library/Application Support/TidelandLauncher` |

Jinou sloĹľku si mĹŻĹľeĹˇ vybrat v prĹŻvodci prvnĂ­m spuĹˇtÄ›nĂ­m. KoĹ™en disku ani systĂ©movĂ© sloĹľky launcher nepovolĂ­. KdyĹľ vlastnĂ­ sloĹľka nenĂ­ dostupnĂˇ, pouĹľije se vĂ˝chozĂ­ a v logu je varovĂˇnĂ­.

## ProhlĂ­ĹľeÄŤe

| ProhlĂ­ĹľeÄŤ | Windows | macOS | VlastnĂ­ okno `--app` a oddÄ›lenĂ˝ profil |
| --- | :---: | :---: | :---: |
| Google Chrome, Microsoft Edge | ano | ano | ano |
| Brave | jako vlastnĂ­ `.exe` | ano | ano |
| Arc, Safari | ne | ano | ne, hra se otevĹ™e v bÄ›ĹľnĂ©m oknÄ› |
| VlastnĂ­ | `.exe` | `.app` | jen prohlĂ­ĹľeÄŤe postavenĂ© na Chromiu |

Volba **Auto** bere prvnĂ­ nalezenĂ˝: Chrome, Edge a na macOS dĂˇle Brave, Arc, Safari a vĂ˝chozĂ­ prohlĂ­ĹľeÄŤ. Okna s oddÄ›lenĂ˝m profilem se na macOS zavĹ™ou spolu s launcherem. ProhlĂ­ĹľeÄŤe s tvĂ˝m bÄ›ĹľnĂ˝m profilem launcher nezavĂ­rĂˇ.

## PĹ™Ă­kazovĂˇ Ĺ™Ăˇdka

| PĹ™epĂ­naÄŤ | Co dÄ›lĂˇ |
| --- | --- |
| `--launch=version:<id>` nebo `--launch=dev` | vybere build a spustĂ­ hru |
| `--preset=<id>` | pouĹľije uloĹľenou pĹ™edvolbu |
| `--serve-only` | spustĂ­ jen server a vypĂ­Ĺˇe JSON s portem, adresou a PID |

Na macOS je program uvnitĹ™ aplikace:

```bash
"/Applications/Tideland Launcher.app/Contents/MacOS/tideland-launcher" --serve-only --launch=version:<id>
```

NĂˇvratovĂ© kĂłdy pro `--serve-only`: `10` obsazenĂ˝ port (ve Windows `v0.5.2` jeĹˇtÄ› `1`), `11` nesouhlasĂ­ kontrolnĂ­ souÄŤet, `12` selhal build, `2` neplatnĂ˝ vstup, `1` jinĂˇ chyba.

## PoĹľadavky

- **Windows 10/11 (x64)** s WebView2 Runtime (souÄŤĂˇst Windows 11), nebo **macOS 11 a novÄ›jĹˇĂ­**
- podporovanĂ˝ [prohlĂ­ĹľeÄŤ](#prohlĂ­ĹľeÄŤe)
- [Git a Node.js 20+](#git-a-nodejs) pro sestavovĂˇnĂ­ vÄ›tvĂ­

## VĂ˝voj a sestavenĂ­ ze zdrojovĂ˝ch kĂłdĹŻ

PotĹ™ebujeĹˇ Node.js 20+ a Rust. Na Windows navĂ­c MSVC Build Tools a Windows SDK, na macOS Xcode Command Line Tools.

### Windows

```powershell
npm.cmd ci
npx tsc --noEmit
cargo test --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri build
```

InstalĂˇtory najdeĹˇ v `src-tauri/target/release/bundle/`.

### macOS

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm ci
npx tsc --noEmit
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri:build:mac
```

`.app` a `.dmg` pro Apple Silicon i Intel najdeĹˇ v `src-tauri/target/universal-apple-darwin/release/bundle/`. Hotovou aplikaci ovÄ›Ĺ™Ă­ `scripts/macos-smoke-test.sh`. StejnĂ˝ postup spouĹˇtĂ­ workflow [`macos-build.yml`](.github/workflows/macos-build.yml).

Windows i macOS majĂ­ spoleÄŤnou verzi. UrÄŤujĂ­ ji `package.json`, `src-tauri/Cargo.toml` a `src-tauri/tauri.conf.json`, vĹˇechny tĹ™i musĂ­ bĂ˝t stejnĂ©.

### Kontroly v GitHub Actions

Pull request spouĹˇtĂ­ rychlĂ© kontroly na Windows x64 a macOS Intel. PouĹľĂ­vajĂ­ cache Node.js a Rustu a ovÄ›Ĺ™ujĂ­ TypeScript, Node testy, frontend a Rust testy se zakĂˇzanĂ˝mi warningy. PlnĂ© Windows instalĂˇtory a univerzĂˇlnĂ­ macOS DMG se sestavujĂ­ ruÄŤnÄ› pĹ™es `workflow_dispatch` aĹľ pĹ™i finĂˇlnĂ­m ovÄ›Ĺ™enĂ­. macOS balĂ­ÄŤek navĂ­c projde zĂˇtÄ›ĹľovĂ˝m testem portĹŻ a smoke testem na Intel i Apple Silicon. TĂ­m se pĹ™i kaĹľdĂ©m commitu nespouĹˇtÄ›jĂ­ dva stejnĂ© Windows instalĂˇtory.

## ZnĂˇmĂˇ omezenĂ­

- **Podpis:** instalĂˇtory pro Windows nejsou podepsanĂ©, aplikace pro macOS mĂˇ jen ad-hoc podpis bez notarizace.
- **Arc a Safari:** neumĂ­ `--app`, oddÄ›lenĂ˝ profil ani benchmark pĹ™epĂ­naÄŤe. Savy zĹŻstĂˇvajĂ­ v profilu prohlĂ­ĹľeÄŤe.
- **Benchmark pĹ™epĂ­naÄŤe:** pokud uĹľ bÄ›ĹľĂ­ Chrome bez oddÄ›lenĂ©ho profilu, mĹŻĹľe `--disable-frame-rate-limit`, `--disable-gpu-vsync` a `--window-size` ignorovat.

DalĹˇĂ­ plĂˇny jsou v [docs/ROADMAP.md](docs/ROADMAP.md).

```

### CHANGELOG.md
```
# Changelog

## v0.6.0 â€” pĹ™ipravovĂˇno

- StabilnĂ­ vydĂˇnĂ­ na domovskĂ© obrazovce zobrazĂ­ pĹ™Ă­mĂ© staĹľenĂ­, pokud Tideland release obsahuje ZIP asset.
- Aktualizace nepĹ™ipnutĂ© vĂ˝vojovĂ© instalace pouĹľĂ­vĂˇ stejnĂ˝ slot pouze pĹ™i stejnĂ© revizi nebo pĹ™i zapnutĂ© volbÄ› ponechat nejnovÄ›jĹˇĂ­ build vÄ›tve. ZachovĂˇvĂˇ ID a uĹľivatelskĂˇ metadata a obnovĂ­ zobrazenou verzi i datum commitu.
- PĹ™i zapnutĂ© volbÄ› ponechat nejnovÄ›jĹˇĂ­ build vÄ›tve se po ĂşspÄ›ĹˇnĂ© aktualizaci uklidĂ­ starĹˇĂ­ nepĹ™ipnutĂ© buildy. PĹ™ipnutĂ©, bÄ›ĹľĂ­cĂ­ a aktuĂˇlnÄ› vybranĂ© instalace zĹŻstanou zachovanĂ©. PĹ™ed prvnĂ­m Ăşklidem launcher ukĂˇĹľe seznam a velikost buildĹŻ a poÄŤkĂˇ na potvrzenĂ­. Do tĂ© doby starĹˇĂ­ buildy nemaĹľe a novou verzi instaluje vedle nich.
- VĂ˝mÄ›na distribuce je serializovanĂˇ a pĹ™i chybÄ› bÄ›hem aktivace obnovĂ­ pĹ™edchozĂ­ soubory.
- Slot Diff naÄŤĂ­tĂˇ nĂˇhledy bezpeÄŤnÄ› pĹ™es Rust pĹ™i zachovĂˇnĂ­ pĹ™Ă­snĂ© CSP.
- Tauri 2 updater kontroluje podepsanĂˇ vydĂˇnĂ­ v Rustu, ovÄ›Ĺ™uje podpis balĂ­ÄŤku, zobrazuje poznĂˇmky a prĹŻbÄ›h a bezpeÄŤnÄ› restartuje macOS aplikaci.
- Windows NSIS a universal macOS aktualizace vytvĂˇĹ™ejĂ­ podepsanĂ© updater artefakty. MSI instalace zĹŻstĂˇvĂˇ dostupnĂˇ pĹ™es ruÄŤnĂ­ staĹľenĂ­, aby nedoĹˇlo k soubÄ›ĹľnĂ© druhĂ© instalaci.
- VydĂˇvacĂ­ workflow vyĹľaduje existujĂ­cĂ­ stabilnĂ­ tag, kontroluje verze a podpisy napĹ™Ă­ÄŤ obÄ›ma platformami a vytvĂˇĹ™Ă­ pouze draft. ExistujĂ­cĂ­ vydĂˇnĂ­ nikdy nepĹ™episuje.
- VelkĂ© hernĂ­ ZIPy pouĹľĂ­vajĂ­ timeout neÄŤinnosti mĂ­sto pevnĂ©ho limitu celĂ©ho pĹ™enosu a kontrola mĂ­sta zohledĹuje velikost archivu i rozbalenĂ˝ch dat.
- DomovskĂˇ obrazovka upozornĂ­ na novÄ›jĹˇĂ­ stabilnĂ­ hernĂ­ vydĂˇnĂ­ i pĹ™i jiĹľ nainstalovanĂ© verzi.
- Kontrola hernĂ­ch vÄ›tvĂ­ a vydĂˇnĂ­ hry probĂ­hĂˇ pĹ™i kaĹľdĂ©m spuĹˇtÄ›nĂ­. Kontrola vydĂˇnĂ­ launcheru je omezena na jednu za 12 hodin a oznĂˇmenĂ­ dostupnĂ© aktualizace se zachovĂˇ mezi spuĹˇtÄ›nĂ­mi. RuÄŤnĂ­ kontrola zĹŻstĂˇvĂˇ dostupnĂˇ pĹ™es F5 a Knihovnu verzĂ­.
- OdstranÄ›ny duplicitnĂ­ mounty prĹŻvodce prvnĂ­m spuĹˇtÄ›nĂ­m.
- CI obsahuje workflow pro Windows x64 a povoluje macOS build takĂ© na vĂ˝vojovĂ˝ch vÄ›tvĂ­ch.

## v0.5.2

- Windows vydĂˇnĂ­ v0.5.2 a pĹ™ipravovanĂˇ macOS edice v1.0.
- PrĹŻvodce prvnĂ­m spuĹˇtÄ›nĂ­m, podmĂ­nky pouĹľitĂ­, knihovna verzĂ­, ĂşloĹľiĹˇtÄ›, zĂˇlohy, benchmarky a nĂˇstroje pro vĂ˝vojĂˇĹ™e.

```

### src-tauri\Cargo.toml
```
[package]
name = "tideland-launcher"
version = "0.6.0"
description = "Desktopovy launcher a testovaci nastroj pro hru Tideland"
authors = ["Roman Svora"]
edition = "2021"
rust-version = "1.90"

[lib]
name = "tideland_launcher_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
tauri-plugin-dialog = "2"
tauri-plugin-opener = "2"
tauri-plugin-single-instance = "2"
tauri-plugin-notification = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["rt-multi-thread", "net", "sync", "time", "process", "io-util", "fs", "macros"] }
tokio-util = { version = "0.7", features = ["io"] }
axum = "0.8"
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "stream", "json"] }
zip = { version = "2", default-features = false, features = ["deflate"] }
percent-encoding = "2"
chrono = { version = "0.4", features = ["clock"] }
url = "2"
futures-util = "0.3"
base64 = "0.22"
sha2 = "0.10"
tauri-plugin-updater = "=2.14.1"

[target.'cfg(unix)'.dependencies]
libc = "0.2"

[target."cfg(windows)".dependencies]
winreg = "0.56.0"

[dev-dependencies]
tempfile = "3"

[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true

```

### src-tauri\tauri.conf.json
```
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "Tideland Launcher",
  "version": "0.6.0",
  "identifier": "cz.tideland.launcher",
  "build": {
    "beforeDevCommand": "npm run dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "npm run build",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "label": "main",
        "title": "Tideland Launcher",
        "width": 1160,
        "height": 700,
        "minWidth": 980,
        "minHeight": 620,
        "resizable": true,
        "center": true
      }
    ],
    "security": {
      "csp": "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ipc: http://ipc.localhost; object-src 'none'; base-uri 'none'; form-action 'none';"
    }
  },
  "bundle": {
    "active": true,
    "createUpdaterArtifacts": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  },
  "plugins": {
    "updater": {
      "pubkey": "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDk2QzRBRERBN0MxOEIxQ0UKUldUT3NSaDgycTNFbHQ5RHZyRkpReTNzdVZhZ2F1RzhFS1F4eG1HZDQ1Tk1xQnlQRWk3REl5VFEK",
      "endpoints": ["https://github.com/rsvora-bit/Tideland-Launcher/releases/latest/download/latest.json"],
        "requireSignedVersion": true,
      "windows": { "installMode": "passive" }
    }
  }
}

```

### src-tauri\tauri.no-updater.conf.json
```
{
  "bundle": {
    "createUpdaterArtifacts": false
  }
}

```

### T:\Tideland-Launcher\src\App.tsx
```
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
import { formatBytes, launcherApi, normalizeAppError } from './api/launcher';
import { ActionDock } from './components/ActionDock';
import { BackupsView } from './components/BackupsView';
import { BenchmarksView } from './components/BenchmarksView';
import { BranchCleanupModal } from './components/BranchCleanupModal';
import { ConfirmModal } from './components/ConfirmModal';
import { FirstRunWizard } from './components/FirstRunWizard';
import { HomeView } from './components/HomeView';
import { LogDrawer } from './components/LogDrawer';
import { SettingsView } from './components/SettingsView';
import { Sidebar } from './components/Sidebar';
import { StorageView } from './components/StorageView';
import { VersionsView } from './components/VersionsView';
import { CURRENT_TERMS_VERSION } from './types';
import { isMac } from './utils/platform';
import {
  CACHED_LAUNCHER_UPDATE_KEY,
  LAST_LAUNCHER_CHECK_KEY,
  isNewerLauncherVersion,
  readCachedLauncherUpdate,
  shouldCheckLauncherUpdate,
} from './utils/launcherUpdateCache';
import type {
  BuildStatusEvent,
  DownloadProgressEvent,
  GithubReleaseInfo,
  InstalledVersion,
  LauncherUpdateInfo,
  LauncherConfig,
  LauncherSnapshot,
  LogEntry,
  ProfileMode,
  SaveBackupEntry,
  SavedBenchmarkRun,
  TabId,
  UpdateCheckResult,
} from './types';

const DEFAULT_CONFIG: LauncherConfig = {
  port: 4173,
  activeSource: 'dev',
  devRepoPath: null,
  browserChoice: 'auto',
  customBrowserPath: null,
  profileMode: 'system',
  benchmarkUnboundedFps: false,
  benchmarkDisableVsync: false,
  benchmarkWindowSize: 'default',
  autoStopServerOnExit: true,
  trackedBranches: ['main'],
  autoTrackLatestDev: true,
  perChannelPort: false,
  friendMode: false,
  minimizeToTrayOnClose: false,
  notifyOnBuildComplete: true,
  developerMode: false,
};

type PendingConfirm =
  | { kind: 'version'; item: InstalledVersion }
  | { kind: 'uninstall'; item: InstalledVersion }
  | { kind: 'backup'; item: SaveBackupEntry }
  | { kind: 'cleanupUnpinned'; count: number };

export function App() {
  const [activeTab, setActiveTab] = useState<TabId>('home');
  const [snapshot, setSnapshot] = useState<LauncherSnapshot | null>(null);
  const configRef = useRef<LauncherConfig | null>(null);
  useEffect(() => {
    configRef.current = snapshot?.config ?? null;
  }, [snapshot?.config]);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);

  const [banner, setBanner] = useState<{ kind: 'error' | 'success' | 'warn'; text: string } | null>(
    null
  );
  const [storedLauncherUpdate, setLauncherUpdate] = useState<import('./types').LauncherUpdateInfo | null>(null);
  const [launcherUpdateDismissed, setLauncherUpdateDismissed] = useState(false);
  const [signedUpdate, setSignedUpdate] = useState<LauncherUpdateInfo | null>(null);
  const [updaterBusy, setUpdaterBusy] = useState(false);
  const [updaterInstallSupported, setUpdaterInstallSupported] = useState(true);
  const [updaterProgress, setUpdaterProgress] = useState<string | null>(null);
  const [updaterError, setUpdaterError] = useState<string | null>(null);
  const [oldBuilds, setOldBuilds] = useState<InstalledVersion[]>([]);
  const [cleaningBuilds, setCleaningBuilds] = useState(false);
  const [backdropUrl, setBackdropUrl] = useState<string | null>(null);

  const [logsOpen, setLogsOpen] = useState(false);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [buildRunning, setBuildRunning] = useState(false);
  const [buildStatus, setBuildStatus] = useState<BuildStatusEvent | null>(null);
  const [launching, setLaunching] = useState(false);
  const [importingZip, setImportingZip] = useState(false);

  const [updates, setUpdates] = useState<UpdateCheckResult | null>(null);
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [downloadProgress, setDownloadProgress] = useState<DownloadProgressEvent | null>(null);
  const [benchmarks, setBenchmarks] = useState<SavedBenchmarkRun[]>([]);

  const [pendingConfirm, setPendingConfirm] = useState<PendingConfirm | null>(null);
  const [suppressBackupReminder, setSuppressBackupReminder] = useState(false);
  const [wizardManualOpen, setWizardManualOpen] = useState(false);
  const [backupReminder, setBackupReminder] = useState<{
    title: string;
    message: string;
    onProceed: () => void;
  } | null>(null);
  const [confirmBusy, setConfirmBusy] = useState(false);

  const lastBackdropKeyRef = useRef<string | null>(null);
  const initialUpdateCheckRanRef = useRef(false);
  const platformRef = useRef<LauncherSnapshot['browsers'] | null>(null);

  const refreshBackdrop = useCallback(async (key: string) => {
    if (lastBackdropKeyRef.current === key) return;
    lastBackdropKeyRef.current = key;
    try {
      const url = await launcherApi.getHeroBackdrop();
      setBackdropUrl(url);
    } catch {
      setBackdropUrl(null);
    }
  }, []);

  const launcherUpdate =
    storedLauncherUpdate &&
    isNewerLauncherVersion(storedLauncherUpdate.latestTag, snapshot?.launcherVersion)
      ? storedLauncherUpdate
      : null;

  const loadSnapshot = useCallback(
    async (opts?: { silent?: boolean }) => {
      const silent = opts?.silent ?? false;
      if (!silent) {
        setLoading(true);
        setLoadError(null);
      }
      try {
        const [snap, initialLogs, benchList] = await Promise.all([
          launcherApi.getSnapshot(),
          launcherApi.getLogs(),
          launcherApi.listBenchmarks().catch(() => [] as SavedBenchmarkRun[]),
        ]);
        setSnapshot(snap);
        platformRef.current = snap.browsers;
        setBuildRunning(snap.buildRunning);
        setLogs(initialLogs);
        setBenchmarks(benchList);
        if (snap.lastUpdates) {
          setUpdates(snap.lastUpdates);
        }
        if (snap.configWarning) {
          setBanner({ kind: 'warn', text: snap.configWarning });
        }
        const backdropKey = `${snap.config.activeSource}::${snap.config.devRepoPath ?? ''}::${snap.devStatus.distModifiedAt ?? ''}`;
        await refreshBackdrop(backdropKey);
      } catch (err) {
        const parsed = normalizeAppError(err);
        if (silent) {
          setBanner({ kind: 'error', text: parsed.message });
        } else {
          setLoadError(parsed.message);
        }
      } finally {
        if (!silent) {
          setLoading(false);
        }
      }
    },
    [refreshBackdrop]
  );

  /** Asks before the very first cleanup of old builds; returns nothing once it was answered. */
  const askAboutOldBuilds = useCallback(async () => {
    try {
      setOldBuilds(await launcherApi.previewBranchCleanup());
    } catch {
      setOldBuilds([]);
    }
  }, []);

  const handleCheckUpdates = useCallback(async (force: boolean, checkLauncherUpdate = true) => {
    setCheckingUpdates(true);
    try {
      const res = await launcherApi.checkUpdates(force, checkLauncherUpdate);
      setUpdates(res);
      if (res.launcherUpdateChecked) {
        try {
          window.localStorage.setItem(LAST_LAUNCHER_CHECK_KEY, String(Date.now()));
          if (res.launcherUpdate?.updateAvailable) {
            window.localStorage.setItem(CACHED_LAUNCHER_UPDATE_KEY, JSON.stringify(res.launcherUpdate));
          } else {
            window.localStorage.removeItem(CACHED_LAUNCHER_UPDATE_KEY);
          }
        } catch { /* storage can be disabled */ }
        setLauncherUpdate(res.launcherUpdate?.updateAvailable ? res.launcherUpdate : null);
        setLauncherUpdateDismissed(false);
      }
      if (force) {
        const pendingBranches = res.branchUpdates.filter((b) => b.updateAvailable);
        if (res.gitError && pendingBranches.length === 0) {
          setBanner({ kind: 'error', text: res.gitError });
        } else if (res.releasesError && res.releases.length === 0) {
          setBanner({ kind: 'warn', text: res.releasesError });
        } else if (pendingBranches.length > 0) {
          const names = pendingBranches.map((b) => b.branch).join(', ');
          const installedAhead = pendingBranches
            .filter((b) => !b.notInstalledYet)
            .reduce((sum, b) => sum + (b.commitsAhead ?? b.newCommits.length), 0);
          const hasUninstalled = pendingBranches.some((b) => b.notInstalledYet);
          const suffix =
            installedAhead > 0
              ? ` (+${installedAhead} commitĹŻ)`
              : hasUninstalled
                ? ' (zatĂ­m nesestaveno)'
                : '';
          setBanner({
            kind: 'warn',
            text: `DostupnĂˇ aktualizace pro ${names}${suffix}`,
          });
        } else {
          setBanner({
            kind: 'success',
            text: `VĹˇe je aktuĂˇlnĂ­ (${res.checkedAt})`,
          });
        }
      }
    } catch (err) {
      const parsed = normalizeAppError(err);
      setBanner({ kind: 'error', text: parsed.message });
    } finally {
      setCheckingUpdates(false);
    }
  }, []);

  const handleCheckSignedUpdate = useCallback(async (force = false) => {
    let lastCheck: string | null = null;
    try { lastCheck = window.localStorage.getItem(LAST_LAUNCHER_CHECK_KEY); } catch { /* storage may be disabled */ }
    if (!force && !shouldCheckLauncherUpdate(lastCheck)) return;
    try {
      const installSupported = await launcherApi.canUpdateLauncher();
      setUpdaterInstallSupported(installSupported);
      const update = await launcherApi.checkSignedLauncherUpdate();
      try { window.localStorage.setItem(LAST_LAUNCHER_CHECK_KEY, String(Date.now())); } catch { /* storage may be disabled */ }
      if (update) {
        setSignedUpdate(update);
        const info = update;
        setLauncherUpdate(info);
        try { window.localStorage.setItem(CACHED_LAUNCHER_UPDATE_KEY, JSON.stringify(info)); } catch { /* storage may be disabled */ }
      } else {
        setSignedUpdate(null);
        setLauncherUpdate(null);
        try { window.localStorage.removeItem(CACHED_LAUNCHER_UPDATE_KEY); } catch { /* storage may be disabled */ }
      }
      setUpdaterError(update && !installSupported
        ? (isMac(platformRef.current ?? undefined)
          ? 'PĹ™esuĹte aplikaci do sloĹľky Aplikace a spusĹĄte ji odtud. Aktualizaci nelze nainstalovat z DMG ani doÄŤasnĂ©ho umĂ­stÄ›nĂ­.'
          : 'Tato instalace Windows vyĹľaduje ruÄŤnĂ­ staĹľenĂ­ odpovĂ­dajĂ­cĂ­ho instalĂˇtoru. PouĹľijte odkaz na strĂˇnku vydĂˇnĂ­.')
        : null);
    } catch (error) {
      try { window.localStorage.setItem(LAST_LAUNCHER_CHECK_KEY, String(Date.now())); } catch { /* storage may be disabled */ }
      setUpdaterError(`Kontrola aktualizace launcheru selhala. ${String(error)}`);
    }
  }, []);

  const handleInstallLauncherUpdate = useCallback(async () => {
    if (buildRunning) {
      setUpdaterError('Aktualizaci launcheru nelze spustit bÄ›hem sestavovĂˇnĂ­ hry. Zkuste to po dokonÄŤenĂ­.');
      return;
    }
    setUpdaterBusy(true);
    setUpdaterError(null);
    setUpdaterProgress('PĹ™ipravuji podepsanou aktualizaciâ€¦');
    try {
      if (!signedUpdate && !(await launcherApi.checkSignedLauncherUpdate())) {
        setSignedUpdate(null);
        setLauncherUpdate(null);
        setUpdaterProgress(null);
        return;
      }
      const unlisten = await launcherApi.onLauncherUpdateProgress((progress) => {
        const pct = progress.totalBytes && progress.totalBytes > 0
          ? ` ${Math.min(100, Math.round(progress.downloadedBytes / progress.totalBytes * 100))}%`
          : '';
        setUpdaterProgress(progress.finished ? 'Instalace pĹ™ipravenaâ€¦' : `Stahuji aktualizaci${pct}`);
      });
      try {
        await launcherApi.installSignedLauncherUpdate();
      } finally {
        unlisten();
      }
    } catch (error) {
      setUpdaterError(`Aktualizaci se nepodaĹ™ilo nainstalovat. ${String(error)}`);
      setUpdaterProgress(null);
    } finally {
      setUpdaterBusy(false);
    }
  }, [buildRunning, signedUpdate]);

  useEffect(() => {
    void loadSnapshot({ silent: false }).then(() => {
      if (!initialUpdateCheckRanRef.current) {
        initialUpdateCheckRanRef.current = true;
        let lastLauncherCheck: string | null = null;
        let cachedLauncherUpdate: LauncherUpdateInfo | null = null;
        try {
          lastLauncherCheck = window.localStorage.getItem(LAST_LAUNCHER_CHECK_KEY);
          cachedLauncherUpdate = readCachedLauncherUpdate(window.localStorage.getItem(CACHED_LAUNCHER_UPDATE_KEY));
        } catch { /* storage can be disabled */ }
        if (cachedLauncherUpdate) {
          setLauncherUpdate(cachedLauncherUpdate);
        }
        void handleCheckUpdates(false, false);
        void handleCheckSignedUpdate(shouldCheckLauncherUpdate(lastLauncherCheck));
      }
    });
  }, [loadSnapshot, handleCheckUpdates, handleCheckSignedUpdate]);

  useEffect(() => {
    const unlisteners: Array<() => void> = [];
    let cancelled = false;

    const setup = async () => {
      const uLog = await launcherApi.onLog((entry) => {
        setLogs((prev) => [...prev.slice(-499), entry]);
      });
      if (cancelled) {
        uLog();
        return;
      }
      unlisteners.push(uLog);

      const uBuild = await launcherApi.onBuildStatus((ev) => {
        setBuildRunning(ev.running);
        if (ev.running) {
          setBuildStatus(ev);
        } else {
          setBuildStatus(null);
          if (ev.success && ev.installedVersionId) {
            const autoAct = configRef.current?.autoActivateUpdatedBuild ?? true;
            setBanner({
              kind: 'success',
              text: autoAct
                ? `AktualizovĂˇno na ${ev.installedVersionName ?? ev.installedVersionId} â€” pĹ™ipraveno ke hĹ™e`
                : `Sestaveno: ${ev.installedVersionName ?? ev.installedVersionId}`,
            });
          } else {
            setBanner({
              kind: ev.success ? 'success' : ev.cancelled ? 'warn' : 'error',
              text: ev.message,
            });
          }
          void loadSnapshot({ silent: true });
          if (ev.success) {
            void askAboutOldBuilds();
            void handleCheckUpdates(false);
          }
        }
      });
      if (cancelled) {
        uBuild();
        return;
      }
      unlisteners.push(uBuild);

      const uDl = await launcherApi.onDownloadProgress((ev) => {
        setDownloadProgress(ev.phase === 'done' ? null : ev);
      });
      if (cancelled) {
        uDl();
        return;
      }
      unlisteners.push(uDl);
    };

    void setup();
    return () => {
      cancelled = true;
      for (const u of unlisteners) u();
    };
  }, [loadSnapshot, handleCheckUpdates]);

  const mac = isMac(snapshot?.browsers);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || (mac && e.metaKey);
      const tag = (e.target as HTMLElement | null)?.tagName ?? '';
      const inInput = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
      if (mod && e.key.toLowerCase() === 'l') {
        e.preventDefault();
        setLogsOpen((o) => !o);
      } else if (e.key === 'F5' && !inInput) {
        e.preventDefault();
        if (!checkingUpdates) {
          void handleCheckUpdates(true);
        }
      } else if (mod && e.key.toLowerCase() === 'enter' && !inInput) {
        e.preventDefault();
        if (!buildRunning) {
          void handlePlay();
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [buildRunning, checkingUpdates, handleCheckUpdates, mac]);

  const showError = (err: unknown) => {
    const parsed = normalizeAppError(err);
    setBanner({
      kind: 'error',
      text: parsed.message,
    });
  };

  const handleSaveConfig = async (next: LauncherConfig) => {
    try {
      const saved = await launcherApi.updateConfig(next);
      setSnapshot((prev) => (prev ? { ...prev, config: saved } : prev));
      if (activeTab === 'benchmarks' && (saved.friendMode || !(saved.developerMode ?? false))) {
        setActiveTab('home');
      }
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: 'NastavenĂ­ bylo uloĹľeno.' });
    } catch (err) {
      showError(err);
    }
  };

  const handleSelectSource = async (source: string) => {
    if (!snapshot) return;
    const prevSource = snapshot.config.activeSource;
    if (source === prevSource) return;

    const extractMajorMinor = (src: string): string | null => {
      if (!src.startsWith('version:')) return null;
      const id = src.slice('version:'.length);
      const ver = snapshot.versions.find((v) => v.id === id);
      const m = (ver?.version ?? ver?.name ?? '').match(/(\d+\.\d+)/);
      return m?.[1] ?? null;
    };

    const prevMm = extractMajorMinor(prevSource);
    const nextMm = extractMajorMinor(source);
    if (
      (snapshot.config.autoBackupReminderOnSwitch ?? true) &&
      prevMm &&
      nextMm &&
      prevMm !== nextMm
    ) {
      setBackupReminder({
        title: `PĹ™epnutĂ­ mezi verzemi (${prevMm} â†’ ${nextMm})`,
        message: `PĹ™epĂ­nĂˇte mezi rozdĂ­lnĂ˝mi verzemi hry (${prevMm} â†’ ${nextMm}). Chcete si pĹ™ed pokraÄŤovĂˇnĂ­m nejprve importovat zĂˇlohu savu (.json)?`,
        onProceed: () => {
          void handleSaveConfig({ ...snapshot.config, activeSource: source });
        },
      });
      return;
    }

    await handleSaveConfig({ ...snapshot.config, activeSource: source });
  };

  const handleSwitchProfileMode = async (mode: ProfileMode) => {
    if (!snapshot) return;
    await handleSaveConfig({ ...snapshot.config, profileMode: mode });
  };

  const handleToggleTrackBranch = async (branch: string) => {
    if (!snapshot) return;
    const current = snapshot.config.trackedBranches;
    const exists = current.includes(branch);
    const nextBranches = exists
      ? current.filter((b) => b !== branch)
      : [...current, branch];
    if (nextBranches.length === 0) {
      nextBranches.push('main');
    }
    await handleSaveConfig({ ...snapshot.config, trackedBranches: nextBranches });
    void handleCheckUpdates(false);
  };

  const handlePickDevRepo = async () => {
    try {
      const selected = await openDialog({
        directory: true,
        multiple: false,
        title: 'Vyberte sloĹľku lokĂˇlnĂ­ho repozitĂˇĹ™e Tideland',
      });
      if (!selected || Array.isArray(selected)) return;
      await launcherApi.selectDevRepo(selected);
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: 'Dev repozitĂˇĹ™ Tideland byl pĹ™ipojen.' });
    } catch (err) {
      showError(err);
    }
  };

  const handlePickCustomBrowser = async () => {
    if (!snapshot) return;
    try {
      const selected = await openDialog({
        multiple: false,
        title: mac ? 'Vyberte aplikaci prohlĂ­ĹľeÄŤe (.app)' : 'Vyberte spustitelnĂ˝ soubor prohlĂ­ĹľeÄŤe (.exe)',
        ...(mac ? { defaultPath: '/Applications' } : {}),
        filters: mac
          ? [{ name: 'Aplikace', extensions: ['app'] }]
          : [{ name: 'SpustitelnĂ˝ soubor', extensions: ['exe'] }],
      });
      if (!selected || Array.isArray(selected)) return;
      await handleSaveConfig({
        ...snapshot.config,
        browserChoice: 'custom',
        customBrowserPath: selected,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleBuildDev = async () => {
    try {
      setBanner(null);
      setLogsOpen(true);
      await launcherApi.triggerDevBuild();
    } catch (err) {
      showError(err);
    }
  };

  const handleBuildBranch = async (branch: string) => {
    try {
      setBanner(null);
      setLogsOpen(true);
      await launcherApi.buildBranchSnapshot(branch);
    } catch (err) {
      showError(err);
    }
  };

  const handleBuildTag = async (rel: GithubReleaseInfo) => {
    try {
      setBanner(null);
      await launcherApi.buildTagSnapshot(rel.tagName, rel.name, rel.body || null);
    } catch (err) {
      showError(err);
    }
  };

  const handleCancelBuild = async () => {
    try {
      await launcherApi.cancelBuild();
    } catch (err) {
      showError(err);
    }
  };

  const handleStopServer = async () => {
    try {
      const status = await launcherApi.stopServer();
      setSnapshot((prev) => (prev ? { ...prev, server: status } : prev));
      setBanner({ kind: 'success', text: 'HTTP server byl zastaven a port uvolnÄ›n.' });
      void askAboutOldBuilds();
    } catch (err) {
      showError(err);
    }
  };

  const handlePlay = async () => {
    setLaunching(true);
    setBanner(null);
    try {
      const launched = await launcherApi.launchGame();
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: `Hra spuĹˇtÄ›na v ${launched.browserName} (${launched.url}).`,
      });
    } catch (err) {
      showError(err);
    } finally {
      setLaunching(false);
    }
  };

  const handleImportBundle = async () => {
    try {
      const selected = await openDialog({
        title: 'Vybrat offline balĂ­ÄŤek (.zip)',
        multiple: false,
        filters: [{ name: 'ZIP balĂ­ÄŤek', extensions: ['zip'] }],
      });
      if (!selected || typeof selected !== 'string') return;
      const installed = await launcherApi.importVersionBundle(selected);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: `Offline balĂ­ÄŤek â€ž${installed.name}â€ś byl naimportovĂˇn (${installed.id}).`,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleExportBundle = async (ver: InstalledVersion) => {
    try {
      const dest = await saveDialog({
        title: 'Exportovat offline balĂ­ÄŤek pro kamarĂˇda',
        defaultPath: `tideland-${ver.id}.zip`,
        filters: [{ name: 'ZIP archiv', extensions: ['zip'] }],
      });
      if (!dest) return;
      const res = await launcherApi.exportVersionBundle(ver.id, dest);
      setBanner({
        kind: 'success',
        text: `BalĂ­ÄŤek exportovĂˇn (${(res.sizeBytes / (1024 * 1024)).toFixed(1)} MB, SHA-256: ${res.sha256.slice(0, 12)}â€¦).`,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleImportZip = async () => {
    try {
      const selected = await openDialog({
        multiple: false,
        title: 'Vyberte .zip archiv buildu Tideland',
        filters: [{ name: 'ZIP archiv', extensions: ['zip'] }],
      });
      if (!selected || Array.isArray(selected)) return;
      setImportingZip(true);
      const installed = await launcherApi.importZipVersion(selected, null);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: `Verze â€ž${installed.name}â€ś byla bezpeÄŤnÄ› naimportovĂˇna.`,
      });
    } catch (err) {
      showError(err);
    } finally {
      setImportingZip(false);
    }
  };

  const handleDownloadRelease = async (rel: GithubReleaseInfo) => {
    if (!rel.zipAsset) return;
    try {
      setBanner(null);
      const installed = await launcherApi.downloadGithubRelease({
        tagName: rel.tagName,
        releaseName: rel.name,
        assetName: rel.zipAsset.name,
        downloadUrl: rel.zipAsset.downloadUrl,
        releaseNotes: rel.body.trim().length > 0 ? rel.body : null,
        expectedSha256: rel.zipAsset.sha256 ?? null,
        expectedSizeBytes: rel.zipAsset.sizeBytes,
      });
      await loadSnapshot({ silent: true });
      await handleCheckUpdates(false);
      setBanner({
        kind: 'success',
        text: `Release ${rel.tagName} byl staĹľen a nainstalovĂˇn (${installed.id}).`,
      });
    } catch (err) {
      setDownloadProgress(null);
      showError(err);
    }
  };

  const handleUpdateVersionMeta = async (
    id: string,
    customLabel: string | null,
    note: string | null
  ) => {
    try {
      await launcherApi.updateVersionMeta(id, customLabel, note);
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: 'Metadata verze byla uloĹľena.' });
    } catch (err) {
      showError(err);
    }
  };

  const handleTogglePinVersion = async (id: string, pinned: boolean) => {
    try {
      await launcherApi.setVersionPinned(id, pinned);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: pinned ? 'Verze byla pĹ™ipnuta.' : 'Verze byla odepnuta.',
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleSetBackupLabel = async (id: string, label: string | null) => {
    try {
      await launcherApi.setBackupLabel(id, label);
      await loadSnapshot({ silent: true });
    } catch (err) {
      showError(err);
    }
  };

  const handleImportBackup = async () => {
    try {
      const selected = await openDialog({
        multiple: false,
        title: 'Vyberte .json zĂˇlohu savu Tideland',
        filters: [{ name: 'JSON save', extensions: ['json'] }],
      });
      if (!selected || Array.isArray(selected)) return;
      const entry = await launcherApi.importBackup(selected);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: `ZĂˇloha ${entry.fileName} byla uloĹľena.`,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleExportBackup = async (entry: SaveBackupEntry) => {
    try {
      const dest = await saveDialog({
        title: 'Exportovat kopii zĂˇlohy savu',
        defaultPath: entry.fileName,
        filters: [{ name: 'JSON save', extensions: ['json'] }],
      });
      if (!dest) return;
      await launcherApi.exportBackup(entry.id, dest);
      setBanner({ kind: 'success', text: `Kopie zĂˇlohy uloĹľena do ${dest}.` });
    } catch (err) {
      showError(err);
    }
  };

  const handleExportDiagnostics = async () => {
    try {
      const dest = await saveDialog({
        title: 'Exportovat sanitizovanĂ˝ diagnostickĂ˝ report',
        defaultPath: 'tideland-launcher-diagnostics.json',
        filters: [{ name: 'JSON report', extensions: ['json'] }],
      });
      if (!dest) return;
      await launcherApi.exportDiagnostics(dest);
      setBanner({
        kind: 'success',
        text: `SanitizovanĂˇ diagnostika uloĹľena do ${dest}.`,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleConfirmAction = async () => {
    if (!pendingConfirm) return;
    setConfirmBusy(true);
    try {
      if (pendingConfirm.kind === 'version') {
        await launcherApi.deleteVersion(pendingConfirm.item.id);
        await loadSnapshot({ silent: true });
        setBanner({
          kind: 'success',
          text: `Verze ${pendingConfirm.item.name} byla smazĂˇna.`,
        });
      } else if (pendingConfirm.kind === 'uninstall') {
        await launcherApi.uninstallVersion(pendingConfirm.item.id, true);
        await loadSnapshot({ silent: true });
        setBanner({
          kind: 'success',
          text: `Verze ${pendingConfirm.item.name} byla odinstalovĂˇna.`,
        });
      } else if (pendingConfirm.kind === 'backup') {
        await launcherApi.deleteBackup(pendingConfirm.item.id);
        await loadSnapshot({ silent: true });
        setBanner({
          kind: 'success',
          text: `ZĂˇloha ${pendingConfirm.item.fileName} byla smazĂˇna.`,
        });
      } else {
        const summary = await launcherApi.cleanupUnpinnedVersions();
        await loadSnapshot({ silent: true });
        setBanner({
          kind: 'success',
          text: `VyÄŤiĹˇtÄ›no ${summary.deletedCount} nepĹ™ipnutĂ˝ch buildĹŻ (uvolnÄ›no ${formatBytes(summary.freedBytes)}).`,
        });
      }
      setPendingConfirm(null);
    } catch (err) {
      setPendingConfirm(null);
      showError(err);
    } finally {
      setConfirmBusy(false);
    }
  };

  const handleDeleteOldBuilds = async () => {
    setCleaningBuilds(true);
    try {
      const summary = await launcherApi.confirmBranchCleanup(oldBuilds.map((build) => build.id));
      setBanner({
        kind: 'success',
        text: `SmazĂˇno starĹˇĂ­ch buildĹŻ: ${summary.deletedCount} (uvolnÄ›no ${formatBytes(summary.freedBytes)}).`,
      });
    } catch (err) {
      showError(err);
    } finally {
      setOldBuilds([]);
      setCleaningBuilds(false);
      void loadSnapshot({ silent: true });
    }
  };

  const handleKeepOldBuilds = () => {
    setOldBuilds([]);
    if (snapshot) void handleSaveConfig({ ...snapshot.config, keepOnlyLatestPerBranch: false });
  };

  const handleVerifyIntegrity = async (id: string) => {
    try {
      return await launcherApi.verifyVersionIntegrity(id);
    } catch (err) {
      showError(err);
      return null;
    }
  };

  const handleCreateManifest = async (id: string) => {
    try {
      const rep = await launcherApi.createBaselineManifest(id);
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: `Manifest vytvoĹ™en (${rep.checkedCount} souborĹŻ).` });
      return rep;
    } catch (err) {
      showError(err);
      return null;
    }
  };

  const handleReinstallVersion = async (ver: InstalledVersion) => {
    try {
      let zipPath: string | null = null;
      if (ver.source === 'zip') {
        const selected = await openDialog({
          multiple: false,
          title: `Vyberte .zip archiv pro pĹ™einstalovĂˇnĂ­ ${ver.name}`,
          filters: [{ name: 'ZIP archiv', extensions: ['zip'] }],
        });
        if (!selected || Array.isArray(selected)) return;
        zipPath = selected;
      }
      if (ver.source === 'branch') {
        setLogsOpen(true);
      }
      await launcherApi.reinstallVersion(ver.id, zipPath);
      if (ver.source !== 'branch') {
        await loadSnapshot({ silent: true });
        setBanner({ kind: 'success', text: `Verze ${ver.name} byla pĹ™einstalovĂˇna.` });
      }
    } catch (err) {
      showError(err);
    }
  };

  const handleClearGitCache = async (mode: 'worktree' | 'all') => {
    try {
      await launcherApi.clearGitCache(mode);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: mode === 'worktree' ? 'build-worktree byl vyÄŤiĹˇtÄ›n.' : 'CelĂˇ git-cache byla vyÄŤiĹˇtÄ›na.',
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleCreateShortcut = async (ver: InstalledVersion) => {
    try {
      const p = await launcherApi.createDesktopShortcut(ver.id);
      setBanner({ kind: 'success', text: `ZĂˇstupce vytvoĹ™en: ${p}` });
    } catch (err) {
      showError(err);
    }
  };

  const handleExportConfig = async () => {
    try {
      const dest = await saveDialog({
        title: 'Exportovat konfiguraci launcheru',
        defaultPath: 'tideland-launcher-config.json',
        filters: [{ name: 'JSON', extensions: ['json'] }],
      });
      if (!dest) return;
      await launcherApi.exportConfig(dest);
      setBanner({ kind: 'success', text: 'Konfigurace byla exportovĂˇna.' });
    } catch (err) {
      showError(err);
    }
  };

  const handleImportConfig = async () => {
    try {
      const src = await openDialog({
        multiple: false,
        title: 'Importovat konfiguraci launcheru',
        filters: [{ name: 'JSON', extensions: ['json'] }],
      });
      if (!src || Array.isArray(src)) return;
      await launcherApi.importConfig(src);
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: 'Konfigurace byla importovĂˇna.' });
    } catch (err) {
      showError(err);
    }
  };

  const handleOpenFolder = async (
    target: 'data' | 'backups' | 'versions' | 'gitCache' | 'isolatedProfile' | 'browserProfiles' | 'devRepo'
  ) => {
    try {
      await launcherApi.openFolder(target);
    } catch (err) {
      showError(err);
    }
  };

  const handleOpenReleaseUrl = async (url: string) => {
    try {
      await launcherApi.openReleaseUrl(url);
    } catch (err) {
      showError(err);
    }
  };

  const handleClearLogs = async () => {
    try {
      await launcherApi.clearLogs();
      setLogs([]);
    } catch (err) {
      showError(err);
    }
  };

  const config = snapshot?.config ?? DEFAULT_CONFIG;
  const effectivePort = snapshot?.effectivePort ?? config.port;
  const server = snapshot?.server ?? {
    running: false,
    port: null,
    url: null,
    sourceId: null,
    sourceLabel: null,
    rootDir: null,
    startedAt: null,
  };
  const devStatus = snapshot?.devStatus ?? {
    configured: false,
    valid: false,
    repoPath: null,
    packageName: null,
    packageVersion: null,
    gitBranch: null,
    gitCommit: null,
    hasUncommittedChanges: false,
    changedFilesCount: 0,
    distReady: false,
    distModifiedAt: null,
    validationError: null,
  };

  const errorLogCount = useMemo(
    () => logs.filter((entry) => entry.level === 'error').length,
    [logs]
  );

  const activeVersionExists = useMemo(() => {
    if (config.activeSource === 'dev') return false;
    return (snapshot?.versions ?? []).some(
      (ver) => `version:${ver.id}` === config.activeSource
    );
  }, [config.activeSource, snapshot?.versions]);

  return (
    <div className="launcher-shell">
      <div className="backdrop-layer" aria-hidden="true">
        <svg className="backdrop-svg" viewBox="0 0 1400 840" preserveAspectRatio="xMidYMid slice">
          <defs>
            <radialGradient id="tide-glow" cx="72%" cy="32%" r="58%">
              <stop offset="0%" stopColor="#d98f62" stopOpacity="0.16" />
              <stop offset="45%" stopColor="#83b9b2" stopOpacity="0.12" />
              <stop offset="100%" stopColor="#0a1311" stopOpacity="0" />
            </radialGradient>
            <linearGradient id="tide-sea" x1="0%" y1="0%" x2="0%" y2="100%">
              <stop offset="0%" stopColor="#17332e" stopOpacity="0.45" />
              <stop offset="100%" stopColor="#0a1311" stopOpacity="0.92" />
            </linearGradient>
          </defs>
          <rect width="1400" height="840" fill="#0a1311" />
          <rect width="1400" height="840" fill="url(#tide-glow)" />
          <path
            d="M0 540 L240 490 L460 515 L740 430 L960 470 L1180 390 L1400 455 L1400 840 L0 840 Z"
            fill="rgba(19, 38, 34, 0.55)"
          />
          <path
            d="M0 605 Q 320 578 690 605 T 1400 595 L1400 840 L0 840 Z"
            fill="url(#tide-sea)"
          />
          <line x1="0" y1="600" x2="1400" y2="600" stroke="rgba(131, 185, 178, 0.14)" strokeWidth="1" />
        </svg>
        {backdropUrl && <img className="backdrop-photo" src={backdropUrl} alt="" />}
        <div className="backdrop-grid" />
        <div className="backdrop-scrim" />

    </div>

      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        server={server}
        effectivePort={effectivePort}
        friendMode={config.friendMode}
        developerMode={config.developerMode ?? false}
        launcherVersion={snapshot?.launcherVersion ?? null}
      />

      <main className="workspace-column">
        {banner && (
          <div style={{ padding: '14px 26px 0', flexShrink: 0 }}>
            <div className={`banner banner-${banner.kind}`} role="status">
              <span>{banner.text}</span>
              <button type="button" className="btn" onClick={() => setBanner(null)}>
                ZavĹ™Ă­t
              </button>

    </div>

    </div>
        )}
        {launcherUpdate && !launcherUpdateDismissed && (
          <div style={{ padding: '14px 26px 0', flexShrink: 0 }}>
            <section className="banner banner-warn" role="status" style={{ alignItems: 'flex-start' }}>
              <div style={{ flex: 1, minWidth: 0 }}>
                <strong>NovĂˇ verze launcheru {launcherUpdate.latestTag}</strong>
                <p className="field-hint" style={{ margin: '5px 0 0' }}>
                  {launcherUpdate.releaseNotes.trim().slice(0, 500) || 'InstalaÄŤnĂ­ balĂ­ÄŤek pro tento systĂ©m je pĹ™ipraven.'}
                </p>
              </div>
      <button type="button" className="btn btn-primary" disabled={updaterBusy || buildRunning || !updaterInstallSupported} onClick={() => void handleInstallLauncherUpdate()}>
                {updaterBusy ? (updaterProgress ?? 'Aktualizujiâ€¦') : updaterInstallSupported ? 'Aktualizovat' : 'PouĹľĂ­t instalĂˇtor'}
              </button>
              <button type="button" className="btn" onClick={() => void handleOpenReleaseUrl(launcherUpdate.htmlUrl)}>InstalĂˇtor / podrobnosti</button>
              <button type="button" className="btn" onClick={() => setLauncherUpdateDismissed(true)}>
                PozdÄ›ji
              </button>
            </section>
            {updaterError && <p role="alert" className="field-hint" style={{ color: 'var(--danger, #f88)' }}>{updaterError} <button type="button" className="btn" onClick={() => void handleCheckSignedUpdate(true)}>Zkusit znovu</button></p>}
          </div>
        )}

        <div className="viewport-scroll">
          {activeTab === 'home' && (
            <HomeView
              loading={loading}
              error={loadError}
              config={config}
              server={server}
              devStatus={devStatus}
              versions={snapshot?.versions ?? []}
              changelog={snapshot?.changelog ?? null}
              lastUpdates={updates}
              checkingUpdates={checkingUpdates}
              buildRunning={buildRunning}
              buildStatus={buildStatus}
              onSelectSource={handleSelectSource}
              onCheckUpdates={() => { void handleCheckUpdates(true, false); void handleCheckSignedUpdate(true); }}
              onBuildBranch={handleBuildBranch}
              onDownloadRelease={(release) => void handleDownloadRelease(release)}
              onGoToVersions={() => setActiveTab('versions')}
              onOpenReleaseUrl={handleOpenReleaseUrl}
              onApplyPreset={(preset) => {
                void handleSaveConfig({
                  ...config,
                  port: preset.port,
                  defaultProfileId: preset.profileId,
                  profileMode: preset.profileId === 'system' ? 'system' : 'isolated',
                  benchmarkUnboundedFps: preset.benchmarkUnboundedFps,
                  benchmarkDisableVsync: preset.benchmarkDisableVsync,
                  benchmarkWindowSize: preset.benchmarkWindowSize,
                  friendMode: preset.friendMode,
                  developerMode: preset.developerMode,
                });
              }}
              onRetry={() => void loadSnapshot()}
            />
          )}

          {activeTab === 'versions' && (
            <VersionsView
              loading={loading}
              config={config}
              versions={snapshot?.versions ?? []}
              server={server}
              storage={
                snapshot?.storage ?? {
                  versionsBytes: 0,
                  gitCacheBytes: 0,
                  versionCount: 0,
                  unpinnedDeletableCount: 0,
                }
              }
              updates={updates}
              checkingUpdates={checkingUpdates}
              buildRunning={buildRunning}
              downloadProgress={downloadProgress}
              importingZip={importingZip}
              onImportZip={handleImportZip}
              onImportBundle={() => void handleImportBundle()}
              onExportBundle={(ver) => void handleExportBundle(ver)}
              onActivateVersion={(id) => void handleSelectSource(`version:${id}`)}
              onTogglePinVersion={handleTogglePinVersion}
              onUpdateVersionMeta={handleUpdateVersionMeta}
              onSaveConfig={handleSaveConfig}
              onReinstallVersion={(ver) => void handleReinstallVersion(ver)}
              onRequestUninstallVersion={(ver) =>
                setPendingConfirm({ kind: 'uninstall', item: ver })
              }
              onCreateShortcut={(ver) => void handleCreateShortcut(ver)}
              onRequestCleanupUnpinned={() =>
                setPendingConfirm({
                  kind: 'cleanupUnpinned',
                  count: snapshot?.storage.unpinnedDeletableCount ?? 0,
                })
              }
              onCheckUpdates={(force) => void handleCheckUpdates(force)}
              onBuildBranch={handleBuildBranch}
              onToggleTrackBranch={handleToggleTrackBranch}
              onDownloadRelease={handleDownloadRelease}
              onBuildTag={(rel) => void handleBuildTag(rel)}
              onOpenReleaseUrl={handleOpenReleaseUrl}
              onOpenVersionsFolder={() => handleOpenFolder('versions')}
            />
          )}

          {activeTab === 'storage' && (
            <StorageView
              config={config}
              versions={snapshot?.versions ?? []}
              server={server}
              storage={
                snapshot?.storage ?? {
                  versionsBytes: 0,
                  gitCacheBytes: 0,
                  versionCount: 0,
                  unpinnedDeletableCount: 0,
                }
              }
              updates={updates}
              buildRunning={buildRunning}
              dataDir={snapshot?.dataDir ?? ''}
              onVerifyIntegrity={handleVerifyIntegrity}
              onCreateManifest={handleCreateManifest}
              onReinstallVersion={(ver) => void handleReinstallVersion(ver)}
              onRequestUninstallVersion={(ver) =>
                setPendingConfirm({ kind: 'uninstall', item: ver })
              }
              onBuildBranch={handleBuildBranch}
              onClearGitCache={(mode) => void handleClearGitCache(mode)}
              onOpenFolder={handleOpenFolder}
            />
          )}

          {activeTab === 'benchmarks' && !config.friendMode && (
            <BenchmarksView
              savedRuns={benchmarks}
              onRefresh={() => void loadSnapshot({ silent: true })}
              onError={showError}
            />
          )}

          {activeTab === 'backups' && (
            <BackupsView
              loading={loading}
              error={loadError}
              backups={snapshot?.backups ?? []}
              dataDir={snapshot?.dataDir ?? ''}
              onImportBackup={handleImportBackup}
              onExportBackup={handleExportBackup}
              onSetBackupLabel={(id, label) => void handleSetBackupLabel(id, label)}
              onRequestDeleteBackup={(entry) =>
                setPendingConfirm({ kind: 'backup', item: entry })
              }
              onOpenBackupsFolder={() => handleOpenFolder('backups')}
              onRetry={() => void loadSnapshot()}
            />
          )}

          {activeTab === 'settings' && (
            <SettingsView
              config={config}
              effectivePort={effectivePort}
              browsers={
                snapshot?.browsers ?? {
                  chromePath: null,
                  edgePath: null,
                  platform: 'windows',
                  stageNote: null,
                }
              }
              devStatus={devStatus}
              firstInstalledVersionId={snapshot?.versions[0]?.id ?? null}
              buildRunning={buildRunning}
              dataDir={snapshot?.dataDir ?? ''}
              isolatedProfileDir={snapshot?.isolatedProfileDir ?? ''}
              launcherVersion={snapshot?.launcherVersion ?? 'â€”'}
              launcherUpdate={launcherUpdate}
              launcherUpdaterError={updaterError}
              checkingUpdates={checkingUpdates}
              onSaveConfig={handleSaveConfig}
              onPickDevRepo={handlePickDevRepo}
              onPickCustomBrowser={handlePickCustomBrowser}
              onRefreshDevStatus={() => void loadSnapshot({ silent: true })}
              onBuildDev={handleBuildDev}
              onCancelBuild={handleCancelBuild}
              onExportDiagnostics={handleExportDiagnostics}
              onExportConfig={() => void handleExportConfig()}
              onImportConfig={() => void handleImportConfig()}
              onReopenWizard={() => setWizardManualOpen(true)}
              onOpenFolder={handleOpenFolder}
              onCheckUpdates={() => { void handleCheckUpdates(true, false); void handleCheckSignedUpdate(true); }}
            />
          )}

    </div>

        <LogDrawer
          open={logsOpen}
          logs={logs}
          onClear={handleClearLogs}
          onExportLogs={() => {
            void (async () => {
              try {
                const dest = await saveDialog({
                  title: 'Exportovat logy launcheru',
                  defaultPath: 'tideland-launcher-logs.txt',
                  filters: [{ name: 'TextovĂ˝ log', extensions: ['txt', 'log'] }],
                });
                if (!dest) return;
                await launcherApi.exportLogs(dest);
                setBanner({ kind: 'success', text: 'Logy byly exportovĂˇny.' });
              } catch (err) {
                showError(err);
              }
            })();
          }}
          onClose={() => setLogsOpen(false)}
        />

        <ActionDock
          config={config}
          browsers={
            snapshot?.browsers ?? {
              chromePath: null,
              edgePath: null,
              platform: 'windows',
              stageNote: null,
            }
          }
          effectivePort={effectivePort}
          server={server}
          devStatus={devStatus}
          activeVersionExists={activeVersionExists}
          updateAvailableBranch={
            (() => {
              const av = (snapshot?.versions ?? []).find(
                (v) => `version:${v.id}` === config.activeSource
              );
              if (!av?.branch) return null;
              const u = updates?.branchUpdates.find((b) => b.branch === av.branch);
              if (!u) return null;
              const isAhead =
                u.updateAvailable ||
                (Boolean(av.commitSha) &&
                  Boolean(u.remoteSha) &&
                  !u.remoteSha.startsWith(av.commitSha!) &&
                  !av.commitSha!.startsWith(u.remoteSha));
              return isAhead ? u.branch : null;
            })()
          }
          buildRunning={buildRunning}
          buildStatus={buildStatus}
          downloadProgress={downloadProgress}
          launching={launching}
          logsOpen={logsOpen}
          errorLogCount={errorLogCount}
          totalLogCount={logs.length}
          onToggleLogs={() => setLogsOpen((o) => !o)}
          onSwitchProfileMode={handleSwitchProfileMode}
          onPlay={handlePlay}
          onInstall={() => setActiveTab('versions')}
          onUpdateBranch={handleBuildBranch}
          onCancelBuild={handleCancelBuild}
          onStopServer={handleStopServer}
        />
      </main>

      <ConfirmModal
        open={pendingConfirm !== null}
        title={
          pendingConfirm?.kind === 'version'
            ? 'Smazat nainstalovanou verzi?'
            : pendingConfirm?.kind === 'uninstall'
              ? 'Odinstalovat verzi?'
              : pendingConfirm?.kind === 'backup'
                ? 'Smazat zĂˇlohu savu?'
                : 'VyÄŤistit starĂ© nepĹ™ipnutĂ© buildy?'
        }
        description={
          pendingConfirm?.kind === 'version'
            ? `Opravdu chcete odstranit build â€ž${pendingConfirm.item.name}â€ś (${pendingConfirm.item.id}) z knihovny verzĂ­? Tato akce je nevratnĂˇ.`
            : pendingConfirm?.kind === 'uninstall'
              ? `Opravdu chcete odinstalovat â€ž${pendingConfirm.item.name}â€ś (${pendingConfirm.item.id})? Pokud zrovna bÄ›ĹľĂ­ na serveru, server bude bezpeÄŤnÄ› zastaven. ZĂˇlohy savĹŻ zĹŻstanou zachovĂˇny.`
              : pendingConfirm?.kind === 'backup'
                ? `Opravdu chcete smazat zĂˇlohu â€ž${pendingConfirm.item.fileName}â€ś?`
                : pendingConfirm
                  ? `OdstranĂ­ se aĹľ ${pendingConfirm.count} nepĹ™ipnutĂ˝ch buildĹŻ (aktivnĂ­ verze ani bÄ›ĹľĂ­cĂ­ server nebudou smazĂˇny).`
                  : ''
        }
        confirmLabel={
          pendingConfirm?.kind === 'cleanupUnpinned'
            ? 'VyÄŤistit'
            : pendingConfirm?.kind === 'uninstall'
              ? 'Odinstalovat'
              : 'Smazat'
        }
        danger
        busy={confirmBusy}
        onConfirm={handleConfirmAction}
        onCancel={() => setPendingConfirm(null)}
      />

      <BranchCleanupModal
        builds={oldBuilds}
        busy={cleaningBuilds}
        onDelete={() => void handleDeleteOldBuilds()}
        onKeep={handleKeepOldBuilds}
        onLater={() => setOldBuilds([])}
      />

      {backupReminder && (
        <div className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="backup-reminder-title">
          <div className="modal-card">
            <h2 id="backup-reminder-title" className="modal-title">{backupReminder.title}</h2>
            <p className="modal-desc">{backupReminder.message}</p>
            <label className="inline-group" style={{ marginBottom: '12px', cursor: 'pointer' }}>
              <input
                type="checkbox"
                checked={suppressBackupReminder}
                onChange={(e) => setSuppressBackupReminder(e.target.checked)}
              />
              <span className="field-hint">JiĹľ nezobrazovat toto upozornÄ›nĂ­</span>
            </label>
            <div className="modal-actions">
              <button
                type="button"
                className="btn"
                onClick={() => {
                  setSuppressBackupReminder(false);
                  setBackupReminder(null);
                }}
              >
                ZruĹˇit
              </button>
              <button
                type="button"
                className="btn btn-sea"
                onClick={() => {
                  const proceed = backupReminder.onProceed;
                  const suppress = suppressBackupReminder;
                  setSuppressBackupReminder(false);
                  setBackupReminder(null);
                  if (suppress && snapshot) {
                    void handleSaveConfig({ ...snapshot.config, autoBackupReminderOnSwitch: false });
                  }
                  void handleImportBackup().then(() => proceed());
                }}
              >
                Importovat zĂˇlohu (.json)
              </button>
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => {
                  const proceed = backupReminder.onProceed;
                  const suppress = suppressBackupReminder;
                  setSuppressBackupReminder(false);
                  setBackupReminder(null);
                  if (suppress && snapshot) {
                    void handleSaveConfig({ ...snapshot.config, autoBackupReminderOnSwitch: false });
                  }
                  proceed();
                }}
              >
                PokraÄŤovat rovnou
              </button>

    </div>

    </div>

    </div>
      )}
      <FirstRunWizard
        open={
          Boolean(snapshot) &&
          (wizardManualOpen ||
            !config.firstRunCompleted ||
            config.termsAcceptedVersion !== CURRENT_TERMS_VERSION)
        }
        config={config}
        dataDir={snapshot?.dataDir ?? ''}
        browsers={
          snapshot?.browsers ?? {
            chromePath: null,
            edgePath: null,
            platform: 'windows',
            stageNote: null,
          }
        }
        onComplete={async (patch) => {
          await handleSaveConfig({ ...config, ...patch });
          setWizardManualOpen(false);
          setActiveTab('home');
        }}
        onOpenDocs={handleOpenReleaseUrl}
      />
    </div>
  );
}

export default App;

```

### T:\Tideland-Launcher\src\main.tsx
```
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import '@fontsource/barlow-condensed/500.css';
import '@fontsource/barlow-condensed/600.css';
import '@fontsource/barlow-condensed/700.css';
import '@fontsource/inter/400.css';
import '@fontsource/inter/500.css';
import '@fontsource/inter/600.css';
import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/500.css';

import './styles/tokens.css';
import './styles/layout.css';
import './styles/components.css';

import App from './App';

const rootEl = document.getElementById('root');
if (rootEl) {
  createRoot(rootEl).render(
    <StrictMode>
      <App />
    </StrictMode>
  );
}

```

### T:\Tideland-Launcher\src\types.ts
```
export interface AppError {
  code: string;
  message: string;
  detail: string;
}

export const CURRENT_TERMS_VERSION = '1.0';

export type BrowserChoice = 'auto' | 'chrome' | 'edge' | 'brave' | 'arc' | 'safari' | 'custom';
export type ProfileMode = 'system' | 'isolated';
export type BenchmarkWindowSize =
  | 'default'
  | '1280x720'
  | '1600x900'
  | '1920x1080'
  | 'maximized';
export type TabId = 'home' | 'versions' | 'storage' | 'benchmarks' | 'backups' | 'settings';

export interface BrowserProfile {
  id: string;
  name: string;
  mode: ProfileMode;
}

export interface LauncherConfig {
  port: number;
  activeSource: string;
  devRepoPath: string | null;
  browserChoice: BrowserChoice;
  customBrowserPath: string | null;
  profileMode: ProfileMode;
  benchmarkUnboundedFps: boolean;
  benchmarkDisableVsync: boolean;
  benchmarkWindowSize: BenchmarkWindowSize;
  autoStopServerOnExit?: boolean;
  trackedBranches: string[];
  autoTrackLatestDev: boolean;
  perChannelPort: boolean;
  friendMode: boolean;
  autoActivateUpdatedBuild?: boolean;
  replaceSameCommitSlot?: boolean;
  lastNpmCiSec?: number | null;
  lastNpmBuildSec?: number | null;
  browserProfiles?: BrowserProfile[];
  defaultProfileId?: string;
  versionPorts?: Record<string, number>;
  versionProfiles?: Record<string, string>;
  minimizeToTrayOnClose?: boolean;
  notifyOnBuildComplete?: boolean;
  developerMode?: boolean;
  launchPresets?: LaunchPreset[];
  autoBackupReminderOnSwitch?: boolean;
  diskLimitGb?: number | null;
  autoCheckIntegrityOnStartup?: boolean;
  autoCleanDebugTarget?: boolean;
  keepOnlyLatestPerBranch?: boolean;
  branchCleanupConfirmed?: boolean;
  firstRunCompleted?: boolean;
  termsAcceptedVersion?: string | null;
  customDataDir?: string | null;
}

export interface LaunchPreset {
  id: string;
  name: string;
  port: number;
  profileId: string;
  benchmarkUnboundedFps: boolean;
  benchmarkDisableVsync: boolean;
  benchmarkWindowSize: BenchmarkWindowSize;
  friendMode: boolean;
  developerMode: boolean;
}

export interface ServerStatus {
  running: boolean;
  port: number | null;
  url: string | null;
  sourceId: string | null;
  sourceLabel: string | null;
  rootDir: string | null;
  startedAt: string | null;
  browserRunning?: boolean;
}

export interface DevRepoStatus {
  configured: boolean;
  valid: boolean;
  repoPath: string | null;
  packageName: string | null;
  packageVersion: string | null;
  gitBranch: string | null;
  gitCommit: string | null;
  hasUncommittedChanges: boolean;
  changedFilesCount: number;
  distReady: boolean;
  distModifiedAt: string | null;
  validationError: string | null;
}

export interface InstalledVersion {
  id: string;
  name: string;
  version: string;
  source: 'zip' | 'github' | 'branch';
  installedAt: string;
  sizeBytes: number;
  distPath: string;
  releaseTag: string | null;
  assetName: string | null;
  branch: string | null;
  commitSha: string | null;
  commitMessage: string | null;
  commitDate?: string | null;
  pinned: boolean;
  releaseNotes: string | null;
  changelogSnapshot: string | null;
  customLabel?: string | null;
  note?: string | null;
  lastPlayedAt?: string | null;
  playCount?: number;
  playtimeSeconds?: number;
  checksumStatus?: string | null;
  sha256?: string | null;
  fileCount?: number | null;
}

export interface GithubReleaseAssetInfo {
  name: string;
  downloadUrl: string;
  sizeBytes: number;
  sha256?: string | null;
}

export interface GithubReleaseInfo {
  tagName: string;
  name: string;
  publishedAt: string | null;
  htmlUrl: string;
  body: string;
  prerelease: boolean;
  zipAsset: GithubReleaseAssetInfo | null;
  statusNote: string;
  installedVersionId: string | null;
}

export interface RemoteBranchInfo {
  name: string;
  commitSha: string;
  shortSha: string;
  isMain: boolean;
}

export interface BranchCommitSummary {
  shortSha: string;
  message: string;
}

export interface CiCheckStatus {
  state: 'success' | 'failure' | 'pending' | 'neutral' | string;
  summary: string;
}

export interface BranchUpdateInfo {
  branch: string;
  remoteSha: string;
  remoteShortSha: string;
  installedVersionId: string | null;
  installedSha: string | null;
  installedShortSha: string | null;
  updateAvailable: boolean;
  notInstalledYet: boolean;
  commitsAhead: number | null;
  newCommits: BranchCommitSummary[];
  ciStatus: CiCheckStatus | null;
}

export interface LauncherUpdateInfo {
  latestTag: string;
  htmlUrl: string;
  updateAvailable: boolean;
  releaseNotes: string;
  installerUrl: string;
}

export interface LauncherUpdaterProgress {
  downloadedBytes: number;
  totalBytes: number | null;
  finished: boolean;
}

export interface UpdateCheckResult {
  checkedAt: string;
  gitAvailable: boolean;
  gitError: string | null;
  remoteBranches: RemoteBranchInfo[];
  branchUpdates: BranchUpdateInfo[];
  releases: GithubReleaseInfo[];
  releasesError: string | null;
  launcherUpdate: LauncherUpdateInfo | null;
  launcherUpdateChecked: boolean;
}

export interface CleanupSummary {
  deletedCount: number;
  freedBytes: number;
}

export interface StorageUsageStats {
  versionsBytes: number;
  gitCacheBytes: number;
  gitCacheRepoBytes?: number;
  gitCacheWorktreeBytes?: number;
  gitCacheNodeModulesBytes?: number;
  saveBackupsBytes?: number;
  browserProfilesBytes?: number;
  totalAppBytes?: number;
  freeDiskBytes?: number | null;
  totalDiskBytes?: number | null;
  versionCount: number;
  unpinnedDeletableCount: number;
}

export interface SavedBenchmarkRun {
  id: string;
  label: string;
  versionTag: string | null;
  savedAt: string;
  data: unknown;
}

export interface IntegrityReport {
  versionId: string;
  ok: boolean;
  hasManifest: boolean;
  checkedCount: number;
  missingFiles: string[];
  corruptedFiles: string[];
}

export interface SaveBackupMetadata {
  seed: number | null;
  saveVersion: number | null;
  worldGeneration: number | null;
  worldRevision: number | null;
  savedAtLabel: string | null;
  structureCount: number | null;
  recognizedTidelandSave: boolean;
}

export interface SaveBackupEntry {
  id: string;
  fileName: string;
  sizeBytes: number;
  modifiedAt: string;
  metadata: SaveBackupMetadata;
  label?: string | null;
}

export interface BrowserDetection {
  chromePath: string | null;
  edgePath: string | null;
  bravePath?: string | null;
  arcPath?: string | null;
  safariPath?: string | null;
  platform: string;
  stageNote: string | null;
}

export type ChangelogCategory = 'added' | 'fixed' | 'changed' | 'perf' | 'other';

export type InlineToken =
  | { kind: 'text'; text: string }
  | { kind: 'bold'; text: string }
  | { kind: 'code'; text: string }
  | { kind: 'link'; text: string; url: string };

export interface ChangelogItem {
  category: ChangelogCategory;
  tokens: InlineToken[];
}

export interface ChangelogSection {
  title: string;
  date: string | null;
  items: ChangelogItem[];
}

export interface StructuredChangelog {
  sourceLabel: string;
  sections: ChangelogSection[];
  truncated: boolean;
}

export interface LogEntry {
  id: number;
  timestamp: string;
  level: 'info' | 'warn' | 'error' | 'build' | string;
  message: string;
}

export interface BuildStatusEvent {
  running: boolean;
  success: boolean | null;
  cancelled: boolean;
  exitCode: number | null;
  message: string;
  step?: number;
  totalSteps?: number;
  phase?: 'git' | 'deps' | 'build' | 'install' | string;
  startedAtMs?: number;
  estimatedTotalSec?: number;
  percent?: number | null;
  installedVersionId?: string;
  installedVersionName?: string;
}

export interface DownloadProgressEvent {
  tagName: string;
  assetName: string;
  downloadedBytes: number;
  totalBytes: number | null;
  percent: number | null;
  speedBytesPerSec?: number | null;
  phase: 'downloading' | 'extracting' | 'done' | string;
}

export interface BrowserLaunchResult {
  browserName: string;
  executablePath: string;
  url: string;
  profileMode: ProfileMode;
  benchmarkUnboundedFps: boolean;
  benchmarkDisableVsync: boolean;
  benchmarkWindowSize: BenchmarkWindowSize;
  pid: number;
}

export interface LauncherSnapshot {
  launcherVersion: string;
  config: LauncherConfig;
  effectivePort: number;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  versions: InstalledVersion[];
  backups: SaveBackupEntry[];
  browsers: BrowserDetection;
  changelog: StructuredChangelog | null;
  buildRunning: boolean;
  dataDir: string;
  isolatedProfileDir: string;
  storage: StorageUsageStats;
  lastUpdates: UpdateCheckResult | null;
  configWarning: string | null;
}

export interface BundleExportResult {
  path: string;
  sizeBytes: number;
  sha256: string;
}

export interface VersionDiffReport {
  idA: string;
  idB: string;
  addedFiles: string[];
  removedFiles: string[];
  changedFiles: string[];
  sizeBytesA: number;
  sizeBytesB: number;
  sizeDeltaBytes: number;
  fileCountA: number;
  fileCountB: number;
  installedAtA: string;
  installedAtB: string;
  commitShaA: string | null;
  commitShaB: string | null;
}

```

### T:\Tideland-Launcher\src\api\launcher.ts
```
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppError,
  BrowserLaunchResult,
  BuildStatusEvent,
  CleanupSummary,
  DevRepoStatus,
  DownloadProgressEvent,
  GithubReleaseInfo,
  InstalledVersion,
  IntegrityReport,
  LauncherConfig,
  LauncherSnapshot,
  LauncherUpdateInfo,
  LauncherUpdaterProgress,
  LogEntry,
  RemoteBranchInfo,
  SaveBackupEntry,
  SavedBenchmarkRun,
  ServerStatus,
  StructuredChangelog,
  UpdateCheckResult,
} from '../types';

export function normalizeAppError(err: unknown): AppError {
  if (err && typeof err === 'object' && 'message' in err && 'code' in err) {
    const typed = err as Partial<AppError>;
    return {
      code: String(typed.code ?? 'UNKNOWN'),
      message: String(typed.message ?? 'NeznĂˇmĂˇ chyba launcheru.'),
      detail: String(typed.detail ?? ''),
    };
  }
  if (err instanceof Error) {
    return {
      code: 'FRONTEND_ERROR',
      message: err.message,
      detail: err.stack ?? err.message,
    };
  }
  return {
    code: 'UNKNOWN',
    message: typeof err === 'string' ? err : 'Operace se nezdaĹ™ila.',
    detail: String(err),
  };
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  const mb = kb / 1024;
  if (mb < 1024) return `${mb.toFixed(1)} MB`;
  return `${(mb / 1024).toFixed(2)} GB`;
}

export const launcherApi = {
  canUpdateLauncher: () => invoke<boolean>('can_update_launcher_cmd'),
  checkSignedLauncherUpdate: () => invoke<LauncherUpdateInfo | null>('check_signed_launcher_update_cmd'),
  installSignedLauncherUpdate: () => invoke<void>('install_signed_launcher_update_cmd'),
  onLauncherUpdateProgress: (handler: (progress: LauncherUpdaterProgress) => void) =>
    listen<LauncherUpdaterProgress>('launcher-update-progress', (event) => handler(event.payload)),
  getSnapshot: () => invoke<LauncherSnapshot>('get_launcher_snapshot'),
  updateConfig: (config: LauncherConfig) =>
    invoke<LauncherConfig>('update_config', { config }),
  selectDevRepo: (path: string) =>
    invoke<DevRepoStatus>('select_dev_repo', { path }),
  refreshDevStatus: () => invoke<DevRepoStatus>('refresh_dev_status'),
  triggerDevBuild: () => invoke<void>('trigger_dev_build'),
  cancelBuild: () => invoke<void>('cancel_build'),
  listRemoteBranches: () =>
    invoke<RemoteBranchInfo[]>('list_remote_branches_cmd'),
  checkUpdates: (force: boolean, checkLauncherUpdate = true) =>
    invoke<UpdateCheckResult>('check_updates_cmd', { force, checkLauncherUpdate }),
  buildBranchSnapshot: (branch: string) =>
    invoke<void>('build_branch_snapshot_cmd', { branch }),
  buildTagSnapshot: (tag: string, releaseName: string, releaseNotes: string | null) =>
    invoke<void>('build_tag_snapshot_cmd', { tag, releaseName, releaseNotes }),
  startServerOnly: () => invoke<ServerStatus>('start_server_only'),
  stopServer: () => invoke<ServerStatus>('stop_server'),
  launchGame: () => invoke<BrowserLaunchResult>('launch_game'),
  listVersions: () => invoke<InstalledVersion[]>('list_versions_cmd'),
  importZipVersion: (zipPath: string, customName: string | null) =>
    invoke<InstalledVersion>('import_zip_version', { zipPath, customName }),
  setVersionPinned: (id: string, pinned: boolean) =>
    invoke<InstalledVersion>('set_version_pinned_cmd', { id, pinned }),
  updateVersionMeta: (id: string, customLabel: string | null, note: string | null) =>
    invoke<InstalledVersion>('update_version_meta_cmd', { id, customLabel, note }),
  previewBranchCleanup: () => invoke<InstalledVersion[]>('preview_branch_cleanup_cmd'),
  confirmBranchCleanup: (ids: string[]) =>
    invoke<CleanupSummary>('confirm_branch_cleanup_cmd', { ids }),
  cleanupUnpinnedVersions: () =>
    invoke<CleanupSummary>('cleanup_unpinned_versions_cmd'),
  fetchGithubReleases: () =>
    invoke<GithubReleaseInfo[]>('fetch_github_releases_cmd'),
  downloadGithubRelease: (params: {
    tagName: string;
    releaseName: string;
    assetName: string;
    downloadUrl: string;
    releaseNotes: string | null;
    expectedSha256?: string | null;
    expectedSizeBytes?: number;
  }) => invoke<InstalledVersion>('download_github_release_cmd', params),
  deleteVersion: (id: string) => invoke<void>('delete_version_cmd', { id }),
  verifyVersionIntegrity: (id: string) =>
    invoke<IntegrityReport>('verify_version_integrity_cmd', { id }),
  createBaselineManifest: (id: string) =>
    invoke<IntegrityReport>('create_baseline_manifest_cmd', { id }),
  reinstallVersion: (id: string, zipPath: string | null) =>
    invoke<void>('reinstall_version_cmd', { id, zipPath }),
  uninstallVersion: (id: string, stopServerIfRunning: boolean) =>
    invoke<void>('uninstall_version_cmd', { id, stopServerIfRunning }),
  clearGitCache: (mode: 'worktree' | 'all') =>
    invoke<void>('clear_git_cache_cmd', { mode }),
  listBackups: () => invoke<SaveBackupEntry[]>('list_backups_cmd'),
  importBackup: (sourcePath: string) =>
    invoke<SaveBackupEntry>('import_backup_cmd', { sourcePath }),
  setBackupLabel: (id: string, label: string | null) =>
    invoke<void>('set_backup_label_cmd', { id, label }),
  exportVersionBundle: (versionId: string, destZipPath: string) =>
    invoke<import('../types').BundleExportResult>('export_version_bundle_cmd', {
      versionId,
      destZipPath,
    }),
  importVersionBundle: (bundleZipPath: string) =>
    invoke<InstalledVersion>('import_version_bundle_cmd', { bundleZipPath }),
  compareVersions: (idA: string, idB: string) =>
    invoke<import('../types').VersionDiffReport>('compare_versions_cmd', { idA, idB }),
  exportLogs: (destPath: string) => invoke<void>('export_logs_cmd', { destPath }),
  validateDataDir: (path: string) =>
    invoke<{ valid: boolean; path: string; freeBytes: number | null; error: string | null }>(
      'validate_data_dir_cmd',
      { path }
    ),
  exportBackup: (id: string, destPath: string) =>
    invoke<void>('export_backup_cmd', { id, destPath }),
  deleteBackup: (id: string) => invoke<void>('delete_backup_cmd', { id }),
  readBenchmarkJson: (path: string) =>
    invoke<unknown>('read_benchmark_json_cmd', { path }),
  listBenchmarks: () => invoke<SavedBenchmarkRun[]>('list_benchmarks_cmd'),
  saveBenchmarkRun: (label: string, versionTag: string | null, data: unknown) =>
    invoke<SavedBenchmarkRun>('save_benchmark_cmd', { label, versionTag, data }),
  deleteBenchmarkRun: (id: string) =>
    invoke<void>('delete_benchmark_cmd', { id }),
  exportDiagnostics: (destPath: string) =>
    invoke<void>('export_diagnostics_cmd', { destPath }),
  createDesktopShortcut: (versionId: string) =>
    invoke<string>('create_desktop_shortcut_cmd', { versionId }),
  exportConfig: (destPath: string) =>
    invoke<void>('export_config_cmd', { destPath }),
  importConfig: (sourcePath: string) =>
    invoke<LauncherConfig>('import_config_cmd', { sourcePath }),
  openFolder: (
    target: 'data' | 'backups' | 'versions' | 'gitCache' | 'isolatedProfile' | 'browserProfiles' | 'devRepo'
  ) => invoke<void>('open_folder', { target }),
  openReleaseUrl: (url: string) => invoke<void>('open_release_url', { url }),
  getHeroBackdrop: () => invoke<string | null>('get_hero_backdrop'),
  fetchDiffPreview: (url: string) => invoke<string>('fetch_diff_preview', { url }),
  getLogs: () => invoke<LogEntry[]>('get_logs'),
  clearLogs: () => invoke<void>('clear_logs'),
  parseReleaseNotes: (tag: string, body: string) =>
    invoke<StructuredChangelog>('parse_release_notes', { tag, body }),

  onLog: (cb: (entry: LogEntry) => void): Promise<UnlistenFn> =>
    listen<LogEntry>('launcher-log', (e) => cb(e.payload)),
  onBuildStatus: (cb: (ev: BuildStatusEvent) => void): Promise<UnlistenFn> =>
    listen<BuildStatusEvent>('build-status', (e) => cb(e.payload)),
  onDownloadProgress: (
    cb: (ev: DownloadProgressEvent) => void
  ): Promise<UnlistenFn> =>
    listen<DownloadProgressEvent>('download-progress', (e) => cb(e.payload)),
};

```

### T:\Tideland-Launcher\src\components\ActionDock.tsx
```
import { useEffect, useState } from 'react';
import type {
  BrowserDetection,
  BuildStatusEvent,
  DevRepoStatus,
  DownloadProgressEvent,
  LauncherConfig,
  ProfileMode,
  ServerStatus,
} from '../types';
import { browserChoices, detectedBrowserName } from '../utils/platform';

interface ActionDockProps {
  config: LauncherConfig;
  browsers: BrowserDetection;
  effectivePort: number;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  activeVersionExists: boolean;
  updateAvailableBranch: string | null;
  buildRunning: boolean;
  buildStatus: BuildStatusEvent | null;
  downloadProgress: DownloadProgressEvent | null;
  launching: boolean;
  logsOpen: boolean;
  errorLogCount: number;
  totalLogCount: number;
  onToggleLogs: () => void;
  onSwitchProfileMode: (mode: ProfileMode) => void;
  onPlay: () => void;
  onInstall: () => void;
  onUpdateBranch: (branch: string) => void;
  onCancelBuild: () => void;
  onStopServer: () => void;
}

export function ActionDock({
  config,
  browsers,
  effectivePort,
  server,
  devStatus,
  activeVersionExists,
  updateAvailableBranch,
  buildRunning,
  buildStatus,
  downloadProgress,
  launching,
  logsOpen,
  errorLogCount,
  totalLogCount,
  onToggleLogs,
  onSwitchProfileMode,
  onPlay,
  onUpdateBranch,
  onCancelBuild,
  onStopServer,
}: ActionDockProps) {
  const [elapsedSec, setElapsedSec] = useState(0);

  useEffect(() => {
    if (!buildRunning || !buildStatus?.startedAtMs) {
      setElapsedSec(0);
      return;
    }
    const update = () => {
      setElapsedSec(Math.max(0, Math.floor((Date.now() - buildStatus.startedAtMs!) / 1000)));
    };
    update();
    const timer = window.setInterval(update, 1000);
    return () => window.clearInterval(timer);
  }, [buildRunning, buildStatus?.startedAtMs]);

  const devMode = config.developerMode ?? false;
  const isReady =
    config.activeSource === 'dev'
      ? !config.friendMode && devStatus.valid && devStatus.distReady
      : activeVersionExists;

  const chosenBrowser = browserChoices(browsers).find(([id]) => id === config.browserChoice)?.[1];
  const systemProfileLabel =
    config.browserChoice === 'custom'
      ? 'VlastnĂ­ prohlĂ­ĹľeÄŤ'
      : config.browserChoice === 'auto' || !chosenBrowser
        ? (detectedBrowserName(browsers) ?? 'VĂ˝chozĂ­ prohlĂ­ĹľeÄŤ').replace(
            /^(Google|Microsoft) /,
            'SystĂ©movĂ˝ '
          )
        : `SystĂ©movĂ˝ ${chosenBrowser}`;

  const nextProfile: ProfileMode =
    config.profileMode === 'system' ? 'isolated' : 'system';

  return (
    <footer className="action-dock">
      <div className="dock-left">
        {devMode && (
          <>
            <button
              type="button"
              className="btn"
              title="PĹ™epnout reĹľim profilu prohlĂ­ĹľeÄŤe"
              onClick={() => onSwitchProfileMode(nextProfile)}
            >
              <span>Profil:</span>
              <strong style={{ color: 'var(--sea)' }}>
                {config.profileMode === 'system' ? systemProfileLabel : 'OddÄ›lenĂ˝ profil'}
              </strong>
            </button>
            <span className="badge badge-sea" title="LokĂˇlnĂ­ port pro localStorage savy">
              127.0.0.1:{effectivePort}
            </span>
          </>
        )}

        {buildRunning && (
          <div className="inline-group">
            <div className="progress-track" aria-label="PrĹŻbÄ›h sestavenĂ­">
              <div
                className={`progress-fill ${
                  buildStatus?.step && buildStatus?.totalSteps ? '' : 'progress-indeterminate'
                }`}
                style={
                  buildStatus?.step && buildStatus?.totalSteps
                    ? {
                        width: `${Math.round(
                          (buildStatus.step / buildStatus.totalSteps) * 100
                        )}%`,
                      }
                    : undefined
                }
              />
            </div>
            <span className="field-hint">
              {buildStatus?.message ?? 'Sestavuji buildâ€¦'}
              {buildStatus?.startedAtMs ? ` (${elapsedSec} s` : ''}
              {buildStatus?.startedAtMs && buildStatus?.estimatedTotalSec
                ? elapsedSec > buildStatus.estimatedTotalSec
                  ? ' Â· dokonÄŤujiâ€¦)'
                  : ` / ~${buildStatus.estimatedTotalSec} s)`
                : buildStatus?.startedAtMs
                  ? ')'
                  : ''}
              {buildStatus?.percent != null ? ` Â· ${buildStatus.percent} %` : ''}
            </span>
          </div>
        )}

        {!buildRunning && server.running && (
          <span className={`badge ${server.browserRunning ? 'badge-sea' : ''}`}>
            {server.browserRunning ? 'Hra bÄ›ĹľĂ­' : 'BÄ›ĹľĂ­ jen server'}
          </span>
        )}

        {!buildRunning && downloadProgress && downloadProgress.phase !== 'done' && (
          <div className="inline-group">
            <div className="progress-track" aria-label="PrĹŻbÄ›h stahovĂˇnĂ­">
              <div
                className={`progress-fill ${
                  downloadProgress.percent === null ? 'progress-indeterminate' : ''
                }`}
                style={
                  downloadProgress.percent !== null
                    ? { width: `${downloadProgress.percent}%` }
                    : undefined
                }
              />
            </div>
            <span className="field-hint">
              {downloadProgress.phase === 'extracting'
                ? `Rozbaluji ${downloadProgress.tagName}â€¦`
                : `Stahuji ${downloadProgress.tagName}${
                    downloadProgress.percent !== null ? ` â€” ${downloadProgress.percent} %` : ''
                  }${
                    downloadProgress.totalBytes
                      ? ` (${(downloadProgress.downloadedBytes / (1024 * 1024)).toFixed(1)} / ${(
                          downloadProgress.totalBytes /
                          (1024 * 1024)
                        ).toFixed(1)} MB)`
                      : ''
                  }${
                    downloadProgress.speedBytesPerSec
                      ? ` Â· ${(downloadProgress.speedBytesPerSec / (1024 * 1024)).toFixed(1)} MB/s`
                      : ''
                  }`}
            </span>
          </div>
        )}
      </div>

      <div className="dock-right">
        {(devMode || errorLogCount > 0) && (
          <button
            type="button"
            className={`btn ${logsOpen ? 'btn-sea' : ''}`}
            onClick={onToggleLogs}
          >
            <span>Logy ({totalLogCount})</span>
            {errorLogCount > 0 && <span className="badge badge-error">{errorLogCount}</span>}
          </button>
        )}

        {buildRunning ? (
          <button type="button" className="btn-play is-stop" onClick={onCancelBuild}>
            ZRUĹ IT
          </button>
        ) : server.running ? (
          <>
            <button type="button" className="btn" onClick={onPlay}>
              OtevĹ™Ă­t hru
            </button>
            <button type="button" className="btn-play is-stop" onClick={onStopServer}>
              VYPNOUT
            </button>
          </>
        ) : !isReady ? (
          <button
            type="button"
            className="btn-play"
            disabled
            title="Nejprve nainstalujte nebo vyberte verzi hry"
          >
            HRĂT
          </button>
        ) : updateAvailableBranch ? (
          <>
            <button type="button" className="btn" disabled={launching} onClick={onPlay}>
              HrĂˇt bez aktualizace
            </button>
            <button
              type="button"
              className="btn-play"
              onClick={() => onUpdateBranch(updateAvailableBranch)}
            >
              AKTUALIZOVAT
            </button>
          </>
        ) : (
          <button
            type="button"
            className="btn-play"
            disabled={launching}
            onClick={onPlay}
          >
            {launching ? 'SPOUĹ TĂŤMâ€¦' : 'HRĂT'}
          </button>
        )}
      </div>
    </footer>
  );
}

```

### T:\Tideland-Launcher\src\components\BackupsView.tsx
```
import { useState } from 'react';
import { formatBytes } from '../api/launcher';
import type { SaveBackupEntry } from '../types';

interface BackupsViewProps {
  loading: boolean;
  error: string | null;
  backups: SaveBackupEntry[];
  dataDir: string;
  onImportBackup: () => void;
  onExportBackup: (entry: SaveBackupEntry) => void;
  onSetBackupLabel: (id: string, label: string | null) => void;
  onRequestDeleteBackup: (entry: SaveBackupEntry) => void;
  onOpenBackupsFolder: () => void;
  onRetry: () => void;
}

const EXPORT_SNIPPET = "copy(localStorage.getItem('tideland:save:v1:slot:1'))";

export function BackupsView({
  loading,
  error,
  backups,
  dataDir,
  onImportBackup,
  onExportBackup,
  onSetBackupLabel,
  onRequestDeleteBackup,
  onOpenBackupsFolder,
  onRetry,
}: BackupsViewProps) {
  const [copied, setCopied] = useState(false);
  const [editingLabelId, setEditingLabelId] = useState<string | null>(null);
  const [labelDraft, setLabelDraft] = useState('');
  const [filterText, setFilterText] = useState('');

  const backupsDirDisplay = dataDir
    ? `${dataDir}${dataDir.includes('/') ? '/' : '\\'}save-backups`
    : 'save-backups';

  const handleCopySnippet = async () => {
    try {
      await navigator.clipboard.writeText(EXPORT_SNIPPET);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // Clipboard might fail in restricted environments.
    }
  };

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Savy &amp; ZĂˇlohy</h1>
          <p className="view-subtitle">
            BezpeÄŤnĂˇ sprĂˇva exportovanĂ˝ch <code>.json</code> savĹŻ v{' '}
            <code>{backupsDirDisplay}</code>.
          </p>
        </div>
        <div className="inline-group">
          <button type="button" className="btn" onClick={onOpenBackupsFolder}>
            OtevĹ™Ă­t sloĹľku zĂˇloh
          </button>
          <button type="button" className="btn btn-sea" onClick={onImportBackup}>
            + Importovat .json zĂˇlohu
          </button>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">Jak vyexportovat save z veĹ™ejnĂ© v0.20</h2>
            <span className="field-hint">
              Launcher nikdy nesahĂˇ pĹ™Ă­mo na zamÄŤenou databĂˇzi LevelDB v bÄ›ĹľĂ­cĂ­m Chromu. Save si
              bezpeÄŤnÄ› zkopĂ­ruj pĹ™es vĂ˝vojĂˇĹ™skou konzoli prohlĂ­ĹľeÄŤe (F12 â†’ Console):
            </span>
          </div>
        </div>

        <div className="code-copy-box">
          <code>{EXPORT_SNIPPET}</code>
          <button type="button" className="btn btn-sea" onClick={handleCopySnippet}>
            {copied ? 'ZkopĂ­rovĂˇno!' : 'KopĂ­rovat pĹ™Ă­kaz'}
          </button>
        </div>

        <p className="field-hint" style={{ margin: '8px 0 0' }}>
          Pro sloty 2 aĹľ 5 staÄŤĂ­ v pĹ™Ă­kazu zmÄ›nit koncovĂ© ÄŤĂ­slo (napĹ™.{' '}
          <code>tideland:save:v1:slot:2</code>), vloĹľit obsah do souboru <code>save.json</code> a
          naimportovat ho sem. <strong>PoznĂˇmka pro v0.21+:</strong> novÄ›jĹˇĂ­ verze hry uĹľ majĂ­
          tlaÄŤĂ­tka Export / Import <code>.json</code> pĹ™Ă­mo v menu hry.
        </p>
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">UloĹľenĂ© zĂˇlohy ({backups.length})</h2>
        </div>

        {loading ? (
          <div className="loading-state">
            <strong>NaÄŤĂ­tĂˇm seznam zĂˇloh savĹŻâ€¦</strong>
          </div>
        ) : error ? (
          <div className="banner banner-error">
            <span>{error}</span>
            <button type="button" className="btn" onClick={onRetry}>
              Zkusit znovu
            </button>
          </div>
        ) : backups.length === 0 ? (
          <div className="empty-state">
            <strong>ZatĂ­m nemĂˇte ĹľĂˇdnĂ© uloĹľenĂ© zĂˇlohy savĹŻ</strong>
            <span>
              Naimportujte existujĂ­cĂ­ <code>.json</code> export savu pĹ™es tlaÄŤĂ­tko â€ž+ Importovat
              .json zĂˇlohuâ€ś.
            </span>
          </div>
        ) : (
          <>
          <div style={{ marginBottom: '10px' }}>
            <input
              type="text"
              className="input"
              placeholder="Filtrovat podle nĂˇzvu, ĹˇtĂ­tku nebo verze (napĹ™. v20)â€¦"
              value={filterText}
              onChange={(e) => setFilterText(e.target.value)}
            />
          </div>
          <div className="item-list">
            {backups
              .filter((item) => {
                const q = filterText.trim().toLowerCase();
                if (!q) return true;
                return (
                  item.fileName.toLowerCase().includes(q) ||
                  (item.label ?? '').toLowerCase().includes(q) ||
                  (item.metadata.saveVersion !== null && `v${item.metadata.saveVersion}`.includes(q))
                );
              })
              .map((item) => (
              <div key={item.id} className="list-row">
                <div className="list-row-main">
                  <div className="list-row-title">
                    <span>{item.fileName}</span>
                    {item.metadata.recognizedTidelandSave ? (
                      <span className="badge badge-success">Tideland Save</span>
                    ) : (
                      <span className="badge">ObecnĂ˝ JSON</span>
                    )}
                    {item.metadata.seed !== null && (
                      <span className="badge badge-sea">Seed: {item.metadata.seed}</span>
                    )}
                    {item.metadata.worldRevision !== null && (
                      <span className="badge">Revize svÄ›ta: {item.metadata.worldRevision}</span>
                    )}
                  </div>
                  <div className="list-row-sub">
                    <span>Velikost: {formatBytes(item.sizeBytes)}</span>
                    <span>Soubor upraven: {item.modifiedAt}</span>
                    {item.metadata.saveVersion !== null && (
                      <span>FormĂˇt savu v{item.metadata.saveVersion}</span>
                    )}
                    {item.metadata.structureCount !== null && (
                      <span>Staveb: {item.metadata.structureCount}</span>
                    )}
                    {item.metadata.savedAtLabel && (
                      <span>UloĹľeno ve hĹ™e: {item.metadata.savedAtLabel}</span>
                    )}
                    {item.label && <span className="badge badge-sea">{item.label}</span>}
                  </div>
                  {editingLabelId === item.id && (
                    <div className="inline-group" style={{ marginTop: '6px' }}>
                      <input
                        type="text"
                        className="input"
                        placeholder="Ĺ tĂ­tek (napĹ™. v0.20 pĹ™ed updatem)â€¦"
                        value={labelDraft}
                        onChange={(e) => setLabelDraft(e.target.value)}
                      />
                      <button
                        type="button"
                        className="btn btn-sea"
                        onClick={() => {
                          onSetBackupLabel(item.id, labelDraft.trim() || null);
                          setEditingLabelId(null);
                        }}
                      >
                        UloĹľit
                      </button>
                      <button
                        type="button"
                        className="btn"
                        onClick={() => setEditingLabelId(null)}
                      >
                        ZruĹˇit
                      </button>
                    </div>
                  )}
                </div>
                <div className="list-row-actions">
                  <button
                    type="button"
                    className="btn"
                    onClick={() => {
                      setEditingLabelId(item.id);
                      setLabelDraft(item.label ?? '');
                    }}
                  >
                    Ĺ tĂ­tek
                  </button>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => onExportBackup(item)}
                  >
                    UloĹľit kopiiâ€¦
                  </button>
                  <button
                    type="button"
                    className="btn btn-danger"
                    onClick={() => onRequestDeleteBackup(item)}
                  >
                    Smazat
                  </button>
                </div>
              </div>
            ))}
          </div>
          </>
        )}
      </section>
    </>
  );
}

```

### T:\Tideland-Launcher\src\components\BenchmarksView.tsx
```
import { useMemo, useState } from 'react';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import { launcherApi } from '../api/launcher';
import type { SavedBenchmarkRun } from '../types';
import { compareBenchmarks, parseBenchmarkMetrics } from '../utils/benchmarkCompare';

interface BenchmarksViewProps {
  savedRuns: SavedBenchmarkRun[];
  onRefresh: () => void;
  onError: (err: unknown) => void;
}

export function BenchmarksView({ savedRuns, onRefresh, onError }: BenchmarksViewProps) {
  const [runA, setRunA] = useState<{ name: string; data: unknown } | null>(null);
  const [runB, setRunB] = useState<{ name: string; data: unknown } | null>(null);
  const [saveLabel, setSaveLabel] = useState('');
  const [saveVersion, setSaveVersion] = useState('');

  const pickFile = async (slot: 'A' | 'B') => {
    try {
      const selected = await openDialog({
        multiple: false,
        title: `Vyberte JSON benchmark (${slot})`,
        filters: [{ name: 'JSON benchmark', extensions: ['json'] }],
      });
      if (!selected || Array.isArray(selected)) return;
      const data = await launcherApi.readBenchmarkJson(selected);
      const name = selected.split(/[\\/]/).pop() ?? selected;
      if (slot === 'A') setRunA({ name, data });
      else setRunB({ name, data });
      if (!saveLabel.trim()) {
        const today = new Date().toISOString().slice(0, 10);
        setSaveLabel(`${name.replace(/\.json$/i, '')} (${today})`);
      }
      if (!saveVersion.trim()) {
        const parsed = parseBenchmarkMetrics(data);
        if (parsed.version) setSaveVersion(parsed.version);
      }
    } catch (err) {
      onError(err);
    }
  };

  const parsedA = useMemo(() => (runA ? parseBenchmarkMetrics(runA.data) : null), [runA]);
  const parsedB = useMemo(() => (runB ? parseBenchmarkMetrics(runB.data) : null), [runB]);
  const comparison = useMemo(
    () => (parsedA && parsedB ? compareBenchmarks(parsedA, parsedB) : null),
    [parsedA, parsedB]
  );

  const handleSaveRun = async (target: { name: string; data: unknown }) => {
    try {
      await launcherApi.saveBenchmarkRun(
        saveLabel.trim() || target.name.replace(/\.json$/i, ''),
        saveVersion.trim() || null,
        target.data
      );
      setSaveLabel('');
      setSaveVersion('');
      onRefresh();
    } catch (err) {
      onError(err);
    }
  };

  const handleDeleteSaved = async (id: string) => {
    try {
      await launcherApi.deleteBenchmarkRun(id);
      onRefresh();
    } catch (err) {
      onError(err);
    }
  };

  // Build SVG trend points for saved runs
  const chartData = useMemo(() => {
    return savedRuns.map((r) => {
      const m = parseBenchmarkMetrics(r.data);
      return {
        id: r.id,
        label: r.label,
        avgFps: m.avgFps,
        low1: m.onePercentLow,
      };
    });
  }, [savedRuns]);

  const maxFps = Math.max(
    60,
    ...chartData.map((d) => Math.max(d.avgFps ?? 0, d.low1 ?? 0))
  );

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Benchmarky &amp; A/B srovnĂˇnĂ­</h1>
          <p className="view-subtitle">
            PorovnĂˇnĂ­ dvou JSON exportĹŻ vĂ˝konu (FPS, 1% low, P95/P99) a historie trendĹŻ.
          </p>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">A/B srovnĂˇnĂ­ souborĹŻ</h2>
          <div className="inline-group">
            <button type="button" className="btn btn-sea" onClick={() => void pickFile('A')}>
              {runA ? `A: ${runA.name}` : 'NaÄŤĂ­st soubor Aâ€¦'}
            </button>
            <button type="button" className="btn btn-sea" onClick={() => void pickFile('B')}>
              {runB ? `B: ${runB.name}` : 'NaÄŤĂ­st soubor Bâ€¦'}
            </button>
          </div>
        </div>

        {comparison && comparison.warnings.length > 0 && (
          <div className="banner banner-warn" style={{ marginBottom: '12px' }}>
            <span>Pozor: {comparison.warnings.join(' Â· ')}</span>
          </div>
        )}

        {comparison ? (
          <div className="item-list">
            {comparison.metrics.map((m) => (
              <div key={m.key} className="list-row">
                <div className="list-row-main">
                  <div className="list-row-title">
                    <span>{m.label}</span>
                    {m.improved === true && <span className="badge badge-success">ZlepĹˇenĂ­</span>}
                    {m.improved === false && <span className="badge badge-error">ZhorĹˇenĂ­</span>}
                  </div>
                </div>
                <div className="inline-group" style={{ fontFamily: 'var(--font-mono)', fontSize: '13px' }}>
                  <span>A: {m.a !== null ? `${m.a.toFixed(1)} ${m.unit}` : 'â€”'}</span>
                  <span>B: {m.b !== null ? `${m.b.toFixed(1)} ${m.unit}` : 'â€”'}</span>
                  <span>
                    Î”:{' '}
                    {m.absDiff !== null
                      ? `${m.absDiff >= 0 ? '+' : ''}${m.absDiff.toFixed(1)} ${m.unit}${
                          m.pctDiff !== null ? ` (${m.pctDiff >= 0 ? '+' : ''}${m.pctDiff.toFixed(1)} %)` : ''
                        }`
                      : 'â€”'}
                  </span>
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="empty-state">
            <strong>Vyberte dva JSON soubory benchmarku (A a B)</strong>
            <span>ZobrazĂ­ se srovnĂˇvacĂ­ tabulka s rozdĂ­ly v FPS a milisekundĂˇch.</span>
          </div>
        )}

        {(runA || runB) && (
          <div className="inline-group" style={{ marginTop: '12px', flexWrap: 'wrap' }}>
            <input
              type="text"
              className="input"
              placeholder="NĂˇzev bÄ›hu do historieâ€¦"
              value={saveLabel}
              onChange={(e) => setSaveLabel(e.target.value)}
            />
            <input
              type="text"
              className="input"
              placeholder="Ĺ tĂ­tek verze (napĹ™. v0.21)â€¦"
              value={saveVersion}
              onChange={(e) => setSaveVersion(e.target.value)}
            />
            {runA && (
              <button type="button" className="btn" onClick={() => void handleSaveRun(runA)}>
                UloĹľit A do historie
              </button>
            )}
            {runB && (
              <button type="button" className="btn btn-sea" onClick={() => void handleSaveRun(runB)}>
                UloĹľit B do historie
              </button>
            )}
          </div>
        )}
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">Historie &amp; trend FPS ({savedRuns.length})</h2>
        </div>

        {chartData.length >= 2 && (
          <svg
            viewBox="0 0 640 160"
            style={{ width: '100%', height: '160px', marginBottom: '12px', background: 'rgba(0,0,0,0.2)', borderRadius: '8px' }}
            aria-label="Trend FPS napĹ™Ă­ÄŤ uloĹľenĂ˝mi benchmarky"
          >
            <polyline
              fill="none"
              stroke="#d98f62"
              strokeWidth="2.5"
              points={chartData
                .map((d, idx) => {
                  const x = 30 + (idx / Math.max(1, chartData.length - 1)) * 580;
                  const y = 135 - ((d.avgFps ?? 0) / maxFps) * 110;
                  return `${x},${y}`;
                })
                .join(' ')}
            />
            <polyline
              fill="none"
              stroke="#83b9b2"
              strokeWidth="2"
              strokeDasharray="4 3"
              points={chartData
                .map((d, idx) => {
                  const x = 30 + (idx / Math.max(1, chartData.length - 1)) * 580;
                  const y = 135 - ((d.low1 ?? 0) / maxFps) * 110;
                  return `${x},${y}`;
                })
                .join(' ')}
            />
          </svg>
        )}

        {savedRuns.length === 0 ? (
          <div className="empty-state">
            <strong>ZatĂ­m nejsou uloĹľenĂ© ĹľĂˇdnĂ© bÄ›hy</strong>
            <span>NaÄŤtÄ›te JSON benchmark vĂ˝Ĺˇe a uloĹľte ho do historie.</span>
          </div>
        ) : (
          <div className="item-list">
            {savedRuns.map((run) => {
              const m = parseBenchmarkMetrics(run.data);
              return (
                <div key={run.id} className="list-row">
                  <div className="list-row-main">
                    <div className="list-row-title">
                      <span>{run.label}</span>
                      {run.versionTag && <span className="badge badge-sea">{run.versionTag}</span>}
                      {m.avgFps !== null && <span className="badge">{m.avgFps.toFixed(1)} FPS</span>}
                      {m.onePercentLow !== null && <span className="badge">1% low: {m.onePercentLow.toFixed(1)}</span>}
                    </div>
                    <div className="list-row-sub">
                      <span>UloĹľeno: {run.savedAt}</span>
                    </div>
                  </div>
                  <div className="list-row-actions">
                    <button
                      type="button"
                      className="btn"
                      onClick={() => setRunA({ name: run.label, data: run.data })}
                    >
                      Porovnat jako A
                    </button>
                    <button
                      type="button"
                      className="btn"
                      onClick={() => setRunB({ name: run.label, data: run.data })}
                    >
                      Porovnat jako B
                    </button>
                    <button
                      type="button"
                      className="btn btn-danger"
                      onClick={() => void handleDeleteSaved(run.id)}
                    >
                      Smazat
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </>
  );
}

```

### T:\Tideland-Launcher\src\components\BranchCleanupModal.tsx
```
import { formatBytes } from '../api/launcher';
import type { InstalledVersion } from '../types';

interface BranchCleanupModalProps {
  builds: InstalledVersion[];
  busy: boolean;
  onDelete: () => void;
  onKeep: () => void;
  onLater: () => void;
}

export function BranchCleanupModal({ builds, busy, onDelete, onKeep, onLater }: BranchCleanupModalProps) {
  if (builds.length === 0) return null;
  const total = builds.reduce((sum, build) => sum + build.sizeBytes, 0);

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="branch-cleanup-title">
      <div className="modal-card" style={{ width: 'min(640px, 100%)' }}>
        <h2 id="branch-cleanup-title" className="modal-title">Smazat starĹˇĂ­ buildy hry?</h2>
        <p className="modal-desc">
          Launcher umĂ­ po aktualizaci nechĂˇvat jen nejnovÄ›jĹˇĂ­ build kaĹľdĂ© vÄ›tve. TeÄŹ by smazal tyto starĹˇĂ­:
        </p>
        <div style={{ maxHeight: '240px', overflowY: 'auto', margin: '12px 0' }}>
          {builds.map((build) => (
            <div key={build.id} className="list-row" style={{ marginBottom: '6px' }}>
              <div style={{ minWidth: 0, flex: 1, overflowWrap: 'anywhere' }}>
                <strong>{build.customLabel || build.name}</strong>
                <div className="field-hint">
                  {build.version} Â· nainstalovĂˇno {build.installedAt}
                </div>
              </div>
              <span className="badge">{formatBytes(build.sizeBytes)}</span>
            </div>
          ))}
        </div>
        <p className="modal-desc">
          Celkem se uvolnĂ­ <strong>{formatBytes(total)}</strong>. Savy, zĂˇlohy, pĹ™ipnutĂ© buildy ani vybranĂˇ a spuĹˇtÄ›nĂˇ
          verze se nesmaĹľou. Po potvrzenĂ­ bude dalĹˇĂ­ Ăşklid probĂ­hat automaticky, vypnout ho mĹŻĹľeĹˇ v NastavenĂ­.
        </p>
        <div className="modal-actions" style={{ flexWrap: 'wrap', marginTop: '14px' }}>
          <button type="button" className="btn" disabled={busy} onClick={onLater}>
            Rozhodnout pozdÄ›ji
          </button>
          <button type="button" className="btn btn-sea" disabled={busy} onClick={onKeep}>
            Nechat vĹˇe a nemazat
          </button>
          <button type="button" className="btn btn-danger" disabled={busy} onClick={onDelete}>
            {busy ? 'MaĹľuâ€¦' : `Smazat (${builds.length})`}
          </button>
        </div>
      </div>
    </div>
  );
}

```

### T:\Tideland-Launcher\src\components\ChangelogPanel.tsx
```
import { useEffect, useState } from 'react';
import type {
  BranchCommitSummary,
  ChangelogCategory,
  InlineToken,
  StructuredChangelog,
} from '../types';

export type ChangelogTab = 'changelog' | 'releaseNotes' | 'commits';

interface ChangelogPanelProps {
  changelog: StructuredChangelog | null;
  releaseNotes?: StructuredChangelog | null;
  newCommits?: BranchCommitSummary[];
  branchLabel?: string | null;
  emptyHint?: string;
  compact?: boolean;
  onOpenReleaseUrl: (url: string) => void;
  onOpenExpanded?: () => void;
}

const CATEGORY_LABEL: Record<ChangelogCategory, string> = {
  added: 'PĹ™idĂˇno',
  fixed: 'Opravy',
  changed: 'ZmÄ›ny',
  perf: 'VĂ˝kon',
  other: 'PoznĂˇmka',
};

function renderInlineTokens(
  tokens: InlineToken[],
  onOpenReleaseUrl: (url: string) => void
) {
  return tokens.map((tok, idx) => {
    switch (tok.kind) {
      case 'bold':
        return (
          <strong key={idx} style={{ color: 'var(--text-main)' }}>
            {tok.text}
          </strong>
        );
      case 'code':
        return (
          <code key={idx} className="inline-code-chip">
            {tok.text}
          </code>
        );
      case 'link':
        return (
          <button
            key={idx}
            type="button"
            className="inline-link"
            onClick={() => onOpenReleaseUrl(tok.url)}
          >
            {tok.text}
          </button>
        );
      case 'text':
      default:
        return <span key={idx}>{tok.text}</span>;
    }
  });
}

export function ChangelogPanel({
  changelog,
  releaseNotes = null,
  newCommits = [],
  branchLabel = null,
  emptyHint,
  compact = false,
  onOpenReleaseUrl,
  onOpenExpanded,
}: ChangelogPanelProps) {
  const [tab, setTab] = useState<ChangelogTab>(
    changelog ? 'changelog' : releaseNotes ? 'releaseNotes' : 'changelog'
  );
  const [showOlderSections, setShowOlderSections] = useState(!compact);

  useEffect(() => {
    if (tab === 'changelog' && !changelog && releaseNotes) {
      setTab('releaseNotes');
    } else if (tab === 'releaseNotes' && !releaseNotes && changelog) {
      setTab('changelog');
    }
  }, [tab, changelog, releaseNotes]);

  const activeDoc = tab === 'releaseNotes' ? releaseNotes : changelog;
  const visibleSections =
    activeDoc && compact && !showOlderSections
      ? activeDoc.sections.slice(0, 1)
      : activeDoc?.sections ?? [];

  const renderSections = (doc: StructuredChangelog | null, missingText: string) => {
    if (!doc || doc.sections.length === 0) {
      return (
        <div className="empty-state">
          <strong>PoznĂˇmky ke zmÄ›nĂˇm nejsou k dispozici</strong>
          <span>{missingText}</span>
        </div>
      );
    }

    const sectionsToDraw =
      compact && !showOlderSections ? doc.sections.slice(0, 1) : doc.sections;

    return (
      <div className="changelog-sections">
        {sectionsToDraw.map((sec, sIdx) => {
          const items =
            compact && !showOlderSections && sIdx === 0
              ? sec.items.slice(0, 8)
              : sec.items;

          return (
            <div key={`${sec.title}-${sIdx}`} className="changelog-section-block">
              <div className="changelog-section-header">
                <span className="changelog-section-title">{sec.title}</span>
                {sec.date && <span className="badge badge-sea">{sec.date}</span>}
              </div>

              {items.length === 0 ? (
                <span className="field-hint">Tato sekce neobsahuje odrĂˇĹľky.</span>
              ) : (
                <div className="changelog-items">
                  {items.map((item, iIdx) => (
                    <div key={iIdx} className="changelog-item-row">
                      <span className={`changelog-cat changelog-cat-${item.category}`}>
                        {CATEGORY_LABEL[item.category]}
                      </span>
                      <span style={{ minWidth: 0 }}>
                        {renderInlineTokens(item.tokens, onOpenReleaseUrl)}
                      </span>
                    </div>
                  ))}
                  {compact && !showOlderSections && sec.items.length > 8 && (
                    <div className="field-hint">
                      â€¦ a dalĹˇĂ­ch {sec.items.length - 8} poloĹľek v tĂ©to sekci.
                    </div>
                  )}
                </div>
              )}
            </div>
          );
        })}

        {compact && doc.sections.length > 1 && (
          <div className="inline-group">
            <button
              type="button"
              className="btn"
              onClick={() => setShowOlderSections((v) => !v)}
            >
              {showOlderSections
                ? 'SkrĂ˝t starĹˇĂ­ sekce'
                : `Rozbalit pĹ™edchozĂ­ sekce (${doc.sections.length - 1})`}
            </button>
          </div>
        )}
      </div>
    );
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
      <div className="card-header-row" style={{ marginBottom: 0 }}>
        <div className="segmented" role="tablist" aria-label="Zdroj novinek">
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'changelog'}
            className={tab === 'changelog' ? 'active' : ''}
            onClick={() => setTab('changelog')}
          >
            Changelog
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'releaseNotes'}
            className={tab === 'releaseNotes' ? 'active' : ''}
            onClick={() => setTab('releaseNotes')}
          >
            Release notes
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'commits'}
            className={tab === 'commits' ? 'active' : ''}
            onClick={() => setTab('commits')}
          >
            NovĂ© commity{newCommits.length > 0 ? ` (${newCommits.length})` : ''}
          </button>
        </div>

        <div className="inline-group">
          {tab !== 'commits' && visibleSections.length > 0 && activeDoc && (
            <span className="field-hint">{activeDoc.sourceLabel}</span>
          )}
          {onOpenExpanded && (
            <button type="button" className="btn btn-sea" onClick={onOpenExpanded}>
              Zobrazit celĂ˝ changelog
            </button>
          )}
        </div>
      </div>

      {tab === 'changelog' &&
        renderSections(
          changelog,
          emptyHint ??
            'PĹ™ipojte lokĂˇlnĂ­ dev repozitĂˇĹ™ nebo sestavte vÄ›tev pĹ™es internĂ­ git-cache.'
        )}

      {tab === 'releaseNotes' &&
        renderSections(
          releaseNotes,
          'ZatĂ­m nejsou naÄŤtenĂ© poznĂˇmky k vydĂˇnĂ­ (GitHub Releases).'
        )}

      {tab === 'commits' && (
        <div className="changelog-sections">
          {newCommits.length === 0 ? (
            <div className="empty-state">
              <strong>Ĺ˝ĂˇdnĂ© novĂ© commity k zobrazenĂ­</strong>
              <span>
                {branchLabel
                  ? `Pro vÄ›tev ${branchLabel} zatĂ­m nejsou zjiĹˇtÄ›ny ĹľĂˇdnĂ© novĂ© commity oproti nainstalovanĂ©mu slotu (kliknÄ›te na Aktualizovat).`
                  : 'KliknÄ›te na â€žAktualizovatâ€ś pro porovnĂˇnĂ­ sledovanĂ˝ch vÄ›tvĂ­ na GitHubu.'}
              </span>
            </div>
          ) : (
            <div className="changelog-section-block">
              <div className="changelog-section-header">
                <span className="changelog-section-title">
                  {branchLabel ? `RozdĂ­l vÄ›tve ${branchLabel}` : 'NovĂ© commity'}
                </span>
                <span className="badge badge-sea">{newCommits.length} commitĹŻ</span>
              </div>
              <div className="changelog-items">
                {newCommits.map((c, idx) => (
                  <div key={`${c.shortSha}-${idx}`} className="changelog-item-row">
                    <code className="inline-code-chip">{c.shortSha}</code>
                    <span>{c.message}</span>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

```

### T:\Tideland-Launcher\src\components\ConfirmModal.tsx
```
import { useEffect } from 'react';

interface ConfirmModalProps {
  open: boolean;
  title: string;
  description: string;
  confirmLabel?: string;
  danger?: boolean;
  busy?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmModal({
  open,
  title,
  description,
  confirmLabel = 'Potvrdit',
  danger = false,
  busy = false,
  onConfirm,
  onCancel,
}: ConfirmModalProps) {
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !busy) {
        onCancel();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, busy, onCancel]);

  if (!open) return null;

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="confirm-modal-title"
      onClick={() => {
        if (!busy) onCancel();
      }}
    >
      <div className="modal-panel" onClick={(e) => e.stopPropagation()}>
        <h2 id="confirm-modal-title" className="modal-title">
          {title}
        </h2>
        <p className="modal-text">{description}</p>
        <div className="modal-actions">
          <button type="button" className="btn" disabled={busy} onClick={onCancel}>
            ZruĹˇit
          </button>
          <button
            type="button"
            className={`btn ${danger ? 'btn-danger' : 'btn-sea'}`}
            disabled={busy}
            onClick={onConfirm}
          >
            {busy ? 'ProvĂˇdĂ­mâ€¦' : confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}

```

### T:\Tideland-Launcher\src\components\FirstRunWizard.tsx
```
import { useEffect, useState } from 'react';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import { formatBytes, launcherApi } from '../api/launcher';
import {
  CURRENT_TERMS_VERSION,
  type BrowserDetection,
  type LauncherConfig,
  type ProfileMode,
} from '../types';
import { detectedBrowserName, isMac, opensPlainWindow } from '../utils/platform';

interface FirstRunWizardProps {
  open: boolean;
  config: LauncherConfig;
  dataDir: string;
  browsers: BrowserDetection;
  onComplete: (patch: Partial<LauncherConfig>) => Promise<void>;
  onOpenDocs: (url: string) => void;
}

export function FirstRunWizard({
  open,
  config,
  dataDir,
  browsers,
  onComplete,
  onOpenDocs,
}: FirstRunWizardProps) {
  const [step, setStep] = useState<1 | 2 | 3 | 4>(1);
  const [termsAccepted, setTermsAccepted] = useState(
    config.termsAcceptedVersion === CURRENT_TERMS_VERSION
  );
  const [customDataDir, setCustomDataDir] = useState<string>(config.customDataDir ?? dataDir);
  const [dirCheck, setDirCheck] = useState<{
    valid: boolean;
    freeBytes: number | null;
    error: string | null;
  } | null>(null);
  const [modeChoice, setModeChoice] = useState<'player' | 'developer'>(
    config.developerMode ? 'developer' : 'player'
  );
  const [profileMode, setProfileMode] = useState<ProfileMode>(config.profileMode);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!open) return;
    const target = customDataDir || dataDir;
    if (!target) return;
    void launcherApi
      .validateDataDir(target)
      .then((res) => setDirCheck({ valid: res.valid, freeBytes: res.freeBytes, error: res.error }))
      .catch(() => setDirCheck(null));
  }, [open, customDataDir, dataDir]);

  if (!open) return null;

  const detectedBrowser = detectedBrowserName(browsers) ?? 'Nenalezen (vyberte v NastavenĂ­)';

  const handlePickDir = async () => {
    const selected = await openDialog({
      directory: true,
      multiple: false,
      title: 'Vybrat sloĹľku pro data a savy launcheru',
    });
    if (selected && typeof selected === 'string') {
      setCustomDataDir(selected);
    }
  };

  const handleFinish = async () => {
    setSaving(true);
    try {
      const normalizedCustom =
        customDataDir.trim() && customDataDir.trim() !== dataDir ? customDataDir.trim() : null;
      await onComplete({
        firstRunCompleted: true,
        termsAcceptedVersion: CURRENT_TERMS_VERSION,
        customDataDir: normalizedCustom,
        developerMode: modeChoice === 'developer',
        friendMode: modeChoice === 'player',
        profileMode,
        defaultProfileId: profileMode === 'isolated' ? 'isolated' : 'system',
      });
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="wizard-title">
      <div className="modal-card" style={{ maxWidth: '620px', width: '100%' }}>
        <div className="card-header-row" style={{ marginBottom: '8px' }}>
          <h2 id="wizard-title" className="modal-title">
            PrĹŻvodce prvnĂ­m spuĹˇtÄ›nĂ­m ({step}/4)
          </h2>
          <span className="badge badge-sea">Tideland Launcher</span>
        </div>

        {step === 1 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
            <h3 className="card-title" style={{ margin: 0 }}>1. PodmĂ­nky pouĹľitĂ­</h3>
            <p className="modal-desc" style={{ margin: 0 }}>
              Launcher spouĹˇtĂ­ hru lokĂˇlnÄ› vĂ˝hradnÄ› na <code>127.0.0.1</code> v prohlĂ­ĹľeÄŤi
              {isMac(browsers) ? ' Chrome, Edge nebo Brave (pĹ™Ă­padnÄ› Arc ÄŤi Safari).' : ' Chrome/Edge.'}{' '}
              VĂ˝vojovĂ© vÄ›tve (<code>dev/*</code>) mohou mĂ­t nekompatibilnĂ­ formĂˇt savĹŻ oproti stabilnĂ­
              verzi <code>main</code> â€” pĹ™ed pĹ™epnutĂ­m doporuÄŤujeme zĂˇlohovat savy.
            </p>
            <button
              type="button"
              className="btn"
              style={{ alignSelf: 'flex-start' }}
              onClick={() => onOpenDocs('https://github.com/rsvora-bit/Tideland-Launcher/blob/main/TERMS.md')}
            >
              Zobrazit celĂ© podmĂ­nky pouĹľitĂ­ (TERMS.md)
            </button>
            <label className="inline-group" style={{ cursor: 'pointer', marginTop: '6px' }}>
              <input
                type="checkbox"
                checked={termsAccepted}
                onChange={(e) => setTermsAccepted(e.target.checked)}
              />
              <span>SouhlasĂ­m s podmĂ­nkami pouĹľitĂ­ (verze {CURRENT_TERMS_VERSION})</span>
            </label>
          </div>
        )}

        {step === 2 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
            <h3 className="card-title" style={{ margin: 0 }}>2. SloĹľka pro data a savy</h3>
            <p className="modal-desc" style={{ margin: 0 }}>
              Zvolte sloĹľku pro uloĹľenĂ­ staĹľenĂ˝ch verzĂ­, zĂˇloh savĹŻ a profilĹŻ prohlĂ­ĹľeÄŤe.
            </p>
            <div className="inline-group">
              <input
                type="text"
                readOnly
                className="input input-mono"
                value={customDataDir || dataDir}
              />
              <button type="button" className="btn btn-sea" onClick={() => void handlePickDir()}>
                Vybrat sloĹľkuâ€¦
              </button>
            </div>
            {dirCheck && (
              <span className={`field-hint ${dirCheck.valid ? '' : 'field-error'}`}>
                {dirCheck.valid
                  ? `SloĹľka je zapisovatelnĂˇ Â· VolnĂ© mĂ­sto: ${
                      dirCheck.freeBytes != null ? formatBytes(dirCheck.freeBytes) : 'neznĂˇmĂ©'
                    }`
                  : dirCheck.error ?? 'NeplatnĂˇ sloĹľka'}
              </span>
            )}
          </div>
        )}

        {step === 3 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
            <h3 className="card-title" style={{ margin: 0 }}>3. ReĹľim a prohlĂ­ĹľeÄŤ</h3>
            <div className="segmented" role="group" aria-label="ReĹľim launcheru">
              <button
                type="button"
                className={`segmented-btn ${modeChoice === 'player' ? 'is-active' : ''}`}
                onClick={() => setModeChoice('player')}
              >
                HrĂˇÄŤ / KamarĂˇd
              </button>
              <button
                type="button"
                className={`segmented-btn ${modeChoice === 'developer' ? 'is-active' : ''}`}
                onClick={() => setModeChoice('developer')}
              >
                VĂ˝vojĂˇĹ™
              </button>
            </div>
            <span className="field-hint">
              DetekovanĂ˝ prohlĂ­ĹľeÄŤ: <strong>{detectedBrowser}</strong>
            </span>
            {opensPlainWindow(config.browserChoice, browsers) && (
              <span className="field-hint">
                {detectedBrowser} neumĂ­ oddÄ›lenĂ˝ profil. Pro vlastnĂ­ okno hry a oddÄ›lenĂ© savy
                nainstalujte Chrome, Edge nebo Brave.
              </span>
            )}
            <div className="segmented" role="group" aria-label="VĂ˝chozĂ­ profil">
              <button
                type="button"
                className={`segmented-btn ${profileMode === 'isolated' ? 'is-active' : ''}`}
                onClick={() => setProfileMode('isolated')}
              >
                OddÄ›lenĂ˝ profil (ÄŤistĂ© savy)
              </button>
              <button
                type="button"
                className={`segmented-btn ${profileMode === 'system' ? 'is-active' : ''}`}
                onClick={() => setProfileMode('system')}
              >
                SystĂ©movĂ˝ profil
              </button>
            </div>
          </div>
        )}

        {step === 4 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            <h3 className="card-title" style={{ margin: 0 }}>4. ShrnutĂ­ a dokonÄŤenĂ­</h3>
            <div className="list-row">
              <div className="list-row-main">
                <div className="list-row-sub">
                  <span>ReĹľim: {modeChoice === 'developer' ? 'VĂ˝vojĂˇĹ™' : 'HrĂˇÄŤ / KamarĂˇd'}</span>
                  <span>Profil: {profileMode === 'isolated' ? 'OddÄ›lenĂ˝' : 'SystĂ©movĂ˝'}</span>
                  <span>SloĹľka: {customDataDir || dataDir}</span>
                </div>
              </div>
            </div>
            <span className="field-hint">
              Po dokonÄŤenĂ­ se otevĹ™e hlavnĂ­ obrazovka. Hra se nestĂˇhne automaticky, dokud sami
              nekliknete na Nainstalovat.
            </span>
          </div>
        )}

        <div className="modal-actions" style={{ marginTop: '16px', justifyContent: 'space-between' }}>
          <button
            type="button"
            className="btn"
            disabled={step === 1 || saving}
            onClick={() => setStep((s) => (s > 1 ? ((s - 1) as 1 | 2 | 3 | 4) : s))}
          >
            ZpÄ›t
          </button>
          {step < 4 ? (
            <button
              type="button"
              className="btn btn-primary"
              disabled={(step === 1 && !termsAccepted) || (step === 2 && dirCheck !== null && !dirCheck.valid)}
              onClick={() => setStep((s) => (s < 4 ? ((s + 1) as 1 | 2 | 3 | 4) : s))}
            >
              DalĹˇĂ­
            </button>
          ) : (
            <button
              type="button"
              className="btn btn-primary"
              disabled={saving}
              onClick={() => void handleFinish()}
            >
              {saving ? 'UklĂˇdĂˇmâ€¦' : 'DokonÄŤit'}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

```

### T:\Tideland-Launcher\src\components\HomeView.tsx
```
import { useEffect, useMemo, useState } from 'react';
import { launcherApi } from '../api/launcher';
import type {
  BranchUpdateInfo,
  BuildStatusEvent,
  DevRepoStatus,
  InstalledVersion,
  LauncherConfig,
  ServerStatus,
  StructuredChangelog,
  UpdateCheckResult,
} from '../types';
import { ChangelogPanel } from './ChangelogPanel';

interface HomeViewProps {
  loading: boolean;
  error: string | null;
  config: LauncherConfig;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  versions: InstalledVersion[];
  changelog: StructuredChangelog | null;
  lastUpdates: UpdateCheckResult | null;
  checkingUpdates: boolean;
  buildRunning: boolean;
  buildStatus: BuildStatusEvent | null;
  onSelectSource: (source: string) => void;
  onCheckUpdates: () => void;
  onBuildBranch: (branch: string) => void;
  onDownloadRelease: (release: import('../types').GithubReleaseInfo) => void;
  onGoToVersions: () => void;
  onOpenReleaseUrl: (url: string) => void;
  onApplyPreset: (preset: import('../types').LaunchPreset) => void;
  onRetry: () => void;
}

export function HomeView({
  loading,
  error,
  config,
  server,
  devStatus,
  versions,
  changelog,
  lastUpdates,
  checkingUpdates,
  buildRunning,
  buildStatus,
  onSelectSource,
  onCheckUpdates,
  onBuildBranch,
  onDownloadRelease,
  onGoToVersions,
  onOpenReleaseUrl,
  onApplyPreset,
  onRetry,
}: HomeViewProps) {
  const [expandedChangelogOpen, setExpandedChangelogOpen] = useState(false);
  const [showChangelogCard, setShowChangelogCard] = useState(false);
  const [parsedReleaseNotes, setParsedReleaseNotes] = useState<StructuredChangelog | null>(null);
  const [elapsedSec, setElapsedSec] = useState(0);

  useEffect(() => {
    if (!buildRunning || !buildStatus?.startedAtMs) {
      setElapsedSec(0);
      return;
    }
    const update = () => {
      setElapsedSec(Math.max(0, Math.floor((Date.now() - buildStatus.startedAtMs!) / 1000)));
    };
    update();
    const timer = window.setInterval(update, 1000);
    return () => window.clearInterval(timer);
  }, [buildRunning, buildStatus?.startedAtMs]);

  useEffect(() => {
    if (!expandedChangelogOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setExpandedChangelogOpen(false);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [expandedChangelogOpen]);

  const devMode = config.developerMode ?? false;
  const isDev = config.activeSource === 'dev';
  const activeVersion = !isDev
    ? versions.find((v) => `version:${v.id}` === config.activeSource) ?? null
    : null;

  const latestMainVersion = useMemo(
    () => versions.find((v) => v.source === 'branch' && v.branch === 'main') ?? null,
    [versions]
  );
  const latestDevBranchVersion = useMemo(
    () => versions.find((v) => v.source === 'branch' && v.branch?.startsWith('dev/')) ?? null,
    [versions]
  );
  const olderVersions = useMemo(
    () =>
      versions.filter(
        (v) => v.id !== latestMainVersion?.id && v.id !== latestDevBranchVersion?.id
      ),
    [versions, latestMainVersion, latestDevBranchVersion]
  );

  const remoteDevBranch = useMemo(
    () => lastUpdates?.remoteBranches.find((b) => b.name.startsWith('dev/'))?.name ?? null,
    [lastUpdates]
  );
  const latestStableRelease = useMemo(
    () => [...(lastUpdates?.releases ?? [])]
      .filter((release) => !release.prerelease && release.zipAsset)
      .sort((a, b) => compareReleaseTags(b.tagName, a.tagName))[0] ?? null,
    [lastUpdates]
  );
  const newerStableRelease = latestStableRelease && activeVersion?.releaseTag &&
    compareReleaseTags(latestStableRelease.tagName, activeVersion.releaseTag) > 0
    ? latestStableRelease : null;
  const downloadableStableRelease = newerStableRelease ?? latestStableRelease;
  const installedStableRelease = downloadableStableRelease
    ? versions.find((version) => version.releaseTag === downloadableStableRelease.tagName) ?? null
    : null;

  const activeBranchUpdate: BranchUpdateInfo | null = useMemo(() => {
    if (!lastUpdates || !activeVersion?.branch) return null;
    return lastUpdates.branchUpdates.find((b) => b.branch === activeVersion.branch) ?? null;
  }, [lastUpdates, activeVersion]);

  const activeReleaseBody = useMemo(() => {
    if (activeVersion?.releaseNotes && activeVersion.releaseNotes.trim().length > 0) {
      return { tag: activeVersion.releaseTag ?? activeVersion.version, body: activeVersion.releaseNotes };
    }
    const firstRel = lastUpdates?.releases?.[0];
    if (firstRel && firstRel.body.trim().length > 0) {
      return { tag: firstRel.tagName, body: firstRel.body };
    }
    return null;
  }, [activeVersion, lastUpdates]);

  useEffect(() => {
    let cancelled = false;
    if (!activeReleaseBody) {
      setParsedReleaseNotes(null);
      return;
    }
    void launcherApi
      .parseReleaseNotes(activeReleaseBody.tag, activeReleaseBody.body)
      .then((res) => {
        if (!cancelled) setParsedReleaseNotes(res);
      })
      .catch(() => {
        if (!cancelled) setParsedReleaseNotes(null);
      });
    return () => {
      cancelled = true;
    };
  }, [activeReleaseBody]);

  if (loading) {
    return (
      <div className="loading-state">
        <strong>NaÄŤĂ­tĂˇm pĹ™ehled launcheruâ€¦</strong>
        <span>OvÄ›Ĺ™uji konfiguraci a nainstalovanĂ© verze.</span>
      </div>
    );
  }

  if (error) {
    return (
      <div className="banner banner-error">
        <span>{error}</span>
        <button type="button" className="btn" onClick={onRetry}>
          Zkusit znovu
        </button>
      </div>
    );
  }

  const isInstalledReady = isDev
    ? !config.friendMode && devStatus.valid && devStatus.distReady
    : activeVersion !== null;

  let statusBadge: { label: string; cls: string };
  if (server.running) {
    statusBadge = { label: 'BÄ›ĹľĂ­', cls: 'badge-success' };
  } else if (buildRunning) {
    statusBadge = { label: 'Sestavuje se', cls: 'badge-warn' };
  } else if (!isInstalledReady) {
    statusBadge = { label: 'NenainstalovĂˇno', cls: 'badge-warn' };
  } else if (activeBranchUpdate?.updateAvailable) {
    statusBadge = { label: 'DostupnĂˇ aktualizace', cls: 'badge-warn' };
  } else {
    statusBadge = { label: 'PĹ™ipraveno', cls: 'badge-sea' };
  }

  const activeTitle = isDev
    ? devStatus.packageVersion
      ? `Dev (v${devStatus.packageVersion})`
      : 'Tideland â€” LokĂˇlnĂ­ Dev'
    : activeVersion
      ? activeVersion.customLabel ||
        (activeVersion.branch === 'main'
          ? 'Tideland â€” Main'
          : activeVersion.branch?.startsWith('dev/')
            ? `Tideland â€” Dev (${activeVersion.version})`
            : activeVersion.name)
      : 'Tideland';

  const lastUpdateDate = activeVersion
    ? activeVersion.commitDate || activeVersion.installedAt
    : isDev
      ? devStatus.distModifiedAt
      : null;

  const lastUpdateText = activeVersion
    ? activeVersion.commitMessage || activeVersion.releaseTag || activeVersion.version
    : isDev
      ? devStatus.gitBranch
        ? `VÄ›tev ${devStatus.gitBranch}`
        : null
      : null;

  const isOlderSelected =
    activeVersion !== null &&
    activeVersion.id !== latestMainVersion?.id &&
    activeVersion.id !== latestDevBranchVersion?.id;

  return (
    <>
      <section
        className="glass-card hero-card"
        style={{
          backgroundImage: 'linear-gradient(90deg, rgba(8, 18, 16, 0.94) 0%, rgba(8, 18, 16, 0.80) 52%, rgba(8, 18, 16, 0.30) 100%), url("/tideland-coast.webp")',
          backgroundSize: 'cover',
          backgroundPosition: 'center 55%',
        }}
      >
        <div className="hero-top-row">
          <div style={{ minWidth: 0, flex: 1 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }}>
              <h1 className="hero-title" style={{ margin: 0 }}>{activeTitle}</h1>
              <span className={`badge ${statusBadge.cls}`}>{statusBadge.label}</span>
            </div>

            {(lastUpdateDate || lastUpdateText) && (
              <p className="field-hint" style={{ marginTop: '8px', marginBottom: 0 }}>
                <strong>PoslednĂ­ update:</strong>{' '}
                {lastUpdateDate ? `${lastUpdateDate} Â· ` : ''}
                {lastUpdateText ?? ''}
                {devMode && activeVersion?.commitSha && (
                  <> <code className="inline-code-chip">{activeVersion.commitSha.slice(0, 7)}</code></>
                )}
              </p>
            )}

            {activeBranchUpdate?.updateAvailable && (
              <p className="field-hint" style={{ marginTop: '4px', marginBottom: 0, color: 'var(--copper)' }}>
                NovĂ˝ update pĹ™ipraven: {activeBranchUpdate.remoteShortSha}
                {activeBranchUpdate.newCommits[0]?.message
                  ? ` â€” ${activeBranchUpdate.newCommits[0].message}`
                  : ''}
              </p>
            )}
          </div>

          <div className="inline-group" style={{ flexShrink: 0 }}>
            <button
              type="button"
              className="btn"
              disabled={checkingUpdates}
              onClick={onCheckUpdates}
            >
              {checkingUpdates ? 'Kontrolujiâ€¦' : 'Zkontrolovat aktualizace'}
            </button>
          </div>
        </div>

        {/* Clean 3-pill channel switcher */}
        <div className="slot-pills" aria-label="VĂ˝bÄ›r kanĂˇlu">
          <button
            type="button"
            className={`slot-pill ${
              latestMainVersion && config.activeSource === `version:${latestMainVersion.id}`
                ? 'is-active'
                : ''
            }`}
            onClick={() => {
              if (latestMainVersion) {
                onSelectSource(`version:${latestMainVersion.id}`);
              } else {
                onGoToVersions();
              }
            }}
          >
            <span>Main (stabilnĂ­)</span>
            {!latestMainVersion && <span className="badge">NenainstalovĂˇno</span>}
          </button>

          {!config.friendMode && (
            <button
              type="button"
              className={`slot-pill ${
                latestDevBranchVersion &&
                config.activeSource === `version:${latestDevBranchVersion.id}`
                  ? 'is-active'
                  : ''
              }`}
              onClick={() => {
                if (latestDevBranchVersion) {
                  onSelectSource(`version:${latestDevBranchVersion.id}`);
                } else {
                  onGoToVersions();
                }
              }}
            >
              <span>Dev (nejnovÄ›jĹˇĂ­)</span>
              {!latestDevBranchVersion && <span className="badge">NenainstalovĂˇno</span>}
            </button>
          )}

          {olderVersions.length > 0 ? (
            <select
              className={`select ${isOlderSelected ? 'is-active' : ''}`}
              aria-label="StarĹˇĂ­ verze"
              value={isOlderSelected ? config.activeSource : ''}
              onChange={(e) => {
                if (e.target.value) onSelectSource(e.target.value);
              }}
            >
              <option value="" disabled>
                StarĹˇĂ­ verze ({olderVersions.length})â€¦
              </option>
              {olderVersions.map((ver) => (
                <option key={ver.id} value={`version:${ver.id}`}>
                  {ver.customLabel || ver.name} ({ver.version})
                </option>
              ))}
            </select>
          ) : (
            <button type="button" className="slot-pill" onClick={onGoToVersions}>
              <span>StarĹˇĂ­ verze (.zip / Release)</span>
            </button>
          )}

          {devMode && !config.friendMode && devStatus.configured && (
            <button
              type="button"
              className={`slot-pill ${isDev ? 'is-active' : ''}`}
              onClick={() => onSelectSource('dev')}
            >
              <span>LokĂˇlnĂ­ sloĹľka dev</span>
            </button>
          )}

          {devMode && (config.launchPresets ?? []).length > 0 && (
            <select
              className="select"
              aria-label="RychlĂ˝ preset nastavenĂ­"
              value=""
              onChange={(e) => {
                const preset = (config.launchPresets ?? []).find((p) => p.id === e.target.value);
                if (preset) {
                  void onApplyPreset(preset);
                }
              }}
            >
              <option value="" disabled>
                Preset nastavenĂ­â€¦
              </option>
              {(config.launchPresets ?? []).map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
          )}
        </div>

        {checkingUpdates && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '6px' }}>
            <div className="progress-track" style={{ width: '100%' }}>
              <div className="progress-fill progress-indeterminate" />
            </div>
            <span className="field-hint">OvÄ›Ĺ™uji vÄ›tve a GitHub Releasesâ€¦</span>
          </div>
        )}

        {buildRunning && buildStatus && (
          <div className="banner banner-warn" style={{ flexDirection: 'column', alignItems: 'stretch', gap: '8px' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px' }}>
              <strong>{buildStatus.message}</strong>
              {buildStatus.startedAtMs && (
                <span className="field-hint" style={{ fontFamily: 'var(--font-mono)' }}>
                  {elapsedSec} s
                  {buildStatus.estimatedTotalSec
                    ? elapsedSec > buildStatus.estimatedTotalSec
                      ? ' Â· dokonÄŤujiâ€¦'
                      : ` / ~${buildStatus.estimatedTotalSec} s`
                    : ''}
                  {buildStatus.percent != null ? ` (${buildStatus.percent} %)` : ''}
                </span>
              )}
            </div>
            <div className="progress-track" style={{ width: '100%' }}>
              <div
                className={`progress-fill ${buildStatus.step && buildStatus.totalSteps ? '' : 'progress-indeterminate'}`}
                style={
                  buildStatus.step && buildStatus.totalSteps
                    ? { width: `${Math.round((buildStatus.step / buildStatus.totalSteps) * 100)}%` }
                    : undefined
                }
              />
            </div>
          </div>
        )}

        {(!isInstalledReady || newerStableRelease) && !buildRunning && (
          <div className="empty-state" style={{ marginTop: '4px' }}>
            <strong>{isInstalledReady ? `NovĂ© stabilnĂ­ vydĂˇnĂ­ ${newerStableRelease?.tagName} je dostupnĂ©` : 'VybranĂ˝ kanĂˇl jeĹˇtÄ› nenĂ­ nainstalovanĂ˝'}</strong>
            <span>{isInstalledReady ? 'Aktualizuj stĂˇvajĂ­cĂ­ vĂ˝bÄ›r novĂ˝m stabilnĂ­m vydĂˇnĂ­m.' : 'StabilnĂ­ vydĂˇnĂ­ stĂˇhneĹˇ pĹ™Ă­mo tady. VĂ˝vojovou vÄ›tev lze pĹ™ipravit v reĹľimu pro vĂ˝vojĂˇĹ™e.'}</span>
            <div className="inline-group" style={{ marginTop: '10px', flexWrap: 'wrap' }}>
              {downloadableStableRelease ? (
                installedStableRelease ? (
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => onSelectSource(`version:${installedStableRelease.id}`)}
                  >
                    Vybrat nainstalovanĂ© vydĂˇnĂ­ {downloadableStableRelease.tagName}
                  </button>
                ) : (
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => onDownloadRelease(downloadableStableRelease)}
                >
                  {isInstalledReady ? 'StĂˇhnout aktualizaci' : 'StĂˇhnout'} {downloadableStableRelease.tagName}
                </button>
                )
              ) : (
                <span className="field-hint">
                  Pro stabilnĂ­ vydĂˇnĂ­ zatĂ­m nenĂ­ dostupnĂ˝ instalaÄŤnĂ­ ZIP. Zkus pozdÄ›ji nebo pouĹľij Knihovnu verzĂ­.
                </span>
              )}
              {devMode && !config.friendMode && remoteDevBranch && (
                <button
                  type="button"
                  className="btn btn-sea"
                  onClick={() => onBuildBranch(remoteDevBranch)}
                >
                  StĂˇhnout / sestavit Dev
                </button>
              )}
              <button type="button" className="btn" onClick={onGoToVersions}>
                Knihovna verzĂ­
              </button>
            </div>
          </div>
        )}
      </section>

      {versions.length === 0 && !(devMode && !config.friendMode && devStatus.distReady) && (
        <section className="glass-card">
          <div className="empty-state" style={{ textAlign: 'left', padding: '12px 4px' }}>
            <h2 className="card-title" style={{ marginBottom: '6px' }}>
              ZatĂ­m nemĂˇĹˇ nainstalovanou ĹľĂˇdnou verzi hry
            </h2>
            <p className="field-hint" style={{ marginBottom: '12px' }}>
              Vyber si v KnihovnÄ› verzĂ­ stabilnĂ­ vydĂˇnĂ­ (Main), nejnovÄ›jĹˇĂ­ vĂ˝vojovou vÄ›tev (Dev),
              nebo naimportuj vlastnĂ­ .zip balĂ­ÄŤek.
            </p>
            <button type="button" className="btn btn-primary" onClick={onGoToVersions}>
              OtevĹ™Ă­t Knihovnu verzĂ­
            </button>
          </div>
        </section>
      )}

      {(devMode || showChangelogCard) ? (
        <section className="glass-card">
          <div className="card-header-row" style={{ marginBottom: '10px' }}>
            <div>
              <h2 className="card-title">Novinky &amp; Changelog</h2>
            </div>
            {!devMode && (
              <button
                type="button"
                className="btn"
                onClick={() => setShowChangelogCard(false)}
              >
                SkrĂ˝t
              </button>
            )}
          </div>

          <ChangelogPanel
            changelog={changelog}
            releaseNotes={parsedReleaseNotes}
            newCommits={activeBranchUpdate?.newCommits ?? []}
            branchLabel={activeBranchUpdate?.branch ?? null}
            compact
            onOpenReleaseUrl={onOpenReleaseUrl}
            onOpenExpanded={() => setExpandedChangelogOpen(true)}
          />
        </section>
      ) : (
        <div style={{ display: 'flex', justifyContent: 'flex-end' }}>
          <button
            type="button"
            className="btn"
            onClick={() => setShowChangelogCard(true)}
          >
            Zobrazit novinky / changelog
          </button>
        </div>
      )}

      {expandedChangelogOpen && (
        <div
          className="modal-backdrop"
          role="dialog"
          aria-modal="true"
          aria-labelledby="expanded-changelog-title"
          onClick={() => setExpandedChangelogOpen(false)}
        >
          <div className="modal-panel modal-panel-wide" onClick={(e) => e.stopPropagation()}>
            <div className="card-header-row" style={{ marginBottom: 0 }}>
              <h2 id="expanded-changelog-title" className="modal-title" style={{ margin: 0 }}>
                KompletnĂ­ pĹ™ehled zmÄ›n
              </h2>
              <button
                type="button"
                className="btn"
                onClick={() => setExpandedChangelogOpen(false)}
              >
                ZavĹ™Ă­t
              </button>
            </div>
            <div className="modal-scroll-body">
              <ChangelogPanel
                changelog={changelog}
                releaseNotes={parsedReleaseNotes}
                newCommits={activeBranchUpdate?.newCommits ?? []}
                branchLabel={activeBranchUpdate?.branch ?? null}
                compact={false}
                onOpenReleaseUrl={onOpenReleaseUrl}
              />
            </div>
          </div>
        </div>
      )}
    </>
  );
}

function compareReleaseTags(left: string, right: string): number {
  const parse = (value: string) => value.replace(/^v/i, '').split(/[.-]/).map((part) => /^\d+$/.test(part) ? Number(part) : -1);
  const a = parse(left); const b = parse(right);
  for (let i = 0; i < Math.max(a.length, b.length); i += 1) {
    const diff = (a[i] ?? 0) - (b[i] ?? 0);
    if (diff !== 0) return diff;
  }
  return 0;
}

```

### T:\Tideland-Launcher\src\components\LogDrawer.tsx
```
import { useEffect, useMemo, useRef, useState } from 'react';
import type { LogEntry } from '../types';

interface LogDrawerProps {
  open: boolean;
  logs: LogEntry[];
  onClear: () => void;
  onExportLogs: () => void;
  onClose: () => void;
}

type LogFilter = 'all' | 'error' | 'warn' | 'build';

export function LogDrawer({ open, logs, onClear, onExportLogs, onClose }: LogDrawerProps) {
  const [filter, setFilter] = useState<LogFilter>('all');
  const [copied, setCopied] = useState(false);
  const bodyRef = useRef<HTMLDivElement | null>(null);

  const filtered = useMemo(() => {
    if (filter === 'all') return logs;
    return logs.filter((entry) => entry.level === filter);
  }, [logs, filter]);

  useEffect(() => {
    if (!open || !bodyRef.current) return;
    bodyRef.current.scrollTop = bodyRef.current.scrollHeight;
  }, [open, filtered.length]);

  if (!open) return null;

  const handleCopy = async () => {
    const text = filtered
      .map((l) => `[${l.timestamp}] [${l.level.toUpperCase()}] ${l.message}`)
      .join('\n');
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      // Clipboard may be unavailable in restricted contexts.
    }
  };

  return (
    <section className="log-drawer" aria-label="Panel logĹŻ">
      <div className="log-drawer-header">
        <div className="inline-group">
          <strong style={{ fontFamily: 'var(--font-display)', letterSpacing: '0.06em', fontSize: '16px' }}>
            PROTOKOL &amp; BUILD LOGY
          </strong>
          <div className="segmented" role="tablist" aria-label="Filtr logĹŻ">
            <button
              type="button"
              className={filter === 'all' ? 'active' : ''}
              onClick={() => setFilter('all')}
            >
              VĹˇe ({logs.length})
            </button>
            <button
              type="button"
              className={filter === 'error' ? 'active' : ''}
              onClick={() => setFilter('error')}
            >
              Chyby
            </button>
            <button
              type="button"
              className={filter === 'warn' ? 'active' : ''}
              onClick={() => setFilter('warn')}
            >
              VarovĂˇnĂ­
            </button>
            <button
              type="button"
              className={filter === 'build' ? 'active' : ''}
              onClick={() => setFilter('build')}
            >
              Build
            </button>
          </div>
        </div>

        <div className="inline-group">
          <button type="button" className="btn" onClick={handleCopy} disabled={filtered.length === 0}>
            {copied ? 'ZkopĂ­rovĂˇno' : 'KopĂ­rovat'}
          </button>
          <button type="button" className="btn" onClick={onExportLogs} disabled={logs.length === 0}>
            Exportovat (.txt)
          </button>
          <button type="button" className="btn" onClick={onClear} disabled={logs.length === 0}>
            VyÄŤistit
          </button>
          <button type="button" className="btn" onClick={onClose}>
            SkrĂ˝t
          </button>
        </div>
      </div>

      <div className="log-drawer-body" ref={bodyRef}>
        {filtered.length === 0 ? (
          <div className="field-hint" style={{ padding: '14px 0' }}>
            Pro vybranĂ˝ filtr zatĂ­m nejsou ĹľĂˇdnĂ© zĂˇznamy.
          </div>
        ) : (
          filtered.map((entry) => (
            <div key={entry.id} className="log-line">
              <span className="log-ts">{entry.timestamp}</span>
              <span className={`log-lvl log-lvl-${entry.level}`}>{entry.level}</span>
              <span>{entry.message}</span>
            </div>
          ))
        )}
      </div>
    </section>
  );
}

```

### T:\Tideland-Launcher\src\components\SettingsView.tsx
```
import { useEffect, useState } from 'react';
import type {
  BenchmarkWindowSize,
  BrowserDetection,
  DevRepoStatus,
  LauncherConfig,
  LaunchPreset,
  LauncherUpdateInfo,
  ProfileMode,
} from '../types';
import { browserChoices, isMac, opensPlainWindow } from '../utils/platform';

interface SettingsViewProps {
  config: LauncherConfig;
  effectivePort: number;
  browsers: BrowserDetection;
  devStatus: DevRepoStatus;
  firstInstalledVersionId: string | null;
  buildRunning: boolean;
  dataDir: string;
  isolatedProfileDir: string;
  launcherVersion: string;
  launcherUpdate: LauncherUpdateInfo | null;
  launcherUpdaterError: string | null;
  checkingUpdates: boolean;
  onSaveConfig: (next: LauncherConfig) => Promise<void>;
  onPickDevRepo: () => void;
  onPickCustomBrowser: () => void;
  onRefreshDevStatus: () => void;
  onBuildDev: () => void;
  onCancelBuild: () => void;
  onExportDiagnostics: () => void;
  onExportConfig: () => void;
  onImportConfig: () => void;
  onReopenWizard: () => void;
  onOpenFolder: (
    target: 'data' | 'backups' | 'versions' | 'gitCache' | 'isolatedProfile' | 'devRepo'
  ) => void;
  onCheckUpdates: () => void;
}

const WINDOW_SIZE_OPTIONS: Array<[BenchmarkWindowSize, string]> = [
  ['default', 'VĂ˝chozĂ­'],
  ['1280x720', '1280Ă—720'],
  ['1600x900', '1600Ă—900'],
  ['1920x1080', '1920Ă—1080'],
  ['maximized', 'MaximalizovanĂ©'],
];

export function SettingsView({
  config,
  effectivePort,
  browsers,
  devStatus,
  firstInstalledVersionId,
  buildRunning,
  dataDir,
  isolatedProfileDir,
  launcherVersion,
  launcherUpdate,
  launcherUpdaterError,
  checkingUpdates,
  onSaveConfig,
  onPickDevRepo,
  onPickCustomBrowser,
  onRefreshDevStatus,
  onBuildDev,
  onCancelBuild,
  onExportDiagnostics,
  onExportConfig,
  onImportConfig,
  onReopenWizard,
  onOpenFolder,
  onCheckUpdates,
}: SettingsViewProps) {
  const mac = isMac(browsers);
  const [portInput, setPortInput] = useState(String(config.port));
  const [portError, setPortError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [newProfileName, setNewProfileName] = useState('');
  const [presetNameInput, setPresetNameInput] = useState('');
  const [renamingPresetId, setRenamingPresetId] = useState<string | null>(null);
  const [renamePresetText, setRenamePresetText] = useState('');

  useEffect(() => {
    setPortInput(String(config.port));
  }, [config.port]);

  const commitConfig = async (patch: Partial<LauncherConfig>) => {
    setPortError(null);
    setSaving(true);
    try {
      await onSaveConfig({ ...config, ...patch });
    } finally {
      setSaving(false);
    }
  };

  const handleApplyPort = async () => {
    const num = Number(portInput.trim());
    const maxAllowed = config.perChannelPort ? 65534 : 65535;
    if (!Number.isInteger(num) || num < 1024 || num > maxAllowed) {
      setPortError(`Port musĂ­ bĂ˝t celĂ© ÄŤĂ­slo od 1024 do ${maxAllowed}.`);
      return;
    }
    setPortError(null);
    await commitConfig({ port: num });
  };

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">NastavenĂ­</h1>
          <p className="view-subtitle">
            Konfigurace serveru, prohlĂ­ĹľeÄŤe, benchmark voleb, sledovĂˇnĂ­ vÄ›tvĂ­ a diagnostiky.
          </p>
        </div>
        <div className="inline-group" style={{ flexWrap: 'wrap' }}>
          <button type="button" className="btn" onClick={onExportConfig}>
            Exportovat nastavenĂ­
          </button>
          <button type="button" className="btn" onClick={onImportConfig}>
            Importovat nastavenĂ­
          </button>
          <button type="button" className="btn" onClick={onReopenWizard}>
            Znovu otevĹ™Ă­t prĹŻvodce nastavenĂ­
          </button>
          <button type="button" className="btn btn-sea" onClick={onExportDiagnostics}>
            Export diagnostiky
          </button>
          <button type="button" className="btn" onClick={() => onOpenFolder('data')}>
            OtevĹ™Ă­t datovou sloĹľku launcheru
          </button>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">ReĹľim pouĹľitĂ­</h2>
        </div>

        <div className="toggle-row" style={{ marginBottom: '12px' }}>
          <div>
            <div className="field-label">ReĹľim vĂ˝vojĂˇĹ™e (zobrazit pokroÄŤilĂ© info)</div>
            <div className="field-hint">
              ZobrazĂ­ logy, commit hashe, CI stav, sprĂˇvu git-cache, lokĂˇlnĂ­ dev sloĹľku,
              porty/profily pro jednotlivĂ© sloty a zĂˇloĹľku Benchmarky.
            </div>
          </div>
          <input
            type="checkbox"
            aria-label="ReĹľim vĂ˝vojĂˇĹ™e"
            className="toggle-checkbox"
            checked={config.developerMode ?? false}
            onChange={(e) => commitConfig({ developerMode: e.target.checked })}
          />
        </div>

        <div className="toggle-row">
          <div>
            <div className="field-label">ReĹľim pro kamarĂˇda (zjednoduĹˇenĂ© rozhranĂ­)</div>
            <div className="field-hint">
              Skryje vĂ˝vojĂˇĹ™skĂ© nĂˇstroje (lokĂˇlnĂ­ dev repozitĂˇĹ™, benchmark pĹ™epĂ­naÄŤe a dev/*
              vÄ›tve) a ponechĂˇ pĹ™ehlednĂ© spouĹˇtÄ›nĂ­ stabilnĂ­ verze, aktualizace a zĂˇlohy savĹŻ.
            </div>
          </div>
          <input
            type="checkbox"
            aria-label="ReĹľim pro kamarĂˇda"
            className="toggle-checkbox"
            checked={config.friendMode}
            onChange={(e) => {
              const checked = e.target.checked;
              const patch: Partial<LauncherConfig> = { friendMode: checked };
              if (checked && config.activeSource === 'dev' && firstInstalledVersionId) {
                patch.activeSource = `version:${firstInstalledVersionId}`;
              }
              void commitConfig(patch);
            }}
          />
        </div>
      </section>

      <div className="two-col-grid">
        <section className="glass-card">
          <div className="card-header-row">
            <h2 className="card-title">LokĂˇlnĂ­ HTTP server</h2>
          </div>

          <div className="field-row">
            <label className="field-label" htmlFor="port-input">
              ZĂˇkladnĂ­ port na 127.0.0.1 (vĂ˝chozĂ­ 4173, aktivnĂ­ nynĂ­ :{effectivePort})
            </label>
            <div className="inline-group">
              <input
                id="port-input"
                type="number"
                min={1024}
                max={65535}
                className="input input-mono"
                value={portInput}
                onChange={(e) => setPortInput(e.target.value)}
              />
              <button
                type="button"
                className="btn btn-sea"
                disabled={saving}
                onClick={handleApplyPort}
              >
                UloĹľit port
              </button>
            </div>
            {portError && (
              <span style={{ color: 'var(--error)', fontSize: '12px' }}>{portError}</span>
            )}
            <span className="field-hint">
              Savy v prohlĂ­ĹľeÄŤi (<code>localStorage</code>) jsou vĂˇzanĂ© na pĹ™esnĂ˝ port. Pokud je
              port obsazenĂ˝, launcher zobrazĂ­ chybu a nikdy ho tiĹˇe nezmÄ›nĂ­.
            </span>
          </div>

          {!config.friendMode && (config.developerMode ?? false) && (
            <div className="toggle-row" style={{ marginTop: '12px' }}>
              <div>
                <div className="field-label">
                  OddÄ›lenĂ˝ port kanĂˇlĹŻ (<code>main</code> na :{config.port}, <code>dev</code> na :
                  {Math.min(65535, config.port + 1)})
                </div>
                <div className="field-hint">
                  ZabraĹuje nechtÄ›nĂ©mu sdĂ­lenĂ­ nekompatibilnĂ­ch savĹŻ mezi stabilnĂ­m a vĂ˝vojovĂ˝m
                  kanĂˇlem.
                </div>
              </div>
              <input
                type="checkbox"
                aria-label="OddÄ›lenĂ˝ port kanĂˇlĹŻ"
                className="toggle-checkbox"
                checked={config.perChannelPort}
                onChange={(e) => commitConfig({ perChannelPort: e.target.checked })}
              />
            </div>
          )}

          <p className="field-hint" style={{ marginTop: '12px', marginBottom: 0 }}>
            LokĂˇlnĂ­ HTTP server bÄ›ĹľĂ­ pĹ™Ă­mo uvnitĹ™ procesu launcheru â€” po zavĹ™enĂ­ okna se port na{' '}
            <code>127.0.0.1</code> vĹľdy automaticky uvolnĂ­.
          </p>

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">Automaticky aktivovat novÄ› sestavenou verzi</div>
              <div className="field-hint">
                Po dokonÄŤenĂ­ buildu vÄ›tve automaticky pĹ™epne aktivnĂ­ kanĂˇl na novou verzi.
              </div>
            </div>
            <input
              type="checkbox"
              aria-label="Automaticky aktivovat novÄ› sestavenou verzi"
              className="toggle-checkbox"
              checked={config.autoActivateUpdatedBuild ?? true}
              onChange={(e) => commitConfig({ autoActivateUpdatedBuild: e.target.checked })}
            />
          </div>

          {(config.developerMode ?? false) && (
            <div className="toggle-row" style={{ marginTop: '12px' }}>
              <div>
                <div className="field-label">Nahrazovat nepĹ™ipnutĂ˝ slot stejnĂ©ho commitu</div>
                <div className="field-hint">
                  PĹ™i pĹ™estavÄ›nĂ­ stejnĂ© vÄ›tve a commitu atomicky nahradĂ­ stĂˇvajĂ­cĂ­ nepĹ™ipnutĂ˝ slot
                  mĂ­sto vytvĂˇĹ™enĂ­ kopiĂ­ (-2).
                </div>
              </div>
              <input
                type="checkbox"
                aria-label="Nahrazovat nepĹ™ipnutĂ˝ slot stejnĂ©ho commitu"
                className="toggle-checkbox"
                checked={config.replaceSameCommitSlot ?? true}
                onChange={(e) => commitConfig({ replaceSameCommitSlot: e.target.checked })}
              />
            </div>
          )}

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">{mac ? 'SkrĂ˝t do Ĺ™Ăˇdku nabĂ­dek pĹ™i zavĹ™enĂ­' : 'Minimalizovat do oznamovacĂ­ oblasti (System Tray) pĹ™i zavĹ™enĂ­'}</div>
              <div className="field-hint">
                PĹ™i zavĹ™enĂ­ okna zĹŻstane launcher bÄ›Ĺľet v trayi; ukonÄŤit ho lze z kontextovĂ©ho menu.
              </div>
            </div>
            <input
              type="checkbox"
              aria-label={mac ? 'SkrĂ˝t do Ĺ™Ăˇdku nabĂ­dek pĹ™i zavĹ™enĂ­' : 'Minimalizovat do oznamovacĂ­ oblasti pĹ™i zavĹ™enĂ­'}
              className="toggle-checkbox"
              checked={config.minimizeToTrayOnClose ?? false}
              onChange={(e) => commitConfig({ minimizeToTrayOnClose: e.target.checked })}
            />
          </div>

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">SystĂ©movĂˇ notifikace po dokonÄŤenĂ­ buildu</div>
              <div className="field-hint">
                ZobrazĂ­ upozornÄ›nĂ­ {mac ? 'macOS' : 'Windows'}, pokud okno launcheru zrovna nenĂ­ aktivnĂ­.
              </div>
            </div>
            <input
              type="checkbox"
              aria-label="SystĂ©movĂˇ notifikace po dokonÄŤenĂ­ buildu"
              className="toggle-checkbox"
              checked={config.notifyOnBuildComplete ?? true}
              onChange={(e) => commitConfig({ notifyOnBuildComplete: e.target.checked })}
            />
          </div>

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">PĹ™ipomenout zĂˇlohu savu pĹ™ed pĹ™epnutĂ­m / reinstalacĂ­</div>
              <span className="field-hint">
                PĹ™i pĹ™echodu mezi rozdĂ­lnĂ˝mi verzemi nebo pĹ™ed reinstalacĂ­ nabĂ­dne rychlĂ˝ import .json zĂˇlohy.
              </span>
            </div>
            <input
              type="checkbox"
              aria-label="PĹ™ipomenout zĂˇlohu savu pĹ™ed pĹ™epnutĂ­m nebo reinstalacĂ­"
              className="toggle-checkbox"
              checked={config.autoBackupReminderOnSwitch ?? true}
              onChange={(e) => commitConfig({ autoBackupReminderOnSwitch: e.target.checked })}
            />
          </div>

          <div className="field-row" style={{ marginTop: '12px' }}>
            <label className="field-label" htmlFor="disk-limit-input">
              VolitelnĂ˝ limit mĂ­sta na disku pro launcher (GB, prĂˇzdnĂ© = bez limitu)
            </label>
            <div className="inline-group">
              <input
                id="disk-limit-input"
                type="number"
                min={1}
                max={500}
                className="input"
                style={{ maxWidth: '140px' }}
                placeholder="napĹ™. 5"
                value={config.diskLimitGb ?? ''}
                onChange={(e) => {
                  const raw = e.target.value.trim();
                  if (!raw) {
                    void commitConfig({ diskLimitGb: null });
                  } else {
                    const n = Number(raw);
                    if (Number.isInteger(n) && n >= 1 && n <= 500) {
                      void commitConfig({ diskLimitGb: n });
                    }
                  }
                }}
              />
              <span className="field-hint">
                PĹ™i pĹ™ekroÄŤenĂ­ zobrazĂ­ upozornÄ›nĂ­ na HlavnĂ­ obrazovce a v ĂšloĹľiĹˇti.
              </span>
            </div>
          </div>

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">Kontrola integrity aktivnĂ­ho buildu pĹ™i startu</div>
              <span className="field-hint">
                TiĹˇe upozornĂ­, pokud aktivnĂ­ slot postrĂˇdĂˇ soubory nebo mĂˇ poĹˇkozenĂ˝ manifest.
              </span>
            </div>
            <input
              type="checkbox"
              aria-label="Kontrola integrity aktivnĂ­ho buildu pĹ™i startu"
              className="toggle-checkbox"
              checked={config.autoCheckIntegrityOnStartup ?? false}
              onChange={(e) => commitConfig({ autoCheckIntegrityOnStartup: e.target.checked })}
            />
          </div>

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">Automaticky uklĂ­zet src-tauri\target\debug</div>
              <span className="field-hint">
                UĹˇetĹ™Ă­ mĂ­sto na disku po testech, ale pĹ™Ă­ĹˇtĂ­ cargo test bude pomalejĹˇĂ­.
              </span>
            </div>
            <input
              type="checkbox"
              aria-label="Automaticky uklĂ­zet target debug"
              className="toggle-checkbox"
              checked={config.autoCleanDebugTarget ?? false}
              onChange={(e) => commitConfig({ autoCleanDebugTarget: e.target.checked })}
            />
          </div>

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">Ponechat jen nejnovÄ›jĹˇĂ­ build pro kaĹľdou vÄ›tev</div>
              <span className="field-hint">
                Po aktualizaci smaĹľe starĹˇĂ­ nepĹ™ipnutĂ© buildy tĂ©Ĺľe vÄ›tve. PĹ™ed prvnĂ­m smazĂˇnĂ­m se launcher zeptĂˇ.
              </span>
            </div>
            <input
              type="checkbox"
              aria-label="Ponechat jen nejnovÄ›jĹˇĂ­ build pro kaĹľdou vÄ›tev"
              className="toggle-checkbox"
              checked={config.keepOnlyLatestPerBranch ?? true}
              onChange={(e) => commitConfig({ keepOnlyLatestPerBranch: e.target.checked })}
            />
          </div>

          {!config.friendMode && (
            <p className="field-hint" style={{ marginTop: '12px', marginBottom: 0 }}>
              KlĂˇvesovĂ© zkratky: <code>{mac ? 'âŚL' : 'Ctrl+L'}</code> Logy Â· <code>F5</code> Zkontrolovat aktualizace Â·{' '}
              <code>{mac ? 'âŚEnter' : 'Ctrl+Enter'}</code> HRĂT
            </p>
          )}
        </section>

        <section className="glass-card">
          <div className="card-header-row">
            <h2 className="card-title">ProhlĂ­ĹľeÄŤ &amp; profil</h2>
          </div>

          <div className="field-row">
            <span className="field-label">ProhlĂ­ĹľeÄŤ pro reĹľim --app</span>
            <div className="segmented" role="group" aria-label="VĂ˝bÄ›r prohlĂ­ĹľeÄŤe">
              {browserChoices(browsers).map(([choice, label]) => (
                <button
                  key={choice}
                  type="button"
                  className={config.browserChoice === choice ? 'active' : ''}
                  onClick={() => commitConfig({ browserChoice: choice })}
                >
                  {label}
                </button>
              ))}
            </div>
            <div className="field-hint">
              Chrome: {browsers.chromePath ?? 'nenalezen'} Â· Edge:{' '}
              {browsers.edgePath ?? 'nenalezen'}
              {mac &&
                ` Â· Brave: ${browsers.bravePath ?? 'nenalezen'} Â· Arc: ${browsers.arcPath ?? 'nenalezen'} Â· Safari: ${browsers.safariPath ?? 'nenalezen'}`}
            </div>
            {opensPlainWindow(config.browserChoice, browsers) && (
              <div className="field-hint">
                Arc a Safari neumĂ­ reĹľim <code>--app</code>, oddÄ›lenĂ˝ profil ani benchmark pĹ™epĂ­naÄŤe.
                Hra se otevĹ™e v bÄ›ĹľnĂ©m oknÄ› prohlĂ­ĹľeÄŤe.
              </div>
            )}
          </div>

          {config.browserChoice === 'custom' && (
            <div className="field-row" style={{ marginTop: '10px' }}>
              <label className="field-label" htmlFor="custom-browser-input">
                Cesta k vlastnĂ­mu prohlĂ­ĹľeÄŤi ({mac ? '.app' : '.exe'})
              </label>
              <div className="inline-group">
                <input
                  id="custom-browser-input"
                  type="text"
                  readOnly
                  className="input input-mono"
                  value={config.customBrowserPath ?? ''}
                  placeholder={mac ? 'Vyberte aplikaci .appâ€¦' : 'Vyberte spustitelnĂ˝ soubor .exeâ€¦'}
                />
                <button type="button" className="btn" onClick={onPickCustomBrowser}>
                  Vybratâ€¦
                </button>
                <button
                  type="button"
                  className="btn"
                  disabled={!config.customBrowserPath || saving}
                  onClick={() => commitConfig({ customBrowserPath: null })}
                >
                  Vymazat cestu
                </button>
              </div>
            </div>
          )}

          <div className="field-row" style={{ marginTop: '14px' }}>
            <span className="field-label">ReĹľim profilu prohlĂ­ĹľeÄŤe</span>
            <div className="segmented" role="group" aria-label="ReĹľim profilu">
              {(
                [
                  ['system', 'SystĂ©movĂ˝ Chrome'],
                  ['isolated', 'OddÄ›lenĂ˝ profil'],
                ] as Array<[ProfileMode, string]>
              ).map(([mode, label]) => (
                <button
                  key={mode}
                  type="button"
                  className={config.profileMode === mode ? 'active' : ''}
                  onClick={() => commitConfig({ profileMode: mode })}
                >
                  {label}
                </button>
              ))}
            </div>
            <span className="field-hint">
              <strong>SystĂ©movĂ˝ Chrome</strong> sdĂ­lĂ­ savy se stejnĂ˝m portem v bÄ›ĹľnĂ©m Chromu,
              zatĂ­mco <strong>OddÄ›lenĂ˝ profil</strong> mĂˇ vlastnĂ­ ÄŤistĂ© savy ve sloĹľce{' '}
              <code>{mac ? 'browser-profiles/isolated' : 'browser-profiles\\isolated'}</code>.
            </span>
          </div>

          <div className="field-row" style={{ marginTop: '14px' }}>
            <span className="field-label">PojmenovanĂ© profily prohlĂ­ĹľeÄŤe</span>
            <div className="item-list">
              {(config.browserProfiles ?? []).map((prof) => {
                const isDefault = (config.defaultProfileId ?? config.profileMode) === prof.id;
                const isBuiltin = prof.id === 'system' || prof.id === 'isolated';
                return (
                  <div key={prof.id} className="list-row" style={{ padding: '8px 10px' }}>
                    <div className="list-row-main">
                      <div className="list-row-title">
                        <span>{prof.name}</span>
                        <span className="badge">{prof.mode === 'system' ? 'SystĂ©movĂ˝' : 'IzolovanĂ˝'}</span>
                        {isDefault && <span className="badge badge-sea">VĂ˝chozĂ­</span>}
                      </div>
                    </div>
                    <div className="list-row-actions">
                      {!isDefault && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          onClick={() =>
                            commitConfig({
                              defaultProfileId: prof.id,
                              profileMode: prof.mode,
                            })
                          }
                        >
                          Nastavit vĂ˝chozĂ­
                        </button>
                      )}
                      {!isBuiltin && (
                        <button
                          type="button"
                          className="btn btn-danger"
                          onClick={() => {
                            const nextProfiles = (config.browserProfiles ?? []).filter(
                              (p) => p.id !== prof.id
                            );
                            const nextDefault =
                              isDefault ? 'system' : config.defaultProfileId;
                            commitConfig({
                              browserProfiles: nextProfiles,
                              defaultProfileId: nextDefault,
                              profileMode: isDefault ? 'system' : config.profileMode,
                            });
                          }}
                        >
                          Smazat
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
            <div className="inline-group" style={{ marginTop: '8px' }}>
              <input
                type="text"
                className="input"
                placeholder="NĂˇzev novĂ©ho izolovanĂ©ho profilu (napĹ™. TestovĂˇnĂ­)â€¦"
                value={newProfileName}
                onChange={(e) => setNewProfileName(e.target.value)}
              />
              <button
                type="button"
                className="btn btn-sea"
                disabled={!newProfileName.trim() || saving}
                onClick={() => {
                  const trimmed = newProfileName.trim();
                  const safeId =
                    'prof-' +
                    trimmed
                      .toLowerCase()
                      .replace(/[^a-z0-9]+/g, '-')
                      .replace(/^-+|-+$/g, '')
                      .slice(0, 24) +
                    '-' +
                    Date.now().toString(36).slice(-4);
                  const next = [
                    ...(config.browserProfiles ?? []),
                    { id: safeId, name: trimmed, mode: 'isolated' as const },
                  ];
                  setNewProfileName('');
                  void commitConfig({ browserProfiles: next });
                }}
              >
                + PĹ™idat profil
              </button>
            </div>
          </div>
        </section>
      </div>

      {!config.friendMode && (config.developerMode ?? false) && (
        <>
          <section className="glass-card">
            <div className="card-header-row">
              <h2 className="card-title">Benchmark &amp; vĂ˝konnostnĂ­ testy</h2>
              <span className="badge badge-warn">TestovacĂ­ volby</span>
            </div>

            <div className="item-list">
              <div className="toggle-row">
                <div>
                  <div className="field-label">
                    Bez limitu FPS pro benchmark (<code>--disable-frame-rate-limit</code>)
                  </div>
                  <div className="field-hint">
                    Pozor: pokud uĹľ bÄ›ĹľĂ­ jinĂˇ instance Chromu bez oddÄ›lenĂ©ho profilu, Chrome mĹŻĹľe
                    tento pĹ™epĂ­naÄŤ ignorovat.
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Bez limitu FPS pro benchmark"
                  className="toggle-checkbox"
                  checked={config.benchmarkUnboundedFps}
                  onChange={(e) => commitConfig({ benchmarkUnboundedFps: e.target.checked })}
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div className="field-label">
                    Vypnout GPU VSync (<code>--disable-gpu-vsync</code>)
                  </div>
                  <div className="field-hint">
                    SamostatnĂ˝ testovacĂ­ pĹ™epĂ­naÄŤ pro mÄ›Ĺ™enĂ­ bez synchronizace snĂ­mkĹŻ (stejnĂ©
                    omezenĂ­ jednĂ© instance Chromu bez oddÄ›lenĂ©ho profilu).
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Vypnout GPU VSync"
                  className="toggle-checkbox"
                  checked={config.benchmarkDisableVsync}
                  onChange={(e) => commitConfig({ benchmarkDisableVsync: e.target.checked })}
                />
              </div>

              <div className="field-row">
                <span className="field-label">Velikost okna pro benchmark</span>
                <div className="segmented" role="group" aria-label="Velikost okna benchmarku">
                  {WINDOW_SIZE_OPTIONS.map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      className={config.benchmarkWindowSize === val ? 'active' : ''}
                      onClick={() => commitConfig({ benchmarkWindowSize: val })}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </div>
          </section>

          <section className="glass-card">
            <div className="card-header-row">
              <h2 className="card-title">SledovĂˇnĂ­ vÄ›tvĂ­ &amp; Dev repozitĂˇĹ™ Tideland</h2>
              <div className="inline-group">
                <button type="button" className="btn" onClick={onRefreshDevStatus}>
                  Obnovit stav
                </button>
                <button type="button" className="btn" onClick={() => onOpenFolder('gitCache')}>
                  OtevĹ™Ă­t git-cache
                </button>
                <button
                  type="button"
                  className="btn"
                  disabled={!devStatus.valid}
                  onClick={() => onOpenFolder('devRepo')}
                >
                  OtevĹ™Ă­t sloĹľku repa
                </button>
              </div>
            </div>

            <div className="toggle-row" style={{ marginBottom: '12px' }}>
              <div>
                <div className="field-label">Automaticky sledovat nejnovÄ›jĹˇĂ­ vÄ›tev dev/*</div>
                <div className="field-hint">
                  AktuĂˇlnÄ› sledovanĂ© vÄ›tve:{' '}
                  <code>{config.trackedBranches.join(', ') || 'main'}</code>
                </div>
              </div>
              <input
                type="checkbox"
                aria-label="Automaticky sledovat nejnovÄ›jĹˇĂ­ dev vÄ›tev"
                className="toggle-checkbox"
                checked={config.autoTrackLatestDev}
                onChange={(e) => commitConfig({ autoTrackLatestDev: e.target.checked })}
              />
            </div>

            <div className="field-row">
              <label className="field-label" htmlFor="dev-repo-path-input">
                Cesta k lokĂˇlnĂ­ sloĹľce s repozitĂˇĹ™em Tideland (pouze ke ÄŤtenĂ­ + explicitnĂ­{' '}
                <code>npm run build</code>)
              </label>
              <div className="inline-group">
                <input
                  id="dev-repo-path-input"
                  type="text"
                  readOnly
                  className="input input-mono"
                  value={config.devRepoPath ?? ''}
                  placeholder="ZatĂ­m nevybrĂˇna ĹľĂˇdnĂˇ sloĹľkaâ€¦"
                />
                <button type="button" className="btn btn-sea" onClick={onPickDevRepo}>
                  Vybrat sloĹľkuâ€¦
                </button>
                {buildRunning ? (
                  <button type="button" className="btn btn-danger" onClick={onCancelBuild}>
                    ZruĹˇit build
                  </button>
                ) : (
                  <button
                    type="button"
                    className="btn"
                    disabled={!devStatus.valid}
                    onClick={onBuildDev}
                  >
                    Sestavit
                  </button>
                )}
              </div>
              {devStatus.valid ? (
                <span className="field-hint">
                  VÄ›tev: <code>{devStatus.gitBranch ?? 'â€”'}</code> Â· Commit:{' '}
                  <code>{devStatus.gitCommit ?? 'â€”'}</code> Â·{' '}
                  {devStatus.distReady
                    ? `dist/ pĹ™ipraveno (${devStatus.distModifiedAt ?? ''})`
                    : 'dist/ zatĂ­m neexistuje'}
                </span>
              ) : devStatus.validationError ? (
                <span style={{ color: 'var(--error)', fontSize: '12px' }}>
                  {devStatus.validationError}
                </span>
              ) : null}
            </div>

            <div className="inline-group" style={{ marginTop: '14px', flexWrap: 'wrap' }}>
              <button type="button" className="btn" onClick={() => onOpenFolder('isolatedProfile')}>
                OtevĹ™Ă­t oddÄ›lenĂ˝ profil
              </button>
              <button type="button" className="btn" onClick={() => onOpenFolder('backups')}>
                OtevĹ™Ă­t sloĹľku zĂˇloh
              </button>
              <span
                className="field-hint"
                style={{ fontFamily: 'var(--font-mono)', fontSize: '11px' }}
              >
                Data: {dataDir} Â· Profil: {isolatedProfileDir}
              </span>
            </div>
          </section>
        </>
      )}

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">Presety nastavenĂ­ (na 1 klik)</h2>
            <span className="field-hint">
              UloĹľte si kombinaci portu, profilu, benchmark voleb a reĹľimu pro rychlĂ© pĹ™epĂ­nĂˇnĂ­.
            </span>
          </div>
          {(config.launchPresets ?? []).length === 0 && (
            <button
              type="button"
              className="btn"
              disabled={saving}
              onClick={() => {
                const defaults: LaunchPreset[] = [
                  {
                    id: 'preset-normal',
                    name: 'BÄ›ĹľnĂ© hranĂ­',
                    port: 4173,
                    profileId: 'system',
                    benchmarkUnboundedFps: false,
                    benchmarkDisableVsync: false,
                    benchmarkWindowSize: 'default',
                    friendMode: false,
                    developerMode: false,
                  },
                  {
                    id: 'preset-rtx-bench',
                    name: 'RTX Benchmark',
                    port: 4175,
                    profileId: 'isolated',
                    benchmarkUnboundedFps: true,
                    benchmarkDisableVsync: true,
                    benchmarkWindowSize: '1920x1080',
                    friendMode: false,
                    developerMode: true,
                  },
                  {
                    id: 'preset-friend',
                    name: 'ReĹľim pro kamarĂˇda',
                    port: 4173,
                    profileId: 'system',
                    benchmarkUnboundedFps: false,
                    benchmarkDisableVsync: false,
                    benchmarkWindowSize: 'default',
                    friendMode: true,
                    developerMode: false,
                  },
                ];
                void commitConfig({ launchPresets: defaults });
              }}
            >
              PĹ™idat ukĂˇzkovĂ© presety
            </button>
          )}
        </div>

        <div className="inline-group" style={{ marginBottom: '12px' }}>
          <input
            type="text"
            className="input"
            placeholder="NĂˇzev novĂ©ho presetu (napĹ™. Benchmark 1080p)â€¦"
            value={presetNameInput}
            onChange={(e) => setPresetNameInput(e.target.value)}
          />
          <button
            type="button"
            className="btn btn-sea"
            disabled={saving || presetNameInput.trim().length === 0}
            onClick={() => {
              const name = presetNameInput.trim();
              if (!name) return;
              const nextPreset: LaunchPreset = {
                id: `preset-${Date.now()}`,
                name,
                port: config.port,
                profileId: config.defaultProfileId ?? (config.profileMode === 'isolated' ? 'isolated' : 'system'),
                benchmarkUnboundedFps: config.benchmarkUnboundedFps,
                benchmarkDisableVsync: config.benchmarkDisableVsync,
                benchmarkWindowSize: config.benchmarkWindowSize,
                friendMode: config.friendMode,
                developerMode: Boolean(config.developerMode),
              };
              setPresetNameInput('');
              void commitConfig({ launchPresets: [...(config.launchPresets ?? []), nextPreset] });
            }}
          >
            UloĹľit aktuĂˇlnĂ­ jako preset
          </button>
        </div>

        {(config.launchPresets ?? []).length === 0 ? (
          <div className="empty-state">ZatĂ­m nemĂˇte uloĹľenĂ˝ ĹľĂˇdnĂ˝ preset nastavenĂ­.</div>
        ) : (
          <div className="list-stack">
            {(config.launchPresets ?? []).map((preset) => (
              <div key={preset.id} className="list-item" style={{ flexWrap: 'wrap', gap: '8px' }}>
                <div className="list-item-main">
                  {renamingPresetId === preset.id ? (
                    <div className="inline-group">
                      <input
                        type="text"
                        className="input"
                        value={renamePresetText}
                        onChange={(e) => setRenamePresetText(e.target.value)}
                      />
                      <button
                        type="button"
                        className="btn btn-sea"
                        onClick={() => {
                          const nextName = renamePresetText.trim();
                          if (!nextName) return;
                          const next = (config.launchPresets ?? []).map((p) =>
                            p.id === preset.id ? { ...p, name: nextName } : p
                          );
                          setRenamingPresetId(null);
                          void commitConfig({ launchPresets: next });
                        }}
                      >
                        UloĹľit
                      </button>
                      <button type="button" className="btn" onClick={() => setRenamingPresetId(null)}>
                        ZruĹˇit
                      </button>
                    </div>
                  ) : (
                    <div className="list-item-title">{preset.name}</div>
                  )}
                  <div className="list-item-sub">
                    Port {preset.port} Â· Profil: {preset.profileId}
                    {preset.benchmarkUnboundedFps ? ' Â· Unbounded FPS' : ''}
                    {preset.benchmarkDisableVsync ? ' Â· Bez V-Sync' : ''}
                    {preset.friendMode ? ' Â· Pro kamarĂˇda' : ''}
                    {preset.developerMode ? ' Â· VĂ˝vojĂˇĹ™' : ''}
                  </div>
                </div>
                <div className="inline-group">
                  <button
                    type="button"
                    className="btn btn-sea"
                    disabled={saving}
                    onClick={() => {
                      void commitConfig({
                        port: preset.port,
                        defaultProfileId: preset.profileId,
                        profileMode: preset.profileId === 'system' ? 'system' : 'isolated',
                        benchmarkUnboundedFps: preset.benchmarkUnboundedFps,
                        benchmarkDisableVsync: preset.benchmarkDisableVsync,
                        benchmarkWindowSize: preset.benchmarkWindowSize,
                        friendMode: preset.friendMode,
                        developerMode: preset.developerMode,
                      });
                    }}
                  >
                    PouĹľĂ­t
                  </button>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => {
                      setRenamingPresetId(preset.id);
                      setRenamePresetText(preset.name);
                    }}
                  >
                    PĹ™ejmenovat
                  </button>
                  <button
                    type="button"
                    className="btn btn-danger"
                    disabled={saving}
                    onClick={() => {
                      const next = (config.launchPresets ?? []).filter((p) => p.id !== preset.id);
                      void commitConfig({ launchPresets: next });
                    }}
                  >
                    Smazat
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">Aktualizace launcheru</h2>
            <span className="field-hint">
              NainstalovanĂˇ verze {launcherVersion}
              {launcherUpdate?.updateAvailable ? ` Â· dostupnĂˇ ${launcherUpdate.latestTag}` : ''}
            </span>
          </div>
          <button type="button" className="btn" disabled={checkingUpdates} onClick={onCheckUpdates}>
            {checkingUpdates ? 'Kontrolujiâ€¦' : 'Zkontrolovat aktualizace'}
          </button>
        </div>
        {launcherUpdate?.updateAvailable && (
          <p className="field-hint" style={{ marginBottom: 0 }}>
            {launcherUpdate.releaseNotes.trim().slice(0, 500) || 'InstalaÄŤnĂ­ balĂ­ÄŤek pro toto zaĹ™Ă­zenĂ­ je dostupnĂ˝ v hornĂ­m oznĂˇmenĂ­.'}
          </p>
        )}
        {launcherUpdaterError && <p role="status" className="field-hint" style={{ color: 'var(--copper)' }}>{launcherUpdaterError}</p>}
      </section>
    </>
  );
}

```

### T:\Tideland-Launcher\src\components\Sidebar.tsx
```
import type { ServerStatus, TabId } from '../types';

interface SidebarProps {
  activeTab: TabId;
  onSelectTab: (tab: TabId) => void;
  server: ServerStatus;
  effectivePort: number;
  friendMode: boolean;
  developerMode: boolean;
  launcherVersion: string | null;
}

const NAV_ITEMS: Array<{ id: TabId; label: string; icon: 'home' | 'versions' | 'storage' | 'benchmarks' | 'backups' | 'settings' }> = [
  { id: 'home', label: 'HlavnĂ­', icon: 'home' },
  { id: 'versions', label: 'Knihovna verzĂ­', icon: 'versions' },
  { id: 'storage', label: 'ĂšloĹľiĹˇtÄ›', icon: 'storage' },
  { id: 'benchmarks', label: 'Benchmarky', icon: 'benchmarks' },
  { id: 'backups', label: 'Savy & ZĂˇlohy', icon: 'backups' },
  { id: 'settings', label: 'NastavenĂ­', icon: 'settings' },
];

function NavIcon({ kind }: { kind: 'home' | 'versions' | 'storage' | 'benchmarks' | 'backups' | 'settings' }) {
  switch (kind) {
    case 'home':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5.5v-6h-5v6H4a1 1 0 0 1-1-1v-9.5Z" />
        </svg>
      );
    case 'versions':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <path d="M4 7.5 12 3l8 4.5-8 4.5L4 7.5Z" />
          <path d="M4 12.5 12 17l8-4.5" />
          <path d="M4 17.5 12 22l8-4.5" />
        </svg>
      );
    case 'storage':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <ellipse cx="12" cy="6" rx="8" ry="3" />
          <path d="M4 6v6c0 1.66 3.58 3 8 3s8-1.34 8-3V6" />
          <path d="M4 12v6c0 1.66 3.58 3 8 3s8-1.34 8-3v-6" />
        </svg>
      );
    case 'benchmarks':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <path d="M3 17l6-6 4 4 8-8" />
          <path d="M17 7h4v4" />
        </svg>
      );
    case 'backups':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <path d="M5 4h11l3 3v13a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1Z" />
          <path d="M8 4v5h7V4M8 21v-6h8v6" />
        </svg>
      );
    case 'settings':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.79 1 1.44 1.07H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51.93Z" />
        </svg>
      );
  }
}

export function Sidebar({
  activeTab,
  onSelectTab,
  server,
  effectivePort,
  friendMode,
  developerMode,
  launcherVersion,
}: SidebarProps) {
  return (
    <aside className="sidebar" aria-label="HlavnĂ­ navigace">
      <div className="brand-header">
        <div className="brand-emblem" aria-hidden="true">
          <svg width="24" height="24" viewBox="0 0 32 32" fill="none" strokeLinecap="round" strokeLinejoin="round">
            <path d="M8 16 16 4l8 12" stroke="#d98f62" strokeWidth="2.4" />
            <path d="M3 21c4-4 8-4 13 0s9 4 13 0" stroke="#d98f62" strokeWidth="2.2" />
            <path d="M3 27c4-4 8-4 13 0s9 4 13 0" stroke="#83b9b2" strokeWidth="2" />
          </svg>
        </div>
        <div className="brand-text">
          <span className="brand-wordmark">TIDELAND</span>
          <span className="brand-badge">{launcherVersion ? `LAUNCHER v${launcherVersion}` : 'LAUNCHER'}</span>
        </div>
      </div>

      {friendMode && (
        <div style={{ marginTop: '10px', padding: '0 4px' }}>
          <span className="badge badge-sea" style={{ width: '100%', justifyContent: 'center' }}>
            ReĹľim pro kamarĂˇda
          </span>
        </div>
      )}

      <nav className="sidebar-nav">
        {NAV_ITEMS.filter((item) => !((friendMode || !developerMode) && item.id === 'benchmarks')).map((item) => (
          <button
            key={item.id}
            type="button"
            className={`nav-item ${activeTab === item.id ? 'active' : ''}`}
            onClick={() => onSelectTab(item.id)}
          >
            <NavIcon kind={item.icon} />
            <span>{item.label}</span>
          </button>
        ))}
      </nav>

      <div className="sidebar-server-box" aria-live="polite">
        <div className="server-indicator-row">
          <span className={`status-dot ${server.running ? 'online' : 'offline'}`} />
          <span>{server.running ? 'Server bÄ›ĹľĂ­' : 'Server zastaven'}</span>
        </div>
        <div className="server-meta-line" title={server.url ?? `http://127.0.0.1:${effectivePort}/`}>
          {server.running ? `127.0.0.1:${server.port}` : `CĂ­lovĂ˝ port :${effectivePort}`}
        </div>
        {server.running && server.sourceLabel && (
          <div className="server-meta-line" title={server.sourceLabel}>
            {server.sourceLabel}
          </div>
        )}
      </div>
    </aside>
  );
}

```

### T:\Tideland-Launcher\src\components\StorageView.tsx
```
import { useEffect, useState } from 'react';
import { formatBytes, launcherApi } from '../api/launcher';
import type {
  InstalledVersion,
  IntegrityReport,
  LauncherConfig,
  ServerStatus,
  StorageUsageStats,
  UpdateCheckResult,
  VersionDiffReport,
} from '../types';

interface StorageViewProps {
  config: LauncherConfig;
  versions: InstalledVersion[];
  server: ServerStatus;
  storage: StorageUsageStats;
  updates: UpdateCheckResult | null;
  buildRunning: boolean;
  dataDir: string;
  onVerifyIntegrity: (id: string) => Promise<IntegrityReport | null>;
  onCreateManifest: (id: string) => Promise<IntegrityReport | null>;
  onReinstallVersion: (ver: InstalledVersion) => void;
  onRequestUninstallVersion: (ver: InstalledVersion) => void;
  onBuildBranch: (branch: string) => void;
  onClearGitCache: (mode: 'worktree' | 'all') => void;
  onOpenFolder: (
    target: 'data' | 'backups' | 'versions' | 'gitCache' | 'isolatedProfile' | 'browserProfiles' | 'devRepo'
  ) => void;
}

function formatGbMb(bytes: number): string {
  const gb = bytes / (1024 * 1024 * 1024);
  if (gb >= 1) {
    return `${gb.toFixed(2)} GB (${formatBytes(bytes)})`;
  }
  return formatBytes(bytes);
}

export function StorageView({
  config,
  versions,
  server,
  storage,
  updates,
  buildRunning,
  dataDir,
  onVerifyIntegrity,
  onCreateManifest,
  onReinstallVersion,
  onRequestUninstallVersion,
  onBuildBranch,
  onClearGitCache,
  onOpenFolder,
}: StorageViewProps) {
  const [reports, setReports] = useState<Record<string, IntegrityReport>>({});
  const [verifyingId, setVerifyingId] = useState<string | null>(null);
  const [diffIdA, setDiffIdA] = useState<string>('');
  const [diffIdB, setDiffIdB] = useState<string>('');
  const [diffReport, setDiffReport] = useState<VersionDiffReport | null>(null);
  const [diffError, setDiffError] = useState<string | null>(null);
  const [diffLoading, setDiffLoading] = useState(false);
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [diffPreviewImages, setDiffPreviewImages] = useState<string[]>([]);

  useEffect(() => {
    let cancelled = false;
    setDiffPreviewImages([]);
    const ver = versions.find((item) => item.id === diffReport?.idB);
    const urls = Array.from(
      (ver?.releaseNotes ?? '').matchAll(
        /https:\/\/(?:github\.com|raw\.githubusercontent\.com)\/rsvora-bit\/Tideland\/[^\s)"']+\.(?:png|jpe?g|webp)/gi
      )
    ).map((match) => match[0]).slice(0, 2);
    if (urls.length === 0) return () => { cancelled = true; };
    void Promise.all(urls.map((url) => launcherApi.fetchDiffPreview(url).catch(() => null))).then((images) => {
      if (!cancelled) setDiffPreviewImages(images.filter((image): image is string => image !== null));
    });
    return () => { cancelled = true; };
  }, [diffReport?.idB, versions]);

  const showGitCache = !config.friendMode && (config.developerMode ?? false);
  const visibleGitBytes = showGitCache ? storage.gitCacheBytes : 0;
  const totalApp =
    storage.versionsBytes +
    visibleGitBytes +
    (storage.saveBackupsBytes ?? 0) +
    (storage.browserProfilesBytes ?? 0);
  const denom = Math.max(totalApp, 1);
  const pctVersions = Math.round((storage.versionsBytes / denom) * 100);
  const pctGit = showGitCache ? Math.round((visibleGitBytes / denom) * 100) : 0;
  const pctBackups = Math.round(((storage.saveBackupsBytes ?? 0) / denom) * 100);
  const pctProfiles = Math.max(0, 100 - pctVersions - pctGit - pctBackups);

  const handleVerify = async (id: string) => {
    setVerifyingId(id);
    try {
      const rep = await onVerifyIntegrity(id);
      if (rep) setReports((prev) => ({ ...prev, [id]: rep }));
    } finally {
      setVerifyingId(null);
    }
  };

  const handleCreateBaseline = async (id: string) => {
    setVerifyingId(id);
    try {
      const rep = await onCreateManifest(id);
      if (rep) setReports((prev) => ({ ...prev, [id]: rep }));
    } finally {
      setVerifyingId(null);
    }
  };

  const handleCopyPath = async (id: string, p: string) => {
    try {
      await navigator.clipboard.writeText(p);
      setCopiedId(id);
      window.setTimeout(() => setCopiedId(null), 1600);
    } catch {
      // Ignore clipboard failures.
    }
  };

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">ĂšloĹľiĹˇtÄ› &amp; Integrita</h1>
          <p className="view-subtitle">
            PĹ™ehled vyuĹľitĂ­ disku, ovÄ›Ĺ™enĂ­ souborĹŻ (SHA-256 manifest), reinstalace a ÄŤiĹˇtÄ›nĂ­ cache.
          </p>
        </div>
        <div className="inline-group">
          <button type="button" className="btn" onClick={() => onOpenFolder('data')}>
            OtevĹ™Ă­t datovou sloĹľku
          </button>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">VyuĹľitĂ­ disku</h2>
            <span className="field-hint">
              Celkem launcher zabĂ­rĂˇ <strong>{formatGbMb(totalApp)}</strong>
              {storage.freeDiskBytes != null && (
                <> Â· VolnĂ© mĂ­sto na disku: <strong>{formatGbMb(storage.freeDiskBytes)}</strong></>
              )}
            </span>
          </div>
          <span className="badge badge-sea">{storage.versionCount} nainstalovanĂ˝ch verzĂ­</span>
        </div>

        <div
          style={{
            display: 'flex',
            height: '12px',
            borderRadius: '6px',
            overflow: 'hidden',
            background: 'rgba(255,255,255,0.06)',
            margin: '10px 0',
          }}
          aria-label="RozloĹľenĂ­ mĂ­sta na disku"
        >
          <div style={{ width: `${pctVersions}%`, background: 'var(--copper)' }} title={`Verze: ${formatBytes(storage.versionsBytes)}`} />
          {!config.friendMode && (config.developerMode ?? false) && (
            <div style={{ width: `${pctGit}%`, background: 'var(--sea)' }} title={`git-cache: ${formatBytes(storage.gitCacheBytes)}`} />
          )}
          <div style={{ width: `${pctBackups}%`, background: '#6fa88f' }} title={`ZĂˇlohy: ${formatBytes(storage.saveBackupsBytes ?? 0)}`} />
          <div style={{ width: `${pctProfiles}%`, background: '#8a8f98' }} title={`Profily: ${formatBytes(storage.browserProfilesBytes ?? 0)}`} />
        </div>

        <div className="inline-group" style={{ flexWrap: 'wrap', gap: '14px' }}>
          <span className="field-hint">â—Ź Verze: <strong>{formatBytes(storage.versionsBytes)}</strong></span>
          {!config.friendMode && (config.developerMode ?? false) && (
            <span className="field-hint">â—Ź git-cache: <strong>{formatBytes(storage.gitCacheBytes)}</strong></span>
          )}
          <span className="field-hint">â—Ź ZĂˇlohy savĹŻ: <strong>{formatBytes(storage.saveBackupsBytes ?? 0)}</strong></span>
          <span className="field-hint">â—Ź Profily prohlĂ­ĹľeÄŤe: <strong>{formatBytes(storage.browserProfilesBytes ?? 0)}</strong></span>
        </div>
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">NainstalovanĂ© buildy ({versions.length})</h2>
          <button type="button" className="btn" onClick={() => onOpenFolder('versions')}>
            OtevĹ™Ă­t sloĹľku verzĂ­
          </button>
        </div>

        {versions.length === 0 ? (
          <div className="empty-state">
            <strong>Ĺ˝ĂˇdnĂ˝ build nenĂ­ nainstalovanĂ˝</strong>
            <span>Nainstalujte verzi v KnihovnÄ› verzĂ­.</span>
          </div>
        ) : (
          <div className="item-list">
            {versions.map((ver) => {
              const installDir = ver.distPath.replace(/[\\/]dist$/, '');
              const isServedNow = server.running && server.sourceId === `version:${ver.id}`;
              const rep = reports[ver.id];
              const branchUpdate = ver.branch
                ? updates?.branchUpdates.find((b) => b.branch === ver.branch && b.updateAvailable)
                : undefined;

              const isActive = config.activeSource === `version:${ver.id}`;
              const isLatestForBranch = Boolean(
                ver.branch &&
                  versions.find((other) => other.branch === ver.branch)?.id === ver.id
              );

              return (
                <div key={ver.id} className="list-row" style={{ flexDirection: 'column', alignItems: 'stretch' }}>
                  <div className="list-row-split">
                    <div className="list-row-main">
                      <div className="list-row-title">
                        <span>{ver.customLabel || ver.name}</span>
                        {isActive && <span className="badge badge-sea">AktivnĂ­</span>}
                        {isLatestForBranch && <span className="badge badge-success">NejnovÄ›jĹˇĂ­</span>}
                        {ver.pinned && <span className="badge">PĹ™ipnuto</span>}
                        <span className="badge">{formatBytes(ver.sizeBytes)}</span>
                        {ver.fileCount != null && <span className="badge">{ver.fileCount} souborĹŻ</span>}
                        {isServedNow && <span className="badge badge-success">BÄ›ĹľĂ­ na serveru</span>}
                        {rep && rep.ok && <span className="badge badge-success">Integrita OK ({rep.checkedCount})</span>}
                        {rep && !rep.ok && !rep.hasManifest && (
                          <span className="badge badge-warn">ChybĂ­ manifest.json</span>
                        )}
                        {rep && !rep.ok && rep.hasManifest && (
                          <span className="badge badge-error">
                            PoĹˇkozeno ({rep.missingFiles.length} chybĂ­, {rep.corruptedFiles.length} zmÄ›nÄ›no)
                          </span>
                        )}
                      </div>
                      <div className="list-row-sub">
                        <code className="inline-code-chip" title={installDir}>{installDir}</code>
                        {ver.lastPlayedAt && <span>Naposledy hrĂˇno: {ver.lastPlayedAt}</span>}
                      </div>
                    </div>

                    <div className="list-row-actions">
                      {branchUpdate && !buildRunning && (
                        <button type="button" className="btn btn-sea" onClick={() => onBuildBranch(branchUpdate.branch)}>
                          Aktualizovat ({branchUpdate.remoteShortSha})
                        </button>
                      )}
                      <button type="button" className="btn" onClick={() => handleCopyPath(ver.id, installDir)}>
                        {copiedId === ver.id ? 'ZkopĂ­rovĂˇno' : 'KopĂ­rovat cestu'}
                      </button>
                      <button
                        type="button"
                        className="btn"
                        disabled={verifyingId === ver.id}
                        onClick={() => void handleVerify(ver.id)}
                      >
                        {verifyingId === ver.id ? 'OvÄ›Ĺ™ujiâ€¦' : 'OvÄ›Ĺ™it soubory'}
                      </button>
                      {rep && !rep.hasManifest && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          disabled={verifyingId === ver.id}
                          onClick={() => void handleCreateBaseline(ver.id)}
                        >
                          VytvoĹ™it zĂˇkladnĂ­ manifest
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn"
                        disabled={buildRunning}
                        onClick={() => onReinstallVersion(ver)}
                      >
                        Reinstalovat
                      </button>
                      <button
                        type="button"
                        className="btn btn-danger"
                        onClick={() => onRequestUninstallVersion(ver)}
                      >
                        Odinstalovat
                      </button>
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>

      {!config.friendMode && (config.developerMode ?? false) && (
        <section className="glass-card">
          <div className="card-header-row">
            <div>
              <h2 className="card-title">VĂ˝vojĂˇĹ™skĂˇ cache &amp; profily prohlĂ­ĹľeÄŤe</h2>
              <span className="field-hint">KoĹ™en dat: <code>{dataDir}</code></span>
            </div>
          </div>
          <div className="item-list">
            <div className="list-row">
              <div className="list-row-main">
                <div className="list-row-title">
                  <span>git-cache/repo</span>
                  <span className="badge">{formatBytes(storage.gitCacheRepoBytes ?? 0)}</span>
                </div>
                <div className="list-row-sub"><span>InternĂ­ klon repozitĂˇĹ™e Tideland pro build vÄ›tvĂ­.</span></div>
              </div>
              <div className="list-row-actions">
                <button type="button" className="btn" onClick={() => onOpenFolder('gitCache')}>OtevĹ™Ă­t sloĹľku</button>
                <button type="button" className="btn btn-danger" disabled={buildRunning} onClick={() => onClearGitCache('all')}>
                  VyÄŤistit celou git-cache
                </button>
              </div>
            </div>

            <div className="list-row">
              <div className="list-row-main">
                <div className="list-row-title">
                  <span>git-cache/build-worktree</span>
                  <span className="badge">{formatBytes(storage.gitCacheWorktreeBytes ?? 0)}</span>
                  <span className="badge">node_modules: {formatBytes(storage.gitCacheNodeModulesBytes ?? 0)}</span>
                </div>
                <div className="list-row-sub"><span>PracovnĂ­ strom pro npm ci a npm run build.</span></div>
              </div>
              <div className="list-row-actions">
                <button type="button" className="btn btn-danger" disabled={buildRunning} onClick={() => onClearGitCache('worktree')}>
                  VyÄŤistit build-worktree
                </button>
              </div>
            </div>

            <div className="list-row">
              <div className="list-row-main">
                <div className="list-row-title">
                  <span>browser-profiles</span>
                  <span className="badge">{formatBytes(storage.browserProfilesBytes ?? 0)}</span>
                </div>
                <div className="list-row-sub"><span>IzolovanĂ© profily prohlĂ­ĹľeÄŤe a jejich localStorage.</span></div>
              </div>
              <div className="list-row-actions">
                <button type="button" className="btn" onClick={() => onOpenFolder('browserProfiles')}>OtevĹ™Ă­t sloĹľku profilĹŻ</button>
              </div>
            </div>
          </div>
        </section>
      )}

      {config.diskLimitGb &&
        totalApp > config.diskLimitGb * 1024 * 1024 * 1024 && (
          <div className="banner banner-warn">
            VyuĹľitĂ­ mĂ­sta launcherem ({formatGbMb(totalApp)}) pĹ™ekroÄŤilo
            nastavenĂ˝ limit {config.diskLimitGb} GB. ZvaĹľte vyÄŤiĹˇtÄ›nĂ­ starĂ˝ch nepĹ™ipnutĂ˝ch buildĹŻ
            nebo <code>build-worktree</code>.
          </div>
        )}

      {versions.length >= 2 && (
        <section className="glass-card">
          <div className="card-header-row">
            <div>
              <h2 className="card-title">PorovnĂˇnĂ­ dvou buildĹŻ (Slot Diff)</h2>
              <span className="field-hint">
                PorovnĂˇ soubory, velikost a zmÄ›ny mezi dvÄ›ma nainstalovanĂ˝mi sloty podle manifest.json.
              </span>
            </div>
          </div>
          <div className="inline-group" style={{ flexWrap: 'wrap', marginBottom: '12px' }}>
            <select
              className="select"
              aria-label="Build A"
              value={diffIdA}
              onChange={(e) => setDiffIdA(e.target.value)}
            >
              <option value="">Vyberte build Aâ€¦</option>
              {versions.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.customLabel || v.name} ({v.id})
                </option>
              ))}
            </select>
            <span>â†’</span>
            <select
              className="select"
              aria-label="Build B"
              value={diffIdB}
              onChange={(e) => setDiffIdB(e.target.value)}
            >
              <option value="">Vyberte build Bâ€¦</option>
              {versions.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.customLabel || v.name} ({v.id})
                </option>
              ))}
            </select>
            <button
              type="button"
              className="btn btn-sea"
              disabled={!diffIdA || !diffIdB || diffIdA === diffIdB || diffLoading}
              onClick={() => {
                setDiffLoading(true);
                setDiffError(null);
                void launcherApi
                  .compareVersions(diffIdA, diffIdB)
                  .then((res) => setDiffReport(res))
                  .catch((err) => setDiffError(err?.message ?? String(err)))
                  .finally(() => setDiffLoading(false));
              }}
            >
              {diffLoading ? 'PorovnĂˇvĂˇmâ€¦' : 'Porovnat'}
            </button>
          </div>
          {diffError && <div className="banner banner-error">{diffError}</div>}
          {diffReport && (
            <div className="list-stack">
              <div className="list-row">
                <div className="list-row-main">
                  <div className="list-row-title">
                    {diffReport.idA} â†’ {diffReport.idB}
                  </div>
                  <div className="list-row-sub">
                    <span>
                      Velikost: {formatBytes(diffReport.sizeBytesA)} â†’{' '}
                      {formatBytes(diffReport.sizeBytesB)} (
                      {diffReport.sizeDeltaBytes >= 0 ? '+' : ''}
                      {formatBytes(Math.abs(diffReport.sizeDeltaBytes))})
                    </span>
                    <span>
                      Soubory: {diffReport.fileCountA} â†’ {diffReport.fileCountB}
                    </span>
                    <span className="badge badge-success">+{diffReport.addedFiles.length} pĹ™idĂˇno</span>
                    <span className="badge badge-sea">~{diffReport.changedFiles.length} zmÄ›nÄ›no</span>
                    <span className="badge">-{diffReport.removedFiles.length} odebrĂˇno</span>
                  </div>
                  {(diffReport.addedFiles.length > 0 || diffReport.changedFiles.length > 0) && (
                    <div className="list-row-sub" style={{ marginTop: '6px', flexWrap: 'wrap' }}>
                      {diffReport.addedFiles.slice(0, 4).map((f) => (
                        <code key={`add-${f}`} className="inline-code-chip">+ {f}</code>
                      ))}
                      {diffReport.changedFiles.slice(0, 4).map((f) => (
                        <code key={`chg-${f}`} className="inline-code-chip">~ {f}</code>
                      ))}
                    </div>
                  )}
                  {(() => {
                    if (diffPreviewImages.length === 0) {
                      return (
                        <span className="field-hint" style={{ marginTop: '6px' }}>
                          Pro toto srovnĂˇnĂ­ nenĂ­ dostupnĂ˝ bezpeÄŤnÄ› ovÄ›Ĺ™enĂ˝ nĂˇhled zmÄ›n.
                        </span>
                      );
                    }
                    return (
                      <div style={{ display: 'flex', gap: '10px', flexWrap: 'wrap', marginTop: '8px' }}>
                        {diffPreviewImages.map((src, index) => (
                          <img
                            key={`${diffReport.idB}-${index}`}
                            src={src}
                            alt={`NĂˇhled zmÄ›n ${diffReport.idB}`}
                            style={{
                              maxWidth: '280px',
                              borderRadius: '8px',
                              border: '1px solid rgba(235, 234, 221, 0.14)',
                            }}
                          />
                        ))}
                      </div>
                    );
                  })()}
                </div>
              </div>
            </div>
          )}
        </section>
      )}
    </>
  );
}

```

### T:\Tideland-Launcher\src\components\VersionsView.tsx
```
import { useMemo, useState } from 'react';
import { formatBytes, launcherApi } from '../api/launcher';
import type {
  DownloadProgressEvent,
  GithubReleaseInfo,
  InstalledVersion,
  LauncherConfig,
  ServerStatus,
  StorageUsageStats,
  StructuredChangelog,
  UpdateCheckResult,
} from '../types';
import { ChangelogPanel } from './ChangelogPanel';

interface VersionsViewProps {
  loading: boolean;
  config: LauncherConfig;
  versions: InstalledVersion[];
  server: ServerStatus;
  storage: StorageUsageStats;
  updates: UpdateCheckResult | null;
  checkingUpdates: boolean;
  buildRunning: boolean;
  downloadProgress: DownloadProgressEvent | null;
  importingZip: boolean;
  onImportZip: () => void;
  onImportBundle: () => void;
  onExportBundle: (ver: InstalledVersion) => void;
  onActivateVersion: (id: string) => void;
  onTogglePinVersion: (id: string, pinned: boolean) => void;
  onUpdateVersionMeta: (id: string, customLabel: string | null, note: string | null) => Promise<void>;
  onSaveConfig: (next: LauncherConfig) => Promise<void>;
  onReinstallVersion: (ver: InstalledVersion) => void;
  onRequestUninstallVersion: (ver: InstalledVersion) => void;
  onCreateShortcut: (ver: InstalledVersion) => void;
  onRequestCleanupUnpinned: () => void;
  onCheckUpdates: (force: boolean) => void;
  onBuildBranch: (branch: string) => void;
  onToggleTrackBranch: (branch: string) => void;
  onDownloadRelease: (release: GithubReleaseInfo) => void;
  onBuildTag: (release: GithubReleaseInfo) => void;
  onOpenReleaseUrl: (url: string) => void;
  onOpenVersionsFolder: () => void;
}

export function VersionsView({
  loading,
  config,
  versions,
  server,
  storage,
  updates,
  checkingUpdates,
  buildRunning,
  downloadProgress,
  importingZip,
  onImportZip,
  onImportBundle,
  onExportBundle,
  onActivateVersion,
  onTogglePinVersion,
  onUpdateVersionMeta,
  onSaveConfig,
  onReinstallVersion,
  onRequestUninstallVersion,
  onCreateShortcut,
  onRequestCleanupUnpinned,
  onCheckUpdates,
  onBuildBranch,
  onToggleTrackBranch,
  onDownloadRelease,
  onBuildTag,
  onOpenReleaseUrl,
  onOpenVersionsFolder,
}: VersionsViewProps) {
  const [openNotesTag, setOpenNotesTag] = useState<string | null>(null);
  const [parsedNotes, setParsedNotes] = useState<Record<string, StructuredChangelog>>({});
  const [searchQuery, setSearchQuery] = useState('');
  const [sourceFilter, setSourceFilter] = useState<'all' | 'branch' | 'github' | 'zip' | 'pinned'>('all');
  const [sortBy, setSortBy] = useState<'lastPlayed' | 'installedAt' | 'size' | 'name'>('installedAt');
  const [editingId, setEditingId] = useState<string | null>(null);
  const [portError, setPortError] = useState<string | null>(null);
  const [editLabel, setEditLabel] = useState('');
  const [editNote, setEditNote] = useState('');
  const [portDrafts, setPortDrafts] = useState<Record<string, string>>({});

  const filteredVersions = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    const list = versions.filter((v) => {
      if (sourceFilter === 'pinned' && !v.pinned) return false;
      if (sourceFilter !== 'all' && sourceFilter !== 'pinned' && v.source !== sourceFilter) return false;
      if (!q) return true;
      return (
        v.name.toLowerCase().includes(q) ||
        (v.customLabel ?? '').toLowerCase().includes(q) ||
        (v.note ?? '').toLowerCase().includes(q) ||
        v.id.toLowerCase().includes(q) ||
        (v.branch ?? '').toLowerCase().includes(q)
      );
    });
    list.sort((a, b) => {
      switch (sortBy) {
        case 'lastPlayed':
          return (b.lastPlayedAt ?? '').localeCompare(a.lastPlayedAt ?? '');
        case 'size':
          return b.sizeBytes - a.sizeBytes;
        case 'name':
          return (a.customLabel || a.name).localeCompare(b.customLabel || b.name);
        case 'installedAt':
        default:
          return b.installedAt.localeCompare(a.installedAt);
      }
    });
    return list;
  }, [versions, searchQuery, sourceFilter, sortBy]);

  const toggleNotes = async (rel: GithubReleaseInfo) => {
    if (openNotesTag === rel.tagName) {
      setOpenNotesTag(null);
      return;
    }
    setOpenNotesTag(rel.tagName);
    if (!parsedNotes[rel.tagName] && rel.body.trim().length > 0) {
      try {
        const preview = await launcherApi.parseReleaseNotes(rel.tagName, rel.body);
        setParsedNotes((prev) => ({ ...prev, [rel.tagName]: preview }));
      } catch {
        // Ignore parse failure gracefully.
      }
    }
  };

  const releases = updates?.releases ?? [];
  const remoteBranches = updates?.remoteBranches ?? [];
  const branchUpdates = updates?.branchUpdates ?? [];

  const visibleBranches = config.friendMode
    ? remoteBranches.filter((b) => b.isMain)
    : remoteBranches;

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Knihovna verzĂ­ &amp; vÄ›tvĂ­</h1>
          <p className="view-subtitle">
            {config.friendMode
              ? 'OficiĂˇlnĂ­ verze z GitHub Releases, sestavenĂ­ vÄ›tve main a lokĂˇlnĂ­ .zip buildy.'
              : 'InternĂ­ git-cache pro vÄ›tve main / dev/*, import .zip buildĹŻ i GitHub Releases.'}
          </p>
        </div>
        <div className="inline-group" style={{ flexWrap: 'wrap' }}>
          <button
            type="button"
            className="btn"
            disabled={checkingUpdates}
            onClick={() => onCheckUpdates(true)}
          >
            {checkingUpdates ? 'Kontrolujiâ€¦' : 'Zkontrolovat aktualizace'}
          </button>
          <button type="button" className="btn" onClick={onOpenVersionsFolder}>
            OtevĹ™Ă­t sloĹľku verzĂ­
          </button>
          <button
            type="button"
            className="btn btn-sea"
            disabled={importingZip}
            onClick={onImportZip}
          >
            {importingZip ? 'Rozbaluji archivâ€¦' : '+ Importovat .zip build'}
          </button>
          <button
            type="button"
            className="btn"
            disabled={importingZip}
            onClick={onImportBundle}
          >
            + Importovat balĂ­ÄŤek
          </button>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">
              VÄ›tve repozitĂˇĹ™e ({visibleBranches.length})
            </h2>
            <span className="field-hint">
              Buildy probĂ­hajĂ­ izolovanÄ› v internĂ­ sloĹľce <code>git-cache</code> â€” nikdy nemÄ›nĂ­
              tvĹŻj lokĂˇlnĂ­ pracovnĂ­ repozitĂˇĹ™.
            </span>
          </div>
          {updates && (
            <span className="badge">Naposledy ovÄ›Ĺ™eno: {updates.checkedAt}</span>
          )}
        </div>

        {checkingUpdates && !updates ? (
          <div className="loading-state">
            <strong>NaÄŤĂ­tĂˇm vÄ›tve a stav aktualizacĂ­â€¦</strong>
          </div>
        ) : updates && !updates.gitAvailable ? (
          <div className="banner banner-warn">
            <span>
              {updates.gitError ??
                'Git nenĂ­ v systĂ©mu nainstalovĂˇn. PouĹľij import .zip nebo GitHub Releases.'}
            </span>
          </div>
        ) : updates?.gitError && visibleBranches.length === 0 ? (
          <div className="banner banner-error">
            <span>{updates.gitError}</span>
            <button type="button" className="btn" onClick={() => onCheckUpdates(true)}>
              Zkusit znovu
            </button>
          </div>
        ) : visibleBranches.length === 0 ? (
          <div className="empty-state">
            <strong>VÄ›tve jeĹˇtÄ› nebyly naÄŤteny</strong>
            <span>KliknÄ›te na â€žZkontrolovat aktualizaceâ€ś pro naÄŤtenĂ­ vÄ›tvĂ­ z GitHubu.</span>
          </div>
        ) : (
          <div className="item-list">
            {updates?.gitError && (
              <div className="banner banner-warn">
                <span>{updates.gitError}</span>
              </div>
            )}
            {visibleBranches.map((branch) => {
              const info = branchUpdates.find((b) => b.branch === branch.name);
              const isTracked = config.trackedBranches.includes(branch.name);

              return (
                <div key={branch.name} className="list-row">
                  <div className="list-row-main">
                    <div className="list-row-title">
                      <span>{branch.name}</span>
                      <code className="inline-code-chip">{branch.shortSha}</code>
                      {branch.isMain && <span className="badge badge-sea">StabilnĂ­</span>}
                      {info?.updateAvailable && (
                        <span className="badge badge-warn">
                          {info.notInstalledYet
                            ? 'ZatĂ­m nesestaveno'
                            : info.commitsAhead !== null
                              ? `+${info.commitsAhead} novĂ˝ch commitĹŻ`
                              : 'NovÄ›jĹˇĂ­ commit'}
                        </span>
                      )}
                      {info && !info.updateAvailable && (
                        <span className="badge badge-success">AktuĂˇlnĂ­</span>
                      )}
                      {info?.ciStatus && (config.developerMode ?? false) && (
                        <span
                          className={`badge ${
                            info.ciStatus.state === 'success'
                              ? 'badge-success'
                              : info.ciStatus.state === 'failure'
                                ? 'badge-error'
                                : 'badge-warn'
                          }`}
                        >
                          {info.ciStatus.summary}
                        </span>
                      )}
                    </div>
                    <div className="list-row-sub">
                      <span>
                        NainstalovanĂ˝ commit:{' '}
                        {info?.installedShortSha ?? 'ĹľĂˇdnĂ˝'}
                      </span>
                      {info && info.newCommits.length > 0 && (
                        <span>
                          PoslednĂ­ zmÄ›na: {info.newCommits[0]?.message ?? ''}
                        </span>
                      )}
                    </div>
                  </div>
                  <div className="list-row-actions">
                    {!config.friendMode && (config.developerMode ?? false) && (
                      <button
                        type="button"
                        className={`btn ${isTracked ? 'btn-sea' : ''}`}
                        onClick={() => onToggleTrackBranch(branch.name)}
                      >
                        {isTracked ? 'SledovĂˇno' : 'Sledovat'}
                      </button>
                    )}
                    <button
                      type="button"
                      className="btn btn-sea"
                      disabled={buildRunning}
                      onClick={() => onBuildBranch(branch.name)}
                    >
                      {buildRunning
                        ? 'ProbĂ­hĂˇ buildâ€¦'
                        : info?.installedVersionId
                          ? info.updateAvailable
                            ? 'Sestavit aktualizaci'
                            : 'PĹ™estavit'
                          : 'Sestavit vÄ›tev'}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">NainstalovanĂ© buildy ({versions.length})</h2>
            <span className="field-hint">
              Disk: <code>versions/</code> {formatBytes(storage.versionsBytes)} Â·{' '}
              <code>git-cache/</code> {formatBytes(storage.gitCacheBytes)}
            </span>
          </div>
          <button
            type="button"
            className="btn btn-danger"
            disabled={storage.unpinnedDeletableCount === 0}
            onClick={onRequestCleanupUnpinned}
          >
            VyÄŤistit starĂ© nepĹ™ipnutĂ© buildy ({storage.unpinnedDeletableCount})
          </button>
        </div>

        {loading ? (
          <div className="loading-state">
            <strong>NaÄŤĂ­tĂˇm nainstalovanĂ© verzeâ€¦</strong>
          </div>
        ) : versions.length === 0 ? (
          <div className="empty-state">
            <strong>ZatĂ­m nemĂˇte nainstalovanĂ˝ ĹľĂˇdnĂ˝ build</strong>
            <span>
              KliknÄ›te na â€žSestavit vÄ›tevâ€ś vĂ˝Ĺˇe nebo na â€ž+ Importovat .zip buildâ€ś.
            </span>
          </div>
        ) : (
          <div className="item-list">
            <div className="inline-group" style={{ flexWrap: 'wrap', gap: '8px', marginBottom: '6px' }}>
              <input
                type="search"
                className="input"
                style={{ flex: '1 1 200px' }}
                placeholder="Hledat podle nĂˇzvu, poznĂˇmky, vÄ›tve nebo IDâ€¦"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
              />
              <select
                className="select"
                style={{ flex: '0 1 180px' }}
                aria-label="Filtrovat podle zdroje"
                value={sourceFilter}
                onChange={(e) => setSourceFilter(e.target.value as typeof sourceFilter)}
              >
                <option value="all">VĹˇe ({versions.length})</option>
                <option value="branch">VÄ›tve</option>
                <option value="github">GitHub Releases</option>
                <option value="zip">LokĂˇlnĂ­ ZIP</option>
                <option value="pinned">PĹ™ipnutĂ©</option>
              </select>
              <select
                className="select"
                style={{ flex: '0 1 180px' }}
                aria-label="Ĺadit verze"
                value={sortBy}
                onChange={(e) => setSortBy(e.target.value as typeof sortBy)}
              >
                <option value="installedAt">Datum instalace</option>
                <option value="lastPlayed">PoslednĂ­ spuĹˇtÄ›nĂ­</option>
                <option value="size">Velikost</option>
                <option value="name">NĂˇzev</option>
              </select>
            </div>
            {filteredVersions.map((ver) => {
              const isActive = config.activeSource === `version:${ver.id}`;
              const isServedNow =
                server.running && server.sourceId === `version:${ver.id}`;
              const customPort = config.versionPorts?.[ver.id];
              const effectiveSlotPort =
                customPort ??
                (config.perChannelPort && ver.branch?.startsWith('dev/')
                  ? Math.min(65535, config.port + 1)
                  : config.port);
              const assignedProfileId =
                config.versionProfiles?.[ver.id] ??
                config.defaultProfileId ??
                config.profileMode;
              const isEditing = editingId === ver.id;
              const branchUpdate = ver.branch
                ? branchUpdates.find((b) => b.branch === ver.branch && b.updateAvailable)
                : undefined;

              return (
                <div
                  key={ver.id}
                  className={`list-row ${isActive ? 'is-active' : ''}`}
                  style={{ flexDirection: 'column', alignItems: 'stretch', gap: '8px' }}
                >
                  <div className="list-row-split">
                    <div className="list-row-main">
                      <div className="list-row-title">
                        <span>{ver.customLabel || ver.name}</span>
                        <span className="badge">{ver.version}</span>
                        <span className="badge">
                          {ver.source === 'branch'
                            ? `VÄ›tev: ${ver.branch ?? ''}`
                            : ver.source === 'github'
                              ? 'GitHub'
                              : 'ZIP'}
                        </span>
                        {ver.commitSha && (
                          <code className="inline-code-chip">{ver.commitSha.slice(0, 7)}</code>
                        )}
                        <span className="badge" title="EfektivnĂ­ port slotu">:{effectiveSlotPort}</span>
                        {ver.pinned && <span className="badge badge-warn">PĹ™ipnuto</span>}
                        {isActive && <span className="badge badge-sea">AktivnĂ­</span>}
                        {isServedNow && <span className="badge badge-success">BÄ›ĹľĂ­ na serveru</span>}
                      </div>
                      <div className="list-row-sub">
                        <span>ID: {ver.id}</span>
                        <span>Velikost: {formatBytes(ver.sizeBytes)}</span>
                        <span>NainstalovĂˇno: {ver.installedAt}</span>
                        {ver.lastPlayedAt && (
                          <span>
                            HrĂˇno: {ver.lastPlayedAt} ({ver.playCount ?? 0}Ă—
                            {(ver.playtimeSeconds ?? 0) > 0
                              ? `, ${Math.floor((ver.playtimeSeconds ?? 0) / 3600)} h ${Math.floor(((ver.playtimeSeconds ?? 0) % 3600) / 60)} m`
                              : ''}
                            )
                          </span>
                        )}
                        {ver.note && <span>PoznĂˇmka: {ver.note}</span>}
                        {ver.commitMessage && (
                          <span title={ver.commitMessage}>Commit: {ver.commitMessage}</span>
                        )}
                      </div>
                    </div>
                    <div className="list-row-actions">
                      {branchUpdate && !buildRunning && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          onClick={() => onBuildBranch(branchUpdate.branch)}
                        >
                          Aktualizovat ({branchUpdate.remoteShortSha})
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn"
                        onClick={() => {
                          if (isEditing) {
                            setEditingId(null);
                          } else {
                            setEditingId(ver.id);
                            setEditLabel(ver.customLabel ?? '');
                            setEditNote(ver.note ?? '');
                            setPortDrafts((prev) => ({
                              ...prev,
                              [ver.id]: customPort ? String(customPort) : '',
                            }));
                          }
                        }}
                      >
                        {isEditing ? 'ZruĹˇit Ăşpravy' : 'Upravit'}
                      </button>
                      <button
                        type="button"
                        className={`btn ${ver.pinned ? 'btn-sea' : ''}`}
                        onClick={() => onTogglePinVersion(ver.id, !ver.pinned)}
                      >
                        {ver.pinned ? 'Odepnout' : 'PĹ™ipnout'}
                      </button>
                      <button
                        type="button"
                        className="btn"
                        onClick={() => onExportBundle(ver)}
                      >
                        Exportovat balĂ­ÄŤek (.zip)
                      </button>
                      <button
                        type="button"
                        className={`btn ${isActive ? '' : 'btn-sea'}`}
                        disabled={isActive}
                        onClick={() => onActivateVersion(ver.id)}
                      >
                        {isActive ? 'VybrĂˇno' : 'PouĹľĂ­t'}
                      </button>
                      {(config.developerMode ?? false) && (
                        <button
                          type="button"
                          className="btn"
                          onClick={() => onCreateShortcut(ver)}
                        >
                          ZĂˇstupce na plochu
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn"
                        disabled={buildRunning}
                        onClick={() => onReinstallVersion(ver)}
                      >
                        Reinstalovat
                      </button>
                      <button
                        type="button"
                        className="btn btn-danger"
                        disabled={isServedNow}
                        title={
                          isServedNow
                            ? 'Verzi prĂˇvÄ› pouĹľĂ­vĂˇ bÄ›ĹľĂ­cĂ­ server. Nejprve server zastavte.'
                            : 'Smazat nainstalovanou verzi'
                        }
                        onClick={() => onRequestUninstallVersion(ver)}
                      >
                        Odinstalovat
                      </button>
                    </div>
                  </div>

                  {isEditing && (
                    <div
                      style={{
                        display: 'flex',
                        flexWrap: 'wrap',
                        gap: '8px',
                        paddingTop: '8px',
                        borderTop: '1px solid var(--border-glass)',
                      }}
                    >
                      <input
                        type="text"
                        className="input"
                        style={{ flex: '1 1 160px' }}
                        placeholder="VlastnĂ­ nĂˇzev (napĹ™. RTX 5060 baseline)â€¦"
                        value={editLabel}
                        onChange={(e) => setEditLabel(e.target.value)}
                      />
                      <input
                        type="text"
                        className="input"
                        style={{ flex: '2 1 220px' }}
                        placeholder="PoznĂˇmka ke slotuâ€¦"
                        value={editNote}
                        onChange={(e) => setEditNote(e.target.value)}
                      />
                      <input
                        type="number"
                        min={1024}
                        max={65535}
                        className="input input-mono"
                        style={{ width: '100px' }}
                        placeholder={String(config.port)}
                        value={portDrafts[ver.id] ?? (customPort ? String(customPort) : '')}
                        onChange={(e) =>
                          setPortDrafts((prev) => ({ ...prev, [ver.id]: e.target.value }))
                        }
                      />
                      <select
                        className="select"
                        aria-label="Profil prohlĂ­ĹľeÄŤe pro slot"
                        value={assignedProfileId}
                        onChange={(e) => {
                          const nextProfiles = { ...(config.versionProfiles ?? {}) };
                          nextProfiles[ver.id] = e.target.value;
                          void onSaveConfig({ ...config, versionProfiles: nextProfiles });
                        }}
                      >
                        {(config.browserProfiles ?? []).map((p) => (
                          <option key={p.id} value={p.id}>
                            Profil: {p.name}
                          </option>
                        ))}
                      </select>
                      <button
                        type="button"
                        className="btn btn-sea"
                        onClick={() => {
                          const rawPort = (portDrafts[ver.id] ?? '').trim();
                          const nextPorts = { ...(config.versionPorts ?? {}) };
                          if (!rawPort) {
                            delete nextPorts[ver.id];
                          } else {
                            const n = Number(rawPort);
                            if (!Number.isInteger(n) || n < 1024 || n > 65535) {
                              setPortError(`NeplatnĂ˝ port "${rawPort}". Povoleno je 1024â€“65535.`);
                              return;
                            }
                            nextPorts[ver.id] = n;
                          }
                          setPortError(null);
                          void (async () => {
                            await onUpdateVersionMeta(
                              ver.id,
                              editLabel.trim() || null,
                              editNote.trim() || null
                            );
                            await onSaveConfig({ ...config, versionPorts: nextPorts });
                            setEditingId(null);
                          })();
                        }}
                      >
                        UloĹľit
                      </button>
                      {portError && <span className="field-error">{portError}</span>}
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">GitHub Releases â€” rsvora-bit/Tideland</h2>
            <span className="field-hint">
              StahovĂˇnĂ­ je povoleno vĂ˝hradnÄ› pĹ™es HTTPS z GitHubu (pĹ™ipravenĂ˝ asset <code>.zip</code>).
            </span>
          </div>
          <button
            type="button"
            className="btn"
            disabled={checkingUpdates}
            onClick={() => onCheckUpdates(true)}
          >
            {checkingUpdates ? 'NaÄŤĂ­tĂˇmâ€¦' : 'Obnovit seznam'}
          </button>
        </div>

        {checkingUpdates && releases.length === 0 ? (
          <div className="loading-state">
            <strong>NaÄŤĂ­tĂˇm vydĂˇnĂ­ z GitHub Releasesâ€¦</strong>
          </div>
        ) : updates?.releasesError && releases.length === 0 ? (
          <div className="banner banner-error">
            <span>{updates.releasesError}</span>
            <button type="button" className="btn" onClick={() => onCheckUpdates(true)}>
              Zkusit znovu
            </button>
          </div>
        ) : releases.length === 0 ? (
          <div className="empty-state">
            <strong>Na GitHubu zatĂ­m nejsou ĹľĂˇdnĂˇ vydĂˇnĂ­</strong>
            <span>KliknÄ›te na â€žObnovit seznamâ€ś pro staĹľenĂ­ vydĂˇnĂ­ z GitHubu.</span>
          </div>
        ) : (
          <div className="item-list">
            {releases.map((rel) => {
              const isDownloading =
                downloadProgress !== null &&
                downloadProgress.tagName === rel.tagName &&
                downloadProgress.phase !== 'done';
              const isInstalledActive =
                rel.installedVersionId !== null &&
                config.activeSource === `version:${rel.installedVersionId}`;
              const notesOpen = openNotesTag === rel.tagName;
              const notesPreview = parsedNotes[rel.tagName] ?? null;

              return (
                <div
                  key={rel.tagName}
                  className="list-row"
                  style={{ flexDirection: 'column', alignItems: 'stretch' }}
                >
                  <div className="list-row-split">
                    <div className="list-row-main">
                      <div className="list-row-title">
                        <span>{rel.name}</span>
                        <span className="badge badge-sea">{rel.tagName}</span>
                        {rel.prerelease && <span className="badge badge-warn">Pre-release</span>}
                        {rel.installedVersionId && (
                          <span className="badge badge-success">NainstalovĂˇno</span>
                        )}
                      </div>
                      <div className="list-row-sub">
                        <span>{rel.statusNote}</span>
                        {rel.publishedAt && (
                          <span>VydĂˇno: {rel.publishedAt.slice(0, 10)}</span>
                        )}
                        {rel.zipAsset && (
                          <span>Velikost: {formatBytes(rel.zipAsset.sizeBytes)}</span>
                        )}
                      </div>
                    </div>
                    <div className="list-row-actions">
                      {rel.body.trim().length > 0 && (
                        <button
                          type="button"
                          className={`btn ${notesOpen ? 'btn-sea' : ''}`}
                          onClick={() => void toggleNotes(rel)}
                        >
                          {notesOpen ? 'SkrĂ˝t poznĂˇmky' : 'PoznĂˇmky'}
                        </button>
                      )}
                      {rel.installedVersionId && (
                        <button
                          type="button"
                          className={`btn ${isInstalledActive ? '' : 'btn-sea'}`}
                          disabled={isInstalledActive}
                          onClick={() => onActivateVersion(rel.installedVersionId!)}
                        >
                          {isInstalledActive ? 'AktivnĂ­' : 'PouĹľĂ­t'}
                        </button>
                      )}
                      {(config.developerMode ?? false) && (
                        <button
                          type="button"
                          className="btn"
                          onClick={() => onOpenReleaseUrl(rel.htmlUrl)}
                        >
                          OtevĹ™Ă­t na GitHubu
                        </button>
                      )}
                      {rel.zipAsset ? (
                        <button
                          type="button"
                          className="btn btn-sea"
                          disabled={Boolean(downloadProgress && downloadProgress.phase !== 'done')}
                          onClick={() => onDownloadRelease(rel)}
                        >
                          {isDownloading
                            ? downloadProgress.percent !== null
                              ? `${downloadProgress.percent} %`
                              : 'Stahujiâ€¦'
                            : 'StĂˇhnout'}
                        </button>
                      ) : !rel.installedVersionId && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          disabled={buildRunning}
                          title="SestavĂ­ se automaticky z tagu"
                          onClick={() => onBuildTag(rel)}
                        >
                          Nainstalovat
                        </button>
                      )}
                    </div>
                  </div>

                  {notesOpen && (
                    <div
                      style={{
                        marginTop: '10px',
                        paddingTop: '10px',
                        borderTop: '1px solid var(--border-glass)',
                      }}
                    >
                      <ChangelogPanel
                        changelog={null}
                        releaseNotes={notesPreview}
                        compact={false}
                        onOpenReleaseUrl={onOpenReleaseUrl}
                      />
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </section>
    </>
  );
}

```

### T:\Tideland-Launcher\src\utils\benchmarkCompare.test.mjs
```
import assert from 'node:assert/strict';
import test from 'node:test';
import { compareBenchmarks, parseBenchmarkMetrics } from './benchmarkCompare.ts';

test('parses varied JSON benchmark shapes and compares FPS vs ms directions', () => {
  const a = parseBenchmarkMetrics({
    fpsAvg: 100,
    fps1Low: 60,
    p95: 12.0,
    resolution: '1920x1080',
    preset: 'high',
    seed: 731942,
  });
  const b = parseBenchmarkMetrics({
    avgFps: 120,
    onePercentLow: 75,
    p95Ms: 9.0,
    viewport: '1920x1080',
    quality: 'high',
    seed: 731942,
  });

  const { metrics, warnings } = compareBenchmarks(a, b);
  assert.equal(warnings.length, 0);

  const avgFps = metrics.find((m) => m.key === 'avgFps');
  assert.equal(avgFps?.absDiff, 20);
  assert.equal(avgFps?.pctDiff, 20);
  assert.equal(avgFps?.improved, true);

  const p95 = metrics.find((m) => m.key === 'p95Ms');
  assert.equal(p95?.absDiff, -3);
  assert.equal(p95?.pctDiff, -25);
  assert.equal(p95?.improved, true);
});

test('parses nested summary/gpu objects and handles null values', () => {
  const nested = parseBenchmarkMetrics({
    summary: { avgFps: 90 },
    gpu: { gpuMs: 7.5 },
  });
  assert.equal(nested.avgFps, 90);
  assert.equal(nested.gpuMs, 7.5);
  assert.equal(nested.onePercentLow, null);
});

```

### T:\Tideland-Launcher\src\utils\benchmarkCompare.ts
```
export interface ParsedBenchmark {
  avgFps: number | null;
  onePercentLow: number | null;
  p95Ms: number | null;
  p99Ms: number | null;
  avgFrameMs: number | null;
  gpuMs: number | null;
  cpuMs: number | null;
  preset: string | null;
  version: string | null;
  seed: string | null;
  viewport: string | null;
}

export interface BenchmarkMetricDiff {
  key: keyof Pick<
    ParsedBenchmark,
    'avgFps' | 'onePercentLow' | 'p95Ms' | 'p99Ms' | 'avgFrameMs' | 'gpuMs' | 'cpuMs'
  >;
  label: string;
  unit: 'FPS' | 'ms';
  direction: 'higher-better' | 'lower-better';
  a: number | null;
  b: number | null;
  absDiff: number | null;
  pctDiff: number | null;
  improved: boolean | null;
}

function pickNumber(obj: Record<string, unknown>, keys: string[]): number | null {
  for (const k of keys) {
    const val = obj[k];
    if (typeof val === 'number' && Number.isFinite(val)) return val;
  }
  return null;
}

function pickString(obj: Record<string, unknown>, keys: string[]): string | null {
  for (const k of keys) {
    const val = obj[k];
    if (typeof val === 'string' && val.trim().length > 0) return val.trim();
    if (typeof val === 'number' && Number.isFinite(val)) return String(val);
  }
  return null;
}

export function parseBenchmarkMetrics(raw: unknown): ParsedBenchmark {
  const root =
    raw && typeof raw === 'object' && !Array.isArray(raw)
      ? (raw as Record<string, unknown>)
      : {};
  const sub = (k: string): Record<string, unknown> => {
    const v = root[k];
    return v && typeof v === 'object' && !Array.isArray(v)
      ? (v as Record<string, unknown>)
      : {};
  };
  const obj: Record<string, unknown> = {
    ...sub('summary'),
    ...sub('metrics'),
    ...sub('frameTime'),
    ...sub('gpu'),
    ...sub('cpu'),
    ...root,
  };

  return {
    avgFps: pickNumber(obj, ['avgFps', 'fpsAvg', 'fps']),
    onePercentLow: pickNumber(obj, ['onePercentLow', 'low1', 'fps1Low']),
    p95Ms: pickNumber(obj, ['p95Ms', 'p95']),
    p99Ms: pickNumber(obj, ['p99Ms', 'p99']),
    avgFrameMs: pickNumber(obj, ['avgFrameMs', 'frameMs']),
    gpuMs: pickNumber(obj, ['gpuMs', 'gpuP95Ms']),
    cpuMs: pickNumber(obj, ['cpuMs', 'cpuP95Ms']),
    preset: pickString(obj, ['preset', 'quality']),
    version: pickString(obj, ['version']),
    seed: pickString(obj, ['seed']),
    viewport: pickString(obj, ['viewport', 'resolution']),
  };
}

const METRIC_SPECS: Array<{
  key: BenchmarkMetricDiff['key'];
  label: string;
  unit: 'FPS' | 'ms';
  direction: 'higher-better' | 'lower-better';
}> = [
  { key: 'avgFps', label: 'PrĹŻmÄ›rnĂ© FPS', unit: 'FPS', direction: 'higher-better' },
  { key: 'onePercentLow', label: '1% Low FPS', unit: 'FPS', direction: 'higher-better' },
  { key: 'p95Ms', label: 'P95 ÄŤas snĂ­mku', unit: 'ms', direction: 'lower-better' },
  { key: 'p99Ms', label: 'P99 ÄŤas snĂ­mku', unit: 'ms', direction: 'lower-better' },
  { key: 'avgFrameMs', label: 'PrĹŻmÄ›r snĂ­mku', unit: 'ms', direction: 'lower-better' },
  { key: 'gpuMs', label: 'GPU ÄŤas', unit: 'ms', direction: 'lower-better' },
  { key: 'cpuMs', label: 'CPU ÄŤas', unit: 'ms', direction: 'lower-better' },
];

export function compareBenchmarks(
  a: ParsedBenchmark,
  b: ParsedBenchmark
): { metrics: BenchmarkMetricDiff[]; warnings: string[] } {
  const metrics: BenchmarkMetricDiff[] = METRIC_SPECS.map((spec) => {
    const va = a[spec.key];
    const vb = b[spec.key];
    if (va === null || vb === null) {
      return {
        ...spec,
        a: va,
        b: vb,
        absDiff: null,
        pctDiff: null,
        improved: null,
      };
    }
    const absDiff = vb - va;
    const pctDiff = va !== 0 ? ((vb - va) / Math.abs(va)) * 100 : null;
    const improved =
      Math.abs(absDiff) < 1e-6
        ? null
        : spec.direction === 'higher-better'
          ? absDiff > 0
          : absDiff < 0;

    return {
      ...spec,
      a: va,
      b: vb,
      absDiff,
      pctDiff,
      improved,
    };
  });

  const warnings: string[] = [];
  if (a.viewport && b.viewport && a.viewport !== b.viewport) {
    warnings.push(`RozdĂ­lnĂ© rozliĹˇenĂ­: ${a.viewport} vs ${b.viewport}`);
  }
  if (a.preset && b.preset && a.preset !== b.preset) {
    warnings.push(`RozdĂ­lnĂ˝ preset: ${a.preset} vs ${b.preset}`);
  }
  if (a.seed && b.seed && a.seed !== b.seed) {
    warnings.push(`RozdĂ­lnĂ˝ seed: ${a.seed} vs ${b.seed}`);
  }

  return { metrics, warnings };
}

```

### T:\Tideland-Launcher\src\utils\launcherUpdateCache.test.mjs
```
import test from 'node:test';
import assert from 'node:assert/strict';
import { isNewerLauncherVersion, readCachedLauncherUpdate, shouldCheckLauncherUpdate } from './launcherUpdateCache.ts';

test('launcher release check is due on first run and after twelve hours', () => {
  const now = 1_800_000_000_000;
  assert.equal(shouldCheckLauncherUpdate(null, now), true);
  assert.equal(shouldCheckLauncherUpdate(String(now - 12 * 60 * 60 * 1000), now), true);
  assert.equal(shouldCheckLauncherUpdate(String(now - 60_000), now), false);
});

test('launcher release check retries invalid or future timestamps', () => {
  assert.equal(shouldCheckLauncherUpdate('bad', 1_800_000_000_000), true);
  assert.equal(shouldCheckLauncherUpdate('1900000000000', 1_800_000_000_000), true);
});

test('cached launcher notice survives restart and only accepts the official installer path', () => {
  const update = {
    latestTag: 'v0.7.0',
    htmlUrl: 'https://github.com/rsvora-bit/Tideland-Launcher/releases/tag/v0.7.0',
    updateAvailable: true,
    releaseNotes: 'Notes',
    installerUrl: 'https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.7.0/Tideland-Launcher.exe',
  };
  assert.deepEqual(readCachedLauncherUpdate(JSON.stringify(update)), update);
  assert.equal(readCachedLauncherUpdate(JSON.stringify({ ...update, installerUrl: 'https://evil.example/x.exe' })), null);
  assert.equal(readCachedLauncherUpdate('{'), null);
});

test('stored launcher notice disappears once that version is installed', () => {
  assert.equal(isNewerLauncherVersion('v0.7.0', '0.6.0'), true);
  assert.equal(isNewerLauncherVersion('v0.10.0', '0.9.1'), true);
  assert.equal(isNewerLauncherVersion('v0.7.0', '0.7.0'), false);
  assert.equal(isNewerLauncherVersion('v0.7', '0.7.1'), false);
  assert.equal(isNewerLauncherVersion('v0.7.0', undefined), false);
});

```

### T:\Tideland-Launcher\src\utils\launcherUpdateCache.ts
```
import type { LauncherUpdateInfo } from '../types';

export const LAST_LAUNCHER_CHECK_KEY = 'tideland-launcher:last-launcher-release-check';
export const CACHED_LAUNCHER_UPDATE_KEY = 'tideland-launcher:cached-launcher-update';
export const LAUNCHER_CHECK_INTERVAL_MS = 12 * 60 * 60 * 1000;

export function shouldCheckLauncherUpdate(lastCheckedAt: string | null, now = Date.now()): boolean {
  if (!lastCheckedAt) return true;
  const timestamp = Number(lastCheckedAt);
  if (!Number.isFinite(timestamp) || timestamp <= 0 || timestamp > now + LAUNCHER_CHECK_INTERVAL_MS) return true;
  return now - timestamp >= LAUNCHER_CHECK_INTERVAL_MS;
}

export function readCachedLauncherUpdate(raw: string | null): LauncherUpdateInfo | null {
  if (!raw) return null;
  try {
    const value = JSON.parse(raw) as Partial<LauncherUpdateInfo>;
    if (
      typeof value.latestTag !== 'string' ||
      typeof value.htmlUrl !== 'string' ||
      value.updateAvailable !== true ||
      typeof value.releaseNotes !== 'string' ||
      typeof value.installerUrl !== 'string'
    ) return null;
    const installer = new URL(value.installerUrl);
    if (
      installer.protocol !== 'https:' ||
      installer.hostname !== 'github.com' ||
      !installer.pathname.startsWith('/rsvora-bit/Tideland-Launcher/releases/download/')
    ) return null;
    return value as LauncherUpdateInfo;
  } catch {
    return null;
  }
}

/** A stored notice is stale once that version, or a newer one, is installed. */
export function isNewerLauncherVersion(tag: string, installed: string | null | undefined): boolean {
  if (!installed) return false;
  const parts = (value: string) =>
    (value.trim().replace(/^v/i, '').split('-')[0] ?? '').split('.').map((part) => Number(part) || 0);
  const next = parts(tag);
  const current = parts(installed);
  for (let i = 0; i < 3; i += 1) {
    const diff = (next[i] ?? 0) - (current[i] ?? 0);
    if (diff !== 0) return diff > 0;
  }
  return false;
}

```

### T:\Tideland-Launcher\src\utils\platform.ts
```
import type { BrowserChoice, BrowserDetection } from '../types';

export const isMac = (browsers: BrowserDetection | undefined): boolean =>
  browsers?.platform === 'macos';

export function browserChoices(browsers: BrowserDetection): Array<[BrowserChoice, string]> {
  const mac: Array<[BrowserChoice, string]> = isMac(browsers)
    ? [
        ['brave', 'Brave'],
        ['arc', 'Arc'],
        ['safari', 'Safari'],
      ]
    : [];
  return [['auto', 'Auto'], ['chrome', 'Chrome'], ['edge', 'Edge'], ...mac, ['custom', 'VlastnĂ­']];
}

/** StejnĂ© poĹ™adĂ­ jako volba Auto v browser.rs. */
export function detectedBrowserName(browsers: BrowserDetection): string | null {
  if (browsers.chromePath) return 'Google Chrome';
  if (browsers.edgePath) return 'Microsoft Edge';
  if (browsers.bravePath) return 'Brave';
  if (browsers.arcPath) return 'Arc';
  if (browsers.safariPath) return 'Safari';
  return isMac(browsers) ? 'VĂ˝chozĂ­ prohlĂ­ĹľeÄŤ' : null;
}

/** Arc a Safari neumĂ­ reĹľim --app ani oddÄ›lenĂ˝ profil. */
export function opensPlainWindow(choice: BrowserChoice, browsers: BrowserDetection): boolean {
  if (choice === 'arc' || choice === 'safari') return true;
  return (
    choice === 'auto' &&
    isMac(browsers) &&
    !browsers.chromePath &&
    !browsers.edgePath &&
    !browsers.bravePath
  );
}

```

### T:\Tideland-Launcher\src-tauri\src\backups.rs
```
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se serializovat ĹˇtĂ­tky zĂˇloh.", err))?;
    let tmp_path = backups_root.join(format!(".labels.{}.tmp", std::process::id()));
    fs::write(&tmp_path, json.as_bytes())
        .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat ĹˇtĂ­tky zĂˇloh.", err))?;
    fs::rename(&tmp_path, backups_root.join(".labels.json")).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        AppError::io("NepodaĹ™ilo se uloĹľit ĹˇtĂ­tky zĂˇloh.", err)
    })?;
    Ok(())
}

pub fn list_backups(backups_root: &Path) -> Result<Vec<SaveBackupEntry>, AppError> {
    if !backups_root.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(backups_root)
        .map_err(|err| AppError::io("NepodaĹ™ilo se naÄŤĂ­st sloĹľku zĂˇloh savĹŻ.", err))?;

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
            "VybranĂ˝ soubor zĂˇlohy neexistuje.",
            source_path.display().to_string(),
        ));
    }

    let meta = fs::metadata(source_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se ovÄ›Ĺ™it velikost souboru zĂˇlohy.", err))?;
    if meta.len() == 0 {
        return Err(AppError::invalid_input(
            "VybranĂ˝ .json soubor je prĂˇzdnĂ˝.",
            source_path.display().to_string(),
        ));
    }
    if meta.len() > MAX_SAVE_JSON_BYTES {
        return Err(AppError::invalid_input(
            "Soubor zĂˇlohy je pĹ™Ă­liĹˇ velkĂ˝ (limit je 20 MB).",
            format!("size={} bytes", meta.len()),
        ));
    }

    let raw = fs::read_to_string(source_path).map_err(|err| {
        AppError::io("Soubor zĂˇlohy nenĂ­ ÄŤitelnĂ˝ jako text UTF-8.", err)
    })?;
    let clean_raw = raw.trim_start_matches('\u{FEFF}');
    let parsed: Value = serde_json::from_str(clean_raw).map_err(|err| {
        AppError::invalid_input(
            "VybranĂ˝ soubor nenĂ­ platnĂ˝ JSON.",
            err.to_string(),
        )
    })?;

    if !parsed.is_object() && !parsed.is_array() {
        return Err(AppError::invalid_input(
            "Soubor zĂˇlohy musĂ­ obsahovat JSON objekt nebo pole.",
            "Root JSON value is primitive",
        ));
    }

    fs::create_dir_all(backups_root)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it sloĹľku zĂˇloh savĹŻ.", err))?;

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
            "PoĹľadovanĂˇ zĂˇloha uĹľ neexistuje.",
            source.display().to_string(),
        ));
    }

    let bytes = fs::read(&source)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st uloĹľenou zĂˇlohu.", err))?;
    write_file_atomically(dest_path, &bytes)
}

pub fn delete_backup(backups_root: &Path, id: &str) -> Result<(), AppError> {
    let target = resolve_backup_path(backups_root, id)?;
    if !target.is_file() {
        return Err(AppError::not_found(
            "ZĂˇloha ke smazĂˇnĂ­ nebyla nalezena.",
            target.display().to_string(),
        ));
    }
    fs::remove_file(&target)
        .map_err(|err| AppError::io("NepodaĹ™ilo se smazat vybranou zĂˇlohu.", err))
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
            "NeplatnĂ˝ identifikĂˇtor souboru zĂˇlohy.",
            id.to_string(),
        ));
    }

    if !backups_root.is_dir() {
        return Err(AppError::not_found(
            "SloĹľka zĂˇloh savĹŻ neexistuje.",
            backups_root.display().to_string(),
        ));
    }

    let canon_root = fs::canonicalize(backups_root)
        .map_err(|err| AppError::io("NepodaĹ™ilo se ovÄ›Ĺ™it sloĹľku zĂˇloh.", err))?;
    let candidate = canon_root.join(id);
    if !candidate.exists() {
        return Err(AppError::not_found(
            "PoĹľadovanĂˇ zĂˇloha uĹľ neexistuje.",
            candidate.display().to_string(),
        ));
    }

    let canon_target = fs::canonicalize(&candidate)
        .map_err(|err| AppError::io("NepodaĹ™ilo se ovÄ›Ĺ™it cestu zĂˇlohy.", err))?;
    if !canon_target.starts_with(&canon_root) {
        return Err(AppError::invalid_input(
            "Cesta zĂˇlohy mĂ­Ĺ™Ă­ mimo povolenou sloĹľku.",
            canon_target.display().to_string(),
        ));
    }

    Ok(canon_target)
}

fn inspect_backup_file_cached(path: &Path) -> Result<SaveBackupEntry, AppError> {
    let meta = fs::metadata(path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st metadata souboru zĂˇlohy.", err))?;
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st metadata souboru zĂˇlohy.", err))?;
    inspect_backup_file_with_meta(path, &meta)
}

fn inspect_backup_file_with_meta(
    path: &Path,
    meta: &fs::Metadata,
) -> Result<SaveBackupEntry, AppError> {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| AppError::invalid_input("NeplatnĂ˝ nĂˇzev souboru.", path.display().to_string()))?
        .to_string();
    let modified_at = meta
        .modified()
        .ok()
        .map(|st| {
            let dt: DateTime<Local> = DateTime::from(st);
            dt.format("%Y-%m-%d %H:%M:%S").to_string()
        })
        .unwrap_or_else(|| "NeznĂˇmĂ© datum".to_string());

    let raw = fs::read_to_string(path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st obsah zĂˇlohy.", err))?;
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
            .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it cĂ­lovou sloĹľku.", err))?;
    }
    let seq = BACKUP_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = match dest_path.file_name().and_then(|n| n.to_str()) {
        Some(name) => format!("{name}.tmp.{}.{seq}", std::process::id()),
        None => format!("backup.json.tmp.{}.{seq}", std::process::id()),
    };
    let tmp_path = dest_path.with_file_name(tmp_name);
    {
        let mut f = fs::File::create(&tmp_path)
            .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it doÄŤasnĂ˝ soubor zĂˇlohy.", err))?;
        f.write_all(bytes)
            .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat zĂˇlohu na disk.", err))?;
        f.sync_all()
            .map_err(|err| AppError::io("NepodaĹ™ilo se synchronizovat zĂˇpis zĂˇlohy.", err))?;
    }
    fs::rename(&tmp_path, dest_path).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        AppError::io("NepodaĹ™ilo se uloĹľit soubor zĂˇlohy.", err)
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

```

### T:\Tideland-Launcher\src-tauri\src\benchmarks.rs
```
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
            "VybranĂ˝ soubor benchmarku neexistuje.",
            path.display().to_string(),
        ));
    }
    let meta = fs::metadata(path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se zjistit velikost souboru benchmarku.", err))?;
    if meta.len() == 0 {
        return Err(AppError::invalid_input(
            "Soubor benchmarku je prĂˇzdnĂ˝.",
            path.display().to_string(),
        ));
    }
    if meta.len() > MAX_BENCHMARK_JSON_BYTES {
        return Err(AppError::invalid_input(
            "Soubor benchmarku pĹ™ekraÄŤuje limit 10 MB.",
            format!("size={}", meta.len()),
        ));
    }

    let raw = fs::read_to_string(path)
        .map_err(|err| AppError::io("Soubor benchmarku nenĂ­ ÄŤitelnĂ˝ jako UTF-8.", err))?;
    let val: Value = serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
        AppError::invalid_input("Soubor benchmarku nenĂ­ platnĂ˝ JSON.", err.to_string())
    })?;
    if !val.is_object() {
        return Err(AppError::invalid_input(
            "KoĹ™enovĂ˝ prvek benchmarku musĂ­ bĂ˝t JSON objekt.",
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se naÄŤĂ­st sloĹľku benchmarkĹŻ.", err))?;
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
            "Data benchmarku musĂ­ bĂ˝t JSON objekt.",
            "Benchmark data is not object",
        ));
    }
    fs::create_dir_all(dir)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it sloĹľku benchmarkĹŻ.", err))?;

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
        .map_err(|err| AppError::io("NepodaĹ™ilo se serializovat benchmark.", err))?;
    if json.len() as u64 > MAX_BENCHMARK_JSON_BYTES {
        return Err(AppError::invalid_input(
            "UklĂˇdanĂ˝ benchmark pĹ™ekraÄŤuje limit 10 MB.",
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
        AppError::io("NepodaĹ™ilo se uloĹľit benchmark.", err)
    })?;

    Ok(run)
}

pub fn delete_saved_benchmark(dir: &Path, id: &str) -> Result<(), AppError> {
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "NeplatnĂ˝ identifikĂˇtor benchmarku.",
            id.to_string(),
        ));
    }
    let target = dir.join(format!("{id}.json"));
    if !target.is_file() {
        return Err(AppError::not_found(
            "ZĂˇznam benchmarku nebyl nalezen.",
            target.display().to_string(),
        ));
    }
    fs::remove_file(&target)
        .map_err(|err| AppError::io("NepodaĹ™ilo se smazat zĂˇznam benchmarku.", err))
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

```

### T:\Tideland-Launcher\src-tauri\src\branches.rs
```
use crate::config::{is_safe_branch_name, LauncherConfig};
use crate::dev_mode::{stream_pipe_lossy, ActiveBuildHandle, BuildStatusEvent};
use crate::error::AppError;
use crate::platform;
use crate::versions::{
    fetch_github_releases, install_dist_dir_as_version, GithubReleaseInfo, InstalledVersion,
    VersionInstallOptions, VersionSource, LAUNCHER_USER_AGENT,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::process::Command as TokioCommand;
use tokio::sync::Mutex;

const TIDELAND_REMOTE_URL: &str = "https://github.com/rsvora-bit/Tideland.git";
const LAUNCHER_RELEASES_URL: &str =
    "https://api.github.com/repos/rsvora-bit/Tideland-Launcher/releases?per_page=30";
/// Editions share one release list, so an update must contain an installer for this system.
const LAUNCHER_INSTALLER_SUFFIXES: &[&str] = if cfg!(target_os = "macos") {
    &[".dmg"]
} else {
    &[".exe", ".msi"]
};
const RELEASES_CACHE_TTL: Duration = Duration::from_secs(180);
const CI_CACHE_TTL: Duration = Duration::from_secs(300);
const LAUNCHER_UPDATE_TTL: Duration = Duration::from_secs(600);
const MAX_CHANGELOG_SNAPSHOT_BYTES: usize = 256 * 1024;
const GIT_LS_REMOTE_TIMEOUT: Duration = Duration::from_secs(15);
const GIT_FETCH_TIMEOUT: Duration = Duration::from_secs(60);
const GIT_CLONE_TIMEOUT: Duration = Duration::from_secs(120);
const GIT_LOCAL_TIMEOUT: Duration = Duration::from_secs(30);

static SHARED_HTTP_CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();

pub(crate) fn shared_http_client() -> Result<&'static reqwest::Client, AppError> {
    let entry = SHARED_HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(10))
            .user_agent(LAUNCHER_USER_AGENT)
            .build()
            .map_err(|err| err.to_string())
    });
    entry.as_ref().map_err(|msg| {
        AppError::network(
            "NepodaĹ™ilo se inicializovat sdĂ­lenĂ©ho HTTP klienta.",
            msg.clone(),
        )
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteBranchInfo {
    pub name: String,
    pub commit_sha: String,
    pub short_sha: String,
    pub is_main: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BranchCommitSummary {
    pub short_sha: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CiCheckStatus {
    pub state: String, // "success" | "failure" | "pending" | "neutral"
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchUpdateInfo {
    pub branch: String,
    pub remote_sha: String,
    pub remote_short_sha: String,
    pub installed_version_id: Option<String>,
    pub installed_sha: Option<String>,
    pub installed_short_sha: Option<String>,
    pub update_available: bool,
    pub not_installed_yet: bool,
    pub commits_ahead: Option<usize>,
    pub new_commits: Vec<BranchCommitSummary>,
    pub ci_status: Option<CiCheckStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherUpdateInfo {
    pub latest_tag: String,
    pub html_url: String,
    pub update_available: bool,
    pub release_notes: String,
    pub installer_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub checked_at: String,
    pub git_available: bool,
    pub git_error: Option<String>,
    pub remote_branches: Vec<RemoteBranchInfo>,
    pub branch_updates: Vec<BranchUpdateInfo>,
    pub releases: Vec<GithubReleaseInfo>,
    pub releases_error: Option<String>,
    pub launcher_update: Option<LauncherUpdateInfo>,
    pub launcher_update_checked: bool,
}

#[derive(Default)]
pub struct UpdateCaches {
    pub releases: Mutex<Option<(Instant, Vec<GithubReleaseInfo>)>>,
    pub ci: Mutex<HashMap<String, (Instant, Option<CiCheckStatus>)>>,
    pub launcher_release: Mutex<Option<(Instant, Option<LauncherUpdateInfo>)>>,
}

#[derive(Debug, Deserialize)]
struct ApiCheckRunsResponse {
    #[serde(default)]
    check_runs: Vec<ApiCheckRun>,
}

#[derive(Debug, Deserialize)]
struct ApiCheckRun {
    status: String,
    conclusion: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ApiLauncherRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiLauncherAsset>,
}

#[derive(Debug, Deserialize)]
struct ApiLauncherAsset {
    name: String,
    #[serde(default)]
    browser_download_url: String,
}

fn newest_installable_release(
    releases: Vec<ApiLauncherRelease>,
    suffixes: &[&str],
) -> Option<ApiLauncherRelease> {
    releases
        .into_iter()
        .filter(|rel| !rel.draft && !rel.prerelease)
        .filter(|rel| {
            rel.assets.iter().any(|asset| {
                let name = asset.name.to_ascii_lowercase();
                suffixes.iter().any(|suffix| name.ends_with(suffix))
            })
        })
        .reduce(|best, rel| {
            if is_newer_semver(&rel.tag_name, &best.tag_name) {
                rel
            } else {
                best
            }
        })
}

fn is_launcher_asset_eligible(name: &str, suffixes: &[&str], require_x64: bool) -> bool {
    let normalized = name.to_ascii_lowercase();
    suffixes.iter().any(|suffix| normalized.ends_with(suffix))
        && (!require_x64 || normalized.contains("x64") || normalized.contains("x86_64"))
}

pub fn is_safe_tag_name(tag: &str) -> bool {
    let t = tag.trim();
    !t.is_empty()
        && t.len() <= 128
        && !t.starts_with('-')
        && !t.starts_with('.')
        && !t.ends_with('.')
        && !t.contains("..")
        && !t.contains('\\')
        && !t.contains(':')
        && !t.contains('\0')
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

pub fn validate_branch_name(branch: &str) -> Result<&str, AppError> {
    let trimmed = branch.trim();
    if !is_safe_branch_name(trimmed) {
        return Err(AppError::invalid_input(
            format!("NeplatnĂ˝ nĂˇzev vÄ›tve '{trimmed}'."),
            format!("Rejected branch name: {trimmed}"),
        ));
    }
    Ok(trimmed)
}

pub fn check_git_available() -> Result<(), AppError> {
    if !platform::git_ready() {
        return Err(AppError::not_found(
            platform::GIT_MISSING_MESSAGE,
            "git or the Xcode Command Line Tools are not installed",
        ));
    }
    let mut cmd = Command::new("git");
    cmd.arg("--version").stdin(Stdio::null());
    platform::configure_git_std_command(&mut cmd);
    let output = platform::output_guarded(&mut cmd).map_err(|err| {
        AppError::not_found(
            platform::GIT_MISSING_MESSAGE,
            err.to_string(),
        )
    })?;
    if !output.status.success() {
        return Err(AppError::not_found(
            "Git nenĂ­ sprĂˇvnÄ› dostupnĂ˝. Pro build vÄ›tvĂ­ zkontrolujte instalaci Gitu.",
            format!("git --version exited with {}", output.status),
        ));
    }
    Ok(())
}

pub fn parse_ls_remote_heads(stdout: &str) -> Vec<RemoteBranchInfo> {
    let mut branches = Vec::new();
    for line in stdout.lines() {
        let mut parts = line.split_whitespace();
        let Some(sha) = parts.next() else { continue };
        let Some(ref_name) = parts.next() else { continue };
        if !is_safe_commit_sha(sha) {
            continue;
        }
        let Some(branch_name) = ref_name.strip_prefix("refs/heads/") else {
            continue;
        };
        if !is_safe_branch_name(branch_name) {
            continue;
        }
        if branch_name != "main" && !branch_name.starts_with("dev/") {
            continue;
        }
        let short_sha: String = sha.chars().take(7).collect();
        branches.push(RemoteBranchInfo {
            name: branch_name.to_string(),
            commit_sha: sha.to_string(),
            short_sha,
            is_main: branch_name == "main",
        });
    }

    branches.sort_by(|a, b| match (a.is_main, b.is_main) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => b.name.cmp(&a.name),
    });

    branches
}

pub fn parse_git_log_oneline(stdout: &str, max_items: usize) -> Vec<BranchCommitSummary> {
    stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(max_items)
        .filter_map(|line| {
            let trimmed = line.trim();
            let (sha, msg) = trimmed.split_once(' ')?;
            Some(BranchCommitSummary {
                short_sha: sha.chars().take(7).collect(),
                message: msg.trim().to_string(),
            })
        })
        .collect()
}

struct GitRawOutput {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn read_all_pipe(mut pipe: impl Read) -> Vec<u8> {
    let mut buf = Vec::new();
    let _ = pipe.read_to_end(&mut buf);
    buf
}

fn run_command_with_timeout(
    mut cmd: Command,
    timeout: Duration,
    error_code: &'static str,
    context_msg: &str,
) -> Result<GitRawOutput, AppError> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    platform::configure_git_std_command(&mut cmd);

    let mut child = platform::spawn_guarded(&mut cmd).map_err(|err| {
        if error_code == "NETWORK_ERROR" {
            AppError::network(context_msg, err.to_string())
        } else {
            AppError::io(context_msg, err)
        }
    })?;

    let pid = child.id();
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let stdout_handle = std::thread::spawn(move || stdout_pipe.map(read_all_pipe).unwrap_or_default());
    let stderr_handle = std::thread::spawn(move || stderr_pipe.map(read_all_pipe).unwrap_or_default());

    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = platform::kill_process_tree(pid);
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = stdout_handle.join();
                    let _ = stderr_handle.join();
                    return Err(AppError::new(
                        "TIMEOUT",
                        format!(
                            "{context_msg} Operace pĹ™ekroÄŤila ÄŤasovĂ˝ limit ({} s).",
                            timeout.as_secs()
                        ),
                        format!("git command timed out after {}s", timeout.as_secs()),
                    ));
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(err) => {
                let _ = platform::kill_process_tree(pid);
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_handle.join();
                let _ = stderr_handle.join();
                return Err(AppError::io(context_msg, err));
            }
        }
    };

    let stdout = stdout_handle.join().unwrap_or_default();
    let stderr = stderr_handle.join().unwrap_or_default();

    Ok(GitRawOutput {
        status,
        stdout,
        stderr,
    })
}

pub fn list_remote_branches() -> Result<Vec<RemoteBranchInfo>, AppError> {
    check_git_available()?;
    let mut cmd = Command::new("git");
    cmd.args(["ls-remote", "--heads", "--", TIDELAND_REMOTE_URL]);

    let output = run_command_with_timeout(
        cmd,
        GIT_LS_REMOTE_TIMEOUT,
        "NETWORK_ERROR",
        "NepodaĹ™ilo se naÄŤĂ­st seznam vÄ›tvĂ­ z GitHubu (rsvora-bit/Tideland).",
    )?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(AppError::network(
            "NepodaĹ™ilo se naÄŤĂ­st vÄ›tve z repozitĂˇĹ™e rsvora-bit/Tideland.",
            stderr,
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(parse_ls_remote_heads(&stdout))
}

fn git_cache_root(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("git-cache")
}

fn git_cache_repo_dir(app_data_dir: &Path) -> PathBuf {
    git_cache_root(app_data_dir).join("repo")
}

fn git_cache_worktree_dir(app_data_dir: &Path) -> PathBuf {
    git_cache_root(app_data_dir).join("build-worktree")
}

fn run_git_checked(
    repo_dir: Option<&Path>,
    args: &[&str],
    context_msg: &str,
) -> Result<String, AppError> {
    run_git_checked_with_timeout(repo_dir, args, context_msg, GIT_LOCAL_TIMEOUT)
}

fn run_git_checked_with_timeout(
    repo_dir: Option<&Path>,
    args: &[&str],
    context_msg: &str,
    timeout: Duration,
) -> Result<String, AppError> {
    let mut cmd = Command::new("git");
    if let Some(dir) = repo_dir {
        cmd.arg("-C").arg(dir);
    }
    cmd.args(args);

    let output = run_command_with_timeout(cmd, timeout, "GIT_ERROR", context_msg)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(AppError::new(
            "GIT_ERROR",
            context_msg,
            if stderr.is_empty() {
                format!("git exited with {}", output.status)
            } else {
                stderr
            },
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn ensure_internal_repo_fetched(app_data_dir: &Path) -> Result<PathBuf, AppError> {
    check_git_available()?;
    let cache_root = git_cache_root(app_data_dir);
    fs::create_dir_all(&cache_root)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it sloĹľku git-cache.", err))?;

    let repo_dir = git_cache_repo_dir(app_data_dir);
    if !repo_dir.join(".git").exists() {
        if repo_dir.exists() {
            let _ = fs::remove_dir_all(&repo_dir);
        }
        let repo_str = repo_dir.to_string_lossy().to_string();
        run_git_checked_with_timeout(
            None,
            &[
                "clone",
                "--filter=blob:none",
                "--no-checkout",
                "--",
                TIDELAND_REMOTE_URL,
                &repo_str,
            ],
            "NepodaĹ™ilo se vytvoĹ™it internĂ­ git cache pro Tideland.",
            GIT_CLONE_TIMEOUT,
        )?;
    }

    run_git_checked_with_timeout(
        Some(&repo_dir),
        &["fetch", "--prune", "origin"],
        "NepodaĹ™ilo se stĂˇhnout aktualizace vÄ›tvĂ­ z GitHubu.",
        GIT_FETCH_TIMEOUT,
    )?;

    Ok(repo_dir)
}

fn compute_sha256_file(path: &Path) -> Result<String, AppError> {
    let mut file = fs::File::open(path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se otevĹ™Ă­t package-lock.json.", err))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ package-lock.json.", err))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

fn read_package_version_clean(pkg_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(pkg_path).ok()?;
    let json = serde_json::from_str::<Value>(raw.trim_start_matches('\u{FEFF}')).ok()?;
    json.get("version")
        .and_then(Value::as_str)
        .map(ToString::to_string)
}

fn read_bounded_changelog_snapshot(worktree_dir: &Path) -> Option<String> {
    let path = worktree_dir.join("CHANGELOG.md");
    if !path.is_file() {
        return None;
    }
    let text = crate::changelog::read_bounded_utf8_safe(&path, MAX_CHANGELOG_SNAPSHOT_BYTES).ok()?;
    Some(text.trim_start_matches('\u{FEFF}').to_owned())
}

pub async fn check_updates(
    app_data_dir: &Path,
    config: &LauncherConfig,
    installed: &[InstalledVersion],
    caches: &UpdateCaches,
    force: bool,
    check_launcher_update: bool,
) -> UpdateCheckResult {
    let checked_at = chrono::Local::now().format("%H:%M:%S").to_string();

    let app_dir_owned = app_data_dir.to_path_buf();
    let tracked = config.tracked_branches.clone();
    let auto_dev = config.auto_track_latest_dev;
    let installed_owned = installed.to_vec();

    let git_future = tokio::task::spawn_blocking(
        move || -> Result<(Vec<RemoteBranchInfo>, Vec<BranchUpdateInfo>, Option<String>), AppError> {
            let remote_branches = list_remote_branches()?;
            let mut effective_branches: Vec<String> = tracked
                .into_iter()
                .filter(|b| is_safe_branch_name(b))
                .collect();

            if auto_dev && !effective_branches.iter().any(|b| b.starts_with("dev/")) {
                if let Some(first_dev) = remote_branches.iter().find(|b| b.name.starts_with("dev/"))
                {
                    effective_branches.push(first_dev.name.clone());
                }
            }
            if effective_branches.is_empty() {
                effective_branches.push("main".to_string());
            }

            let (repo_dir, fetch_error) = match ensure_internal_repo_fetched(&app_dir_owned) {
                Ok(dir) => (Some(dir), None),
                Err(err) => (
                    None,
                    Some(format!(
                        "{} ({})",
                        err.message,
                        err.detail
                    )),
                ),
            };
            let mut updates = Vec::new();

            for branch_name in effective_branches {
                let Some(remote) = remote_branches.iter().find(|r| r.name == branch_name) else {
                    continue;
                };

                let latest_installed = installed_owned
                    .iter()
                    .filter(|v| {
                        v.source == VersionSource::Branch
                            && v.branch.as_deref() == Some(branch_name.as_str())
                    })
                    .max_by(|a, b| a.installed_at.cmp(&b.installed_at));

                let installed_sha = latest_installed.and_then(|v| v.commit_sha.clone());
                let installed_short_sha = installed_sha
                    .as_deref()
                    .map(|s| s.chars().take(7).collect::<String>());
                let not_installed_yet = latest_installed.is_none();
                let update_available = match &installed_sha {
                    Some(sha) => !same_commit_sha(sha, &remote.commit_sha),
                    None => true,
                };

                let mut commits_ahead = None;
                let mut new_commits = Vec::new();

                if update_available {
                    if let Some(ref repo) = repo_dir {
                        let target_ref = format!("refs/remotes/origin/{}", remote.name);
                        if let Some(old_sha) = &installed_sha {
                            if is_safe_commit_sha(old_sha) {
                                let range = format!("{old_sha}..{target_ref}");
                                if let Ok(log_out) = run_git_checked(
                                    Some(repo),
                                    &["log", "--oneline", "-n", "15", &range, "--"],
                                    "ÄŚtenĂ­ novĂ˝ch commitĹŻ",
                                ) {
                                    new_commits = parse_git_log_oneline(&log_out, 15);
                                    if let Ok(count_out) = run_git_checked(
                                        Some(repo),
                                        &["rev-list", "--count", &range, "--"],
                                        "PoÄŤet novĂ˝ch commitĹŻ",
                                    ) {
                                        commits_ahead = count_out.trim().parse::<usize>().ok();
                                    } else if !new_commits.is_empty() {
                                        commits_ahead = Some(new_commits.len());
                                    }
                                }
                            }
                        } else if let Ok(log_out) = run_git_checked(
                            Some(repo),
                            &["log", "--oneline", "-n", "5", &target_ref, "--"],
                            "ÄŚtenĂ­ poslednĂ­ch commitĹŻ",
                        ) {
                            new_commits = parse_git_log_oneline(&log_out, 5);
                        }
                    }
                }

                updates.push(BranchUpdateInfo {
                    branch: remote.name.clone(),
                    remote_sha: remote.commit_sha.clone(),
                    remote_short_sha: remote.short_sha.clone(),
                    installed_version_id: latest_installed.map(|v| v.id.clone()),
                    installed_sha,
                    installed_short_sha,
                    update_available,
                    not_installed_yet,
                    commits_ahead,
                    new_commits,
                    ci_status: None,
                });
            }

            Ok((remote_branches, updates, fetch_error))
        },
    );

    let (git_available, git_error, remote_branches, mut branch_updates) = match git_future.await {
        Ok(Ok((branches, updates, fetch_error))) => (true, fetch_error, branches, updates),
        Ok(Err(err)) => {
            let is_missing_git = err.code == "NOT_FOUND";
            (!is_missing_git, Some(err.message), Vec::new(), Vec::new())
        }
        Err(err) => (
            false,
            Some(format!("Kontrola vÄ›tvĂ­ selhala: {err}")),
            Vec::new(),
            Vec::new(),
        ),
    };

    // Fetch optional CI status for each branch head gracefully (never fails the update check).
    for item in &mut branch_updates {
        item.ci_status = fetch_ci_check_status(&item.remote_sha, caches).await;
    }

    // Fetch GitHub Releases with short in-memory cache.
    let (releases, releases_error) = fetch_releases_cached(installed, caches, force).await;

    // Silent check for Tideland-Launcher's own releases.
    let (launcher_update, launcher_update_checked) = if check_launcher_update {
        fetch_launcher_update_cached(caches, force).await
    } else {
        (None, false)
    };

    UpdateCheckResult {
        checked_at,
        git_available,
        git_error,
        remote_branches,
        branch_updates,
        releases,
        releases_error,
        launcher_update,
        launcher_update_checked,
    }
}

async fn fetch_releases_cached(
    installed: &[InstalledVersion],
    caches: &UpdateCaches,
    force: bool,
) -> (Vec<GithubReleaseInfo>, Option<String>) {
    if !force {
        let guard = caches.releases.lock().await;
        if let Some((ts, cached)) = guard.as_ref() {
            if ts.elapsed() < RELEASES_CACHE_TTL {
                let updated = cached
                    .iter()
                    .cloned()
                    .map(|mut r| {
                        r.installed_version_id = installed
                            .iter()
                            .find(|v| v.release_tag.as_deref() == Some(r.tag_name.as_str()))
                            .map(|v| v.id.clone());
                        r
                    })
                    .collect();
                return (updated, None);
            }
        }
    }

    match fetch_github_releases(installed).await {
        Ok(list) => {
            let mut guard = caches.releases.lock().await;
            *guard = Some((Instant::now(), list.clone()));
            (list, None)
        }
        Err(err) => {
            let guard = caches.releases.lock().await;
            if let Some((_, cached)) = guard.as_ref() {
                (cached.clone(), Some(err.message))
            } else {
                (Vec::new(), Some(err.message))
            }
        }
    }
}

async fn fetch_ci_check_status(sha: &str, caches: &UpdateCaches) -> Option<CiCheckStatus> {
    if !is_safe_commit_sha(sha) {
        return None;
    }

    {
        let guard = caches.ci.lock().await;
        if let Some((ts, cached)) = guard.get(sha) {
            if ts.elapsed() < CI_CACHE_TTL {
                return cached.clone();
            }
        }
    }

    let url = format!("https://api.github.com/repos/rsvora-bit/Tideland/commits/{sha}/check-runs");
    let client = shared_http_client().ok()?;

    let status_val = match client
        .get(url)
        .timeout(Duration::from_secs(6))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            let parsed = resp.json::<ApiCheckRunsResponse>().await.ok();
            parsed.and_then(|data| summarize_check_runs(&data.check_runs))
        }
        _ => None,
    };

    let mut guard = caches.ci.lock().await;
    guard.insert(sha.to_string(), (Instant::now(), status_val.clone()));
    status_val
}

fn summarize_check_runs(runs: &[ApiCheckRun]) -> Option<CiCheckStatus> {
    if runs.is_empty() {
        return None;
    }

    let has_pending = runs.iter().any(|r| r.status != "completed");
    let has_failure = runs.iter().any(|r| {
        matches!(
            r.conclusion.as_deref(),
            Some(
                "failure"
                    | "timed_out"
                    | "action_required"
                    | "cancelled"
                    | "startup_failure"
                    | "stale"
            )
        )
    });

    let skipped_count = runs
        .iter()
        .filter(|r| r.conclusion.as_deref() == Some("skipped"))
        .count();
    let non_skipped_total = runs.len().saturating_sub(skipped_count);
    let passed_count = runs
        .iter()
        .filter(|r| r.status == "completed" && r.conclusion.as_deref() == Some("success"))
        .count();

    if has_failure {
        let suffix = if non_skipped_total > 0 {
            format!(" ({passed_count}/{non_skipped_total})")
        } else {
            String::new()
        };
        Some(CiCheckStatus {
            state: "failure".to_string(),
            summary: format!("CI hlĂˇsĂ­ selhĂˇnĂ­{suffix}"),
        })
    } else if has_pending {
        Some(CiCheckStatus {
            state: "pending".to_string(),
            summary: format!("CI prĂˇvÄ› bÄ›ĹľĂ­ ({passed_count}/{non_skipped_total})"),
        })
    } else if non_skipped_total == 0 {
        Some(CiCheckStatus {
            state: "neutral".to_string(),
            summary: format!("CI pĹ™eskoÄŤeno (0/{})", runs.len()),
        })
    } else if passed_count == non_skipped_total {
        Some(CiCheckStatus {
            state: "success".to_string(),
            summary: format!("CI proĹˇlo ({passed_count}/{non_skipped_total})"),
        })
    } else {
        Some(CiCheckStatus {
            state: "neutral".to_string(),
            summary: format!("CI dokonÄŤeno ({passed_count}/{non_skipped_total})"),
        })
    }
}

async fn fetch_launcher_update_cached(
    caches: &UpdateCaches,
    force: bool,
) -> (Option<LauncherUpdateInfo>, bool) {
    if !force {
        let guard = caches.launcher_release.lock().await;
        if let Some((ts, cached)) = guard.as_ref() {
            if ts.elapsed() < LAUNCHER_UPDATE_TTL {
                return (cached.clone(), true);
            }
        }
    }

    let Ok(client) = shared_http_client() else {
        return (None, false);
    };

    let (info, checked) = match client
        .get(LAUNCHER_RELEASES_URL)
        .timeout(Duration::from_secs(5))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            match resp.json::<Vec<ApiLauncherRelease>>().await {
                Ok(releases) => {
                    let info = newest_installable_release(releases, LAUNCHER_INSTALLER_SUFFIXES)
                        .and_then(|rel| {
                            let installer = rel.assets.iter().find(|asset| {
                                is_launcher_asset_eligible(
                                    &asset.name,
                                    LAUNCHER_INSTALLER_SUFFIXES,
                                    cfg!(target_os = "windows"),
                                )
                            })?;
                            if !installer.browser_download_url.starts_with(
                                "https://github.com/rsvora-bit/Tideland-Launcher/releases/download/",
                            ) {
                                return None;
                            }
                            let update_available =
                                is_newer_semver(&rel.tag_name, platform::LAUNCHER_VERSION);
                            Some(LauncherUpdateInfo {
                                latest_tag: rel.tag_name,
                                html_url: rel.html_url,
                                update_available,
                                release_notes: rel.body.unwrap_or_default(),
                                installer_url: installer.browser_download_url.clone(),
                            })
                        });
                    (info, true)
                }
                Err(_) => (None, false),
            }
        }
        _ => (None, false),
    };

    if checked {
        let mut guard = caches.launcher_release.lock().await;
        *guard = Some((Instant::now(), info.clone()));
    }
    (info, checked)
}

pub fn is_newer_semver(candidate_tag: &str, current: &str) -> bool {
    let parse = |s: &str| -> Option<(u64, u64, u64)> {
        let clean = s.trim().trim_start_matches(['v', 'V']);
        let core = clean.split('-').next()?;
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        Some((major, minor, patch))
    };
    match (parse(candidate_tag), parse(current)) {
        (Some(c), Some(cur)) => c > cur,
        _ => false,
    }
}

pub fn is_safe_commit_sha(sha: &str) -> bool {
    (7..=40).contains(&sha.len()) && sha.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn same_commit_sha(a: &str, b: &str) -> bool {
    if !is_safe_commit_sha(a) || !is_safe_commit_sha(b) {
        return false;
    }
    let al = a.to_ascii_lowercase();
    let bl = b.to_ascii_lowercase();
    al == bl || al.starts_with(&bl) || bl.starts_with(&al)
}

async fn run_cancellable_npm_step(
    repo_dir: &Path,
    npm_args: &[&str],
    active_build: &Arc<Mutex<Option<ActiveBuildHandle>>>,
    cancelled_flag: &Arc<AtomicBool>,
    log_sink: &Arc<dyn Fn(&str, &str) + Send + Sync>,
    step_label: &str,
) -> Result<(), AppError> {
    let npm_cmd = platform::npm_executable()?;

    let mut cmd = TokioCommand::new(npm_cmd);
    cmd.args(npm_args)
        .current_dir(repo_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    platform::configure_hidden_tokio_command(&mut cmd);

    let mut child = platform::spawn_tokio_guarded(&mut cmd).map_err(|err| {
        AppError::io(
            format!("NepodaĹ™ilo se spustit `{npm_cmd} {}`.", npm_args.join(" ")),
            err,
        )
    })?;

    let pid = child.id();
    {
        let mut guard = active_build.lock().await;
        if let Some(handle) = guard.as_mut() {
            handle.pid = pid;
        }
    }

    log_sink("info", step_label);

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let sink_out = log_sink.clone();
    let stdout_task = tokio::spawn(async move {
        if let Some(out) = stdout {
            stream_pipe_lossy(out, "build", sink_out).await;
        }
    });

    let sink_err = log_sink.clone();
    let stderr_task = tokio::spawn(async move {
        if let Some(err) = stderr {
            stream_pipe_lossy(err, "warn", sink_err).await;
        }
    });

    let status = child.wait().await.map_err(|err| {
        AppError::io("Chyba pĹ™i ÄŤekĂˇnĂ­ na dokonÄŤenĂ­ npm pĹ™Ă­kazu.", err)
    })?;
    let _ = stdout_task.await;
    let _ = stderr_task.await;

    if cancelled_flag.load(Ordering::SeqCst) {
        return Err(AppError::new(
            "BUILD_CANCELLED",
            "SestavenĂ­ vÄ›tve bylo zruĹˇeno uĹľivatelem.",
            "Cancelled by user",
        ));
    }

    if !status.success() {
        return Err(AppError::new(
            "BUILD_FAILED",
            format!(
                "PĹ™Ă­kaz `npm {}` selhal (kĂłd {}). Zkontrolujte panel logĹŻ.",
                npm_args.join(" "),
                status.code().unwrap_or(-1)
            ),
            format!("exit={status}"),
        ));
    }

    Ok(())
}

pub struct BranchBuildContext {
    pub app_data_dir: PathBuf,
    pub config_path: PathBuf,
    pub config_mutex: Arc<std::sync::Mutex<LauncherConfig>>,
    pub server_mutex: Arc<Mutex<Option<crate::server::ServerHandle>>>,
    pub versions_root: PathBuf,
    pub active_build: Arc<Mutex<Option<ActiveBuildHandle>>>,
    pub storage_cache: Arc<std::sync::Mutex<Option<crate::versions::DetailedStorageSizes>>>,
    pub force_npm_ci: bool,
    pub replace_slot_id: Option<String>,
}

fn emit_branch_step(
    app: &AppHandle,
    step: u8,
    phase: &str,
    started_at_ms: u64,
    estimated_total_sec: u32,
    message: String,
) {
    let _ = app.emit(
        "build-status",
        BuildStatusEvent {
            running: true,
            success: None,
            cancelled: false,
            exit_code: None,
            message,
            step: Some(step),
            total_steps: Some(4),
            phase: Some(phase.to_string()),
            started_at_ms: Some(started_at_ms),
            estimated_total_sec: Some(estimated_total_sec),
            installed_version_id: None,
            installed_version_name: None,
            percent: match step {
                1 => Some(15),
                2 => Some(45),
                3 => Some(75),
                4 => Some(95),
                _ => None,
            },
        },
    );
}

pub async fn start_branch_snapshot_build(
    app: AppHandle,
    ctx: BranchBuildContext,
    branch: String,
    log_sink: Arc<dyn Fn(&str, &str) + Send + Sync>,
) -> Result<(), AppError> {
    let valid_branch = validate_branch_name(&branch)?.to_string();
    platform::npm_executable()?;
    check_git_available()?;
    crate::versions::check_free_disk_space_for_build(&ctx.app_data_dir)?;

    let mut guard = ctx.active_build.lock().await;
    if guard.is_some() {
        return Err(AppError::conflict(
            "MomentĂˇlnÄ› jiĹľ probĂ­hĂˇ jinĂ˝ build.",
            "active_build is occupied",
        ));
    }

    let cancelled_flag = Arc::new(AtomicBool::new(false));
    *guard = Some(ActiveBuildHandle {
        pid: None,
        cancelled: cancelled_flag.clone(),
    });
    drop(guard);

    let started_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    let (est_ci, est_build, auto_activate, replace_same_commit, keep_only_latest) = ctx
        .config_mutex
        .lock()
        .map(|c| {
            (
                c.last_npm_ci_sec.unwrap_or(20),
                c.last_npm_build_sec.unwrap_or(12),
                c.auto_activate_updated_build,
                c.replace_same_commit_slot,
                c.may_remove_old_builds(),
            )
        })
        .unwrap_or((20, 12, true, true, false));
    let estimated_total_sec = 4 + est_ci.min(180) + est_build.min(180);

    emit_branch_step(
        &app,
        1,
        "git",
        started_at_ms,
        estimated_total_sec,
        format!("1/4 Git: stahuji a pĹ™ipravuji vÄ›tev {valid_branch}â€¦"),
    );
    log_sink(
        "info",
        &format!("ZahĂˇjen build vÄ›tve {valid_branch} v internĂ­ sloĹľce git-cache."),
    );

    let force_npm_ci = ctx.force_npm_ci;
    let replace_slot_id = ctx.replace_slot_id.clone();

    tokio::spawn(async move {
        let result = execute_branch_build_pipeline(
            &app,
            &ctx.app_data_dir,
            &ctx.versions_root,
            &valid_branch,
            &ctx.active_build,
            &ctx.server_mutex,
            &cancelled_flag,
            &log_sink,
            started_at_ms,
            estimated_total_sec,
            force_npm_ci,
            replace_slot_id,
            replace_same_commit,
            keep_only_latest,
        )
        .await;

        {
            let mut guard = ctx.active_build.lock().await;
            *guard = None;
        }

        let was_cancelled = cancelled_flag.load(Ordering::SeqCst);
        if let Ok(mut cache_guard) = ctx.storage_cache.lock() {
            *cache_guard = None;
        }
        match result {
            Ok((installed, npm_ci_sec, npm_build_sec)) => {
                let mut should_stop_server = false;
                if let Ok(mut cfg_guard) = ctx.config_mutex.lock() {
                    if let Some(ci_s) = npm_ci_sec {
                        cfg_guard.last_npm_ci_sec = Some(ci_s);
                    }
                    cfg_guard.last_npm_build_sec = Some(npm_build_sec);
                    if auto_activate {
                        let next_source = format!("version:{}", installed.id);
                        if cfg_guard.active_source != next_source {
                            cfg_guard.active_source = next_source;
                            should_stop_server = true;
                        }
                    }
                    let _ = crate::config::save_config_atomic(&ctx.config_path, &cfg_guard);
                }

                if should_stop_server {
                    let mut srv_guard = ctx.server_mutex.lock().await;
                    if let Some(handle) = srv_guard.take() {
                        let old_port = handle.port;
                        handle.stop().await;
                        log_sink(
                            "info",
                            &format!(
                                "Server na portu {old_port} zastaven kvĹŻli automatickĂ© aktivaci {}.",
                                installed.id
                            ),
                        );
                    }
                }

                if keep_only_latest {
                    let cleanup_result = {
                        let srv_guard = ctx.server_mutex.lock().await;
                        let active_root = srv_guard.as_ref().map(|server| server.root_dir.clone());
                        let versions_root = ctx.versions_root.clone();
                        let selected_id = ctx
                            .config_mutex
                            .lock()
                            .ok()
                            .and_then(|cfg| cfg.active_source.strip_prefix("version:").map(str::to_string));
                        let mut preserve_ids = vec![installed.id.clone()];
                        if let Some(selected_id) = selected_id {
                            if !preserve_ids.contains(&selected_id) {
                                preserve_ids.push(selected_id);
                            }
                        }
                        tokio::task::spawn_blocking(move || {
                            crate::versions::cleanup_obsolete_branch_versions(
                                &versions_root,
                                &preserve_ids,
                                active_root.as_deref(),
                                None,
                            )
                        })
                        .await
                    };
                    match cleanup_result {
                        Ok(Ok(removed)) if removed.deleted_count > 0 => log_sink(
                            "info",
                            &format!(
                                "OdstranÄ›no {} starĹˇĂ­ch nepĹ™ipnutĂ˝ch instalacĂ­ sledovanĂ˝ch vÄ›tvĂ­.",
                                removed.deleted_count
                            ),
                        ),
                        Ok(Ok(_)) => {}
                        Ok(Err(err)) => log_sink(
                            "warn",
                            &format!("Ăšklid starĹˇĂ­ch instalacĂ­ se nezdaĹ™il: {}", err.message),
                        ),
                        Err(err) => log_sink(
                            "warn",
                            &format!("Ăšklid starĹˇĂ­ch instalacĂ­ se nezdaĹ™il: {err}"),
                        ),
                    }
                }

                let message = format!(
                    "VÄ›tev {} ({}) byla sestavena a uloĹľena jako {}.",
                    valid_branch,
                    installed
                        .commit_sha
                        .as_deref()
                        .map(|s| &s[..7.min(s.len())])
                        .unwrap_or("commit"),
                    installed.id
                );
                log_sink("info", &message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent {
                        running: false,
                        success: Some(true),
                        cancelled: false,
                        exit_code: Some(0),
                        message,
                        step: Some(4),
                        total_steps: Some(4),
                        phase: Some("install".to_string()),
                        started_at_ms: Some(started_at_ms),
                        estimated_total_sec: Some(estimated_total_sec),
                        installed_version_id: Some(installed.id.clone()),
                        installed_version_name: Some(installed.name.clone()),
                        percent: Some(100),
                    },
                );
            }
            Err(err) => {
                let cancelled = was_cancelled || err.code == "BUILD_CANCELLED";
                log_sink(if cancelled { "warn" } else { "error" }, &err.message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent::simple(false, Some(false), cancelled, None, err.message),
                );
            }
        }
    });

    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn start_tag_snapshot_build(
    app: AppHandle,
    ctx: BranchBuildContext,
    tag: String,
    release_name: String,
    release_notes: Option<String>,
    log_sink: Arc<dyn Fn(&str, &str) + Send + Sync>,
) -> Result<(), AppError> {
    let valid_tag = tag.trim().to_string();
    if !is_safe_tag_name(&valid_tag) {
        return Err(AppError::invalid_input(
            format!("NeplatnĂ˝ nĂˇzev release tagu '{valid_tag}'."),
            format!("Rejected tag name: {valid_tag}"),
        ));
    }
    platform::npm_executable()?;
    check_git_available()?;
    crate::versions::check_free_disk_space_for_build(&ctx.app_data_dir)?;

    let mut guard = ctx.active_build.lock().await;
    if guard.is_some() {
        return Err(AppError::conflict(
            "MomentĂˇlnÄ› jiĹľ probĂ­hĂˇ jinĂ˝ build.",
            "active_build is occupied",
        ));
    }

    let cancelled_flag = Arc::new(AtomicBool::new(false));
    *guard = Some(ActiveBuildHandle {
        pid: None,
        cancelled: cancelled_flag.clone(),
    });
    drop(guard);

    let started_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    let (est_ci, est_build, auto_activate) = ctx
        .config_mutex
        .lock()
        .map(|c| {
            (
                c.last_npm_ci_sec.unwrap_or(20),
                c.last_npm_build_sec.unwrap_or(12),
                c.auto_activate_updated_build,
            )
        })
        .unwrap_or((20, 12, true));
    let estimated_total_sec = 4 + est_ci.min(180) + est_build.min(180);

    emit_branch_step(
        &app,
        1,
        "git",
        started_at_ms,
        estimated_total_sec,
        format!("1/4 Git: stahuji a pĹ™ipravuji tag {valid_tag}â€¦"),
    );
    log_sink(
        "info",
        &format!("ZahĂˇjen build release tagu {valid_tag} v internĂ­ sloĹľce git-cache."),
    );

    tokio::spawn(async move {
        let result = async {
            let app_dir_owned = ctx.app_data_dir.clone();
            let tag_owned = valid_tag.clone();

            let (worktree_dir, sha, commit_msg, commit_date, needs_npm_ci, lock_sha) =
                tokio::task::spawn_blocking(move || {
                    let repo_dir = ensure_internal_repo_fetched(&app_dir_owned)?;
                    run_git_checked_with_timeout(
                        Some(&repo_dir),
                        &["fetch", "--tags", "origin"],
                        "NepodaĹ™ilo se stĂˇhnout release tagy z GitHubu.",
                        GIT_FETCH_TIMEOUT,
                    )?;
                    let tag_ref = format!("refs/tags/{tag_owned}^{{commit}}");
                    let sha = run_git_checked(
                        Some(&repo_dir),
                        &["rev-parse", "--verify", "--end-of-options", &tag_ref],
                        "NepodaĹ™ilo se najĂ­t commit pro vybranĂ˝ release tag.",
                    )?;
                    let commit_msg = run_git_checked(
                        Some(&repo_dir),
                        &["log", "-1", "--format=%s", &sha, "--"],
                        "NepodaĹ™ilo se pĹ™eÄŤĂ­st zprĂˇvu commitu.",
                    )?;
                    let commit_date = run_git_checked(
                        Some(&repo_dir),
                        &["log", "-1", "--format=%cd", "--date=format:%Y-%m-%d %H:%M", &sha, "--"],
                        "NepodaĹ™ilo se pĹ™eÄŤĂ­st datum commitu.",
                    )
                    .ok()
                    .filter(|s| !s.is_empty());

                    let worktree_dir = git_cache_worktree_dir(&app_dir_owned);
                    let _ = run_git_checked(
                        Some(&repo_dir),
                        &["worktree", "prune"],
                        "ÄŚiĹˇtÄ›nĂ­ starĂ˝ch worktree zĂˇznamĹŻ",
                    );

                    if !worktree_dir.join(".git").exists() {
                        if worktree_dir.exists() {
                            let _ = fs::remove_dir_all(&worktree_dir);
                        }
                        let wt_str = worktree_dir.to_string_lossy().to_string();
                        run_git_checked_with_timeout(
                            Some(&repo_dir),
                            &["worktree", "add", "--detach", "--", &wt_str, &sha],
                            "NepodaĹ™ilo se pĹ™ipravit pracovnĂ­ strom git-cache\\build-worktree.",
                            GIT_CLONE_TIMEOUT,
                        )?;
                    } else {
                        run_git_checked_with_timeout(
                            Some(&worktree_dir),
                            &["checkout", "--detach", "--force", &sha, "--"],
                            "NepodaĹ™ilo se pĹ™epnout pracovnĂ­ strom na tag.",
                            GIT_FETCH_TIMEOUT,
                        )?;
                        run_git_checked_with_timeout(
                            Some(&worktree_dir),
                            &["clean", "-fdx", "-e", "node_modules", "-e", ".launcher-lock.sha256"],
                            "NepodaĹ™ilo se vyÄŤistit pracovnĂ­ strom pĹ™ed buildem.",
                            GIT_FETCH_TIMEOUT,
                        )?;
                    }

                    let lock_path = worktree_dir.join("package-lock.json");
                    let lock_sha = if lock_path.is_file() {
                        Some(compute_sha256_file(&lock_path)?)
                    } else {
                        None
                    };
                    let marker_path = worktree_dir.join(".launcher-lock.sha256");
                    let existing_marker = fs::read_to_string(&marker_path).ok();
                    let needs_npm_ci = !worktree_dir.join("node_modules").is_dir()
                        || match (&lock_sha, &existing_marker) {
                            (Some(cur), Some(prev)) => cur.trim() != prev.trim(),
                            _ => true,
                        };

                    Ok::<_, AppError>((worktree_dir, sha, commit_msg, commit_date, needs_npm_ci, lock_sha))
                })
                .await
                .map_err(|err| AppError::io("PĹ™Ă­prava pracovnĂ­ho stromu pro tag selhala.", err))??;

            let npm_ci_sec = if needs_npm_ci {
                emit_branch_step(
                    &app,
                    2,
                    "deps",
                    started_at_ms,
                    estimated_total_sec,
                    format!("2/4 ZĂˇvislosti: instaluji balĂ­ÄŤky (`npm ci`) pro {valid_tag}â€¦"),
                );
                let ci_start = Instant::now();
                run_cancellable_npm_step(
                    &worktree_dir,
                    &["ci"],
                    &ctx.active_build,
                    &cancelled_flag,
                    &log_sink,
                    &format!("SpouĹˇtĂ­m `{} ci` v internĂ­ cacheâ€¦", platform::NPM_DISPLAY_NAME),
                )
                .await?;
                if let Some(hash) = &lock_sha {
                    let _ = fs::write(worktree_dir.join(".launcher-lock.sha256"), hash.as_bytes());
                }
                Some(ci_start.elapsed().as_secs().max(1) as u32)
            } else {
                None
            };

            emit_branch_step(
                &app,
                3,
                "build",
                started_at_ms,
                estimated_total_sec,
                format!("3/4 Build: sestavuji {valid_tag} (`npm run build`)â€¦"),
            );
            let build_start = Instant::now();
            run_cancellable_npm_step(
                &worktree_dir,
                &["run", "build"],
                &ctx.active_build,
                &cancelled_flag,
                &log_sink,
                &format!("SpouĹˇtĂ­m `{} run build` pro tag {valid_tag}â€¦", platform::NPM_DISPLAY_NAME),
            )
            .await?;
            let npm_build_sec = build_start.elapsed().as_secs().max(1) as u32;

            emit_branch_step(
                &app,
                4,
                "install",
                started_at_ms,
                estimated_total_sec,
                format!("4/4 UklĂˇdĂˇm release {valid_tag} do knihovnyâ€¦"),
            );

            let versions_owned = ctx.versions_root.clone();
            let tag_for_install = valid_tag.clone();
            let rel_name = if release_name.trim().is_empty() {
                valid_tag.clone()
            } else {
                release_name
            };
            let installed = tokio::task::spawn_blocking(move || {
                let dist_dir = worktree_dir.join("dist");
                let changelog_snapshot = read_bounded_changelog_snapshot(&worktree_dir);
                install_dist_dir_as_version(
                    &dist_dir,
                    &versions_owned,
                    &tag_for_install,
                    VersionInstallOptions {
                        display_name: Some(rel_name),
                        version_label: Some(tag_for_install.clone()),
                        source: VersionSource::Github,
                        release_tag: Some(tag_for_install.clone()),
                        asset_name: None,
                        branch: None,
                        commit_sha: Some(sha),
                        commit_message: if commit_msg.is_empty() { None } else { Some(commit_msg) },
                        commit_date,
                        pinned: false,
                        release_notes,
                        changelog_snapshot,
                        sha256: None,
                        checksum_status: None,
                    },
                )
            })
            .await
            .map_err(|err| AppError::io("UklĂˇdĂˇnĂ­ release buildu selhalo.", err))??;

            Ok::<_, AppError>((installed, npm_ci_sec, npm_build_sec))
        }
        .await;

        {
            let mut guard = ctx.active_build.lock().await;
            *guard = None;
        }
        let was_cancelled = cancelled_flag.load(Ordering::SeqCst);
        if let Ok(mut cache_guard) = ctx.storage_cache.lock() {
            *cache_guard = None;
        }

        match result {
            Ok((installed, npm_ci_sec, npm_build_sec)) => {
                let mut should_stop_server = false;
                if let Ok(mut cfg_guard) = ctx.config_mutex.lock() {
                    if let Some(ci_s) = npm_ci_sec {
                        cfg_guard.last_npm_ci_sec = Some(ci_s);
                    }
                    cfg_guard.last_npm_build_sec = Some(npm_build_sec);
                    if auto_activate {
                        let next_source = format!("version:{}", installed.id);
                        if cfg_guard.active_source != next_source {
                            cfg_guard.active_source = next_source;
                            should_stop_server = true;
                        }
                    }
                    let _ = crate::config::save_config_atomic(&ctx.config_path, &cfg_guard);
                }
                if should_stop_server {
                    let mut srv_guard = ctx.server_mutex.lock().await;
                    if let Some(handle) = srv_guard.take() {
                        handle.stop().await;
                    }
                }
                let message = format!("Release {valid_tag} byl sestaven a uloĹľen jako {}.", installed.id);
                log_sink("info", &message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent {
                        running: false,
                        success: Some(true),
                        cancelled: false,
                        exit_code: Some(0),
                        message,
                        step: Some(4),
                        total_steps: Some(4),
                        phase: Some("install".to_string()),
                        started_at_ms: Some(started_at_ms),
                        estimated_total_sec: Some(estimated_total_sec),
                        installed_version_id: Some(installed.id),
                        installed_version_name: Some(installed.name),
                        percent: Some(100),
                    },
                );
            }
            Err(err) => {
                let cancelled = was_cancelled || err.code == "BUILD_CANCELLED";
                log_sink(if cancelled { "warn" } else { "error" }, &err.message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent::simple(false, Some(false), cancelled, None, err.message),
                );
            }
        }
    });

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn execute_branch_build_pipeline(
    app: &AppHandle,
    app_data_dir: &Path,
    versions_root: &Path,
    branch: &str,
    active_build: &Arc<Mutex<Option<ActiveBuildHandle>>>,
    server_mutex: &Arc<Mutex<Option<crate::server::ServerHandle>>>,
    cancelled_flag: &Arc<AtomicBool>,
    log_sink: &Arc<dyn Fn(&str, &str) + Send + Sync>,
    started_at_ms: u64,
    estimated_total_sec: u32,
    force_npm_ci: bool,
    replace_slot_id: Option<String>,
    replace_same_commit: bool,
    keep_only_latest: bool,
) -> Result<(InstalledVersion, Option<u32>, u32), AppError> {
    let app_dir_owned = app_data_dir.to_path_buf();
    let branch_owned = branch.to_string();

    let (worktree_dir, sha, commit_msg, commit_date, pkg_version, needs_npm_ci, lock_sha) =
        tokio::task::spawn_blocking(move || {
            let repo_dir = ensure_internal_repo_fetched(&app_dir_owned)?;
            let remote_ref = format!("refs/remotes/origin/{branch_owned}");
            let sha = run_git_checked(
                Some(&repo_dir),
                &["rev-parse", "--verify", "--end-of-options", &remote_ref],
                "NepodaĹ™ilo se najĂ­t cĂ­lovĂ˝ commit vÄ›tve.",
            )?;
            let commit_msg = run_git_checked(
                Some(&repo_dir),
                &["log", "-1", "--format=%s", &sha, "--"],
                "NepodaĹ™ilo se pĹ™eÄŤĂ­st zprĂˇvu commitu.",
            )?;
            let commit_date = run_git_checked(
                Some(&repo_dir),
                &["log", "-1", "--format=%cd", "--date=format:%Y-%m-%d %H:%M", &sha, "--"],
                "NepodaĹ™ilo se pĹ™eÄŤĂ­st datum commitu.",
            )
            .ok()
            .filter(|s| !s.is_empty());

            let worktree_dir = git_cache_worktree_dir(&app_dir_owned);
            let _ = run_git_checked(
                Some(&repo_dir),
                &["worktree", "prune"],
                "ÄŚiĹˇtÄ›nĂ­ starĂ˝ch worktree zĂˇznamĹŻ",
            );

            if !worktree_dir.join(".git").exists() {
                if worktree_dir.exists() {
                    let _ = fs::remove_dir_all(&worktree_dir);
                }
                let wt_str = worktree_dir.to_string_lossy().to_string();
                run_git_checked_with_timeout(
                    Some(&repo_dir),
                    &["worktree", "add", "--detach", "--", &wt_str, &sha],
                    "NepodaĹ™ilo se pĹ™ipravit pracovnĂ­ strom git-cache\\build-worktree.",
                    GIT_CLONE_TIMEOUT,
                )?;
            } else {
                run_git_checked_with_timeout(
                    Some(&worktree_dir),
                    &["checkout", "--detach", "--force", &sha, "--"],
                    "NepodaĹ™ilo se pĹ™epnout internĂ­ pracovnĂ­ strom na cĂ­lovĂ˝ commit.",
                    GIT_FETCH_TIMEOUT,
                )?;
                run_git_checked_with_timeout(
                    Some(&worktree_dir),
                    &["clean", "-fdx", "-e", "node_modules", "-e", ".launcher-lock.sha256"],
                    "NepodaĹ™ilo se vyÄŤistit internĂ­ pracovnĂ­ strom pĹ™ed buildem.",
                    GIT_FETCH_TIMEOUT,
                )?;
            }

            let pkg_version = read_package_version_clean(&worktree_dir.join("package.json"));
            let lock_path = worktree_dir.join("package-lock.json");
            let lock_sha = if lock_path.is_file() {
                Some(compute_sha256_file(&lock_path)?)
            } else {
                None
            };

            let marker_path = worktree_dir.join(".launcher-lock.sha256");
            if force_npm_ci {
                let _ = fs::remove_file(&marker_path);
                let nm = worktree_dir.join("node_modules");
                if nm.exists() {
                    let _ = fs::remove_dir_all(&nm);
                }
            }
            let existing_marker = fs::read_to_string(&marker_path).ok();
            let node_modules_exists = worktree_dir.join("node_modules").is_dir();
            let needs_npm_ci = force_npm_ci
                || !node_modules_exists
                || match (&lock_sha, &existing_marker) {
                    (Some(cur), Some(prev)) => cur.trim() != prev.trim(),
                    _ => true,
                };

            Ok::<_, AppError>((
                worktree_dir,
                sha,
                commit_msg,
                commit_date,
                pkg_version,
                needs_npm_ci,
                lock_sha,
            ))
        })
        .await
        .map_err(|err| AppError::io("PĹ™Ă­prava pracovnĂ­ho stromu selhala.", err))??;

    if cancelled_flag.load(Ordering::SeqCst) {
        return Err(AppError::new(
            "BUILD_CANCELLED",
            "SestavenĂ­ vÄ›tve bylo zruĹˇeno uĹľivatelem.",
            "Cancelled before npm steps",
        ));
    }

    let npm_ci_sec = if needs_npm_ci {
        emit_branch_step(
            app,
            2,
            "deps",
            started_at_ms,
            estimated_total_sec,
            format!("2/4 ZĂˇvislosti: instaluji balĂ­ÄŤky (`npm ci`) pro {branch}â€¦"),
        );
        let ci_start = Instant::now();
        run_cancellable_npm_step(
            &worktree_dir,
            &["ci"],
            active_build,
            cancelled_flag,
            log_sink,
            &format!("SpouĹˇtĂ­m `{} ci` v internĂ­ cacheâ€¦", platform::NPM_DISPLAY_NAME),
        )
        .await?;

        if let Some(hash) = &lock_sha {
            let _ = fs::write(worktree_dir.join(".launcher-lock.sha256"), hash.as_bytes());
        }
        Some(ci_start.elapsed().as_secs().max(1) as u32)
    } else {
        log_sink(
            "info",
            "ZĂˇvislosti `node_modules` odpovĂ­dajĂ­ package-lock.json â€” pĹ™eskakuji `npm ci` (pĹ™echod na 3/4).",
        );
        None
    };

    emit_branch_step(
        app,
        3,
        "build",
        started_at_ms,
        estimated_total_sec,
        format!("3/4 Build: sestavuji {branch} (`npm run build`)â€¦"),
    );
    let build_start = Instant::now();
    run_cancellable_npm_step(
        &worktree_dir,
        &["run", "build"],
        active_build,
        cancelled_flag,
        log_sink,
        &format!("SpouĹˇtĂ­m `{} run build` pro vÄ›tev {branch}â€¦", platform::NPM_DISPLAY_NAME),
    )
    .await?;
    let npm_build_sec = build_start.elapsed().as_secs().max(1) as u32;

    emit_branch_step(
        app,
        4,
        "install",
        started_at_ms,
        estimated_total_sec,
        format!("4/4 UklĂˇdĂˇm verzi {branch} do knihovnyâ€¦"),
    );

    let active_server_root = {
        let srv_guard = server_mutex.lock().await;
        srv_guard.as_ref().map(|s| s.root_dir.clone())
    };

    let versions_owned = versions_root.to_path_buf();
    let branch_owned = branch.to_string();
    let installed = tokio::task::spawn_blocking(move || {
        let dist_dir = worktree_dir.join("dist");
        let changelog_snapshot = read_bounded_changelog_snapshot(&worktree_dir);
        let version_label = resolve_branch_version_label(
            &branch_owned,
            pkg_version.as_deref(),
            changelog_snapshot.as_deref(),
        );

        if let Some(target_id) = replace_slot_id {
            return crate::versions::replace_version_dist_preserving_meta(
                &versions_owned,
                &target_id,
                &dist_dir,
                false,
                Some(version_label),
                Some(sha),
                if commit_msg.is_empty() {
                    None
                } else {
                    Some(commit_msg)
                },
                commit_date,
                changelog_snapshot,
                Some("manifest".to_string()),
            );
        }

        if replace_same_commit || keep_only_latest {
            if let Some(existing) = crate::versions::find_replaceable_branch_slot(
                &versions_owned,
                &branch_owned,
                &sha,
                keep_only_latest,
                active_server_root.as_deref(),
            ) {
                return crate::versions::replace_version_dist_preserving_meta(
                    &versions_owned,
                    &existing.id,
                    &dist_dir,
                    false,
                    Some(version_label),
                    Some(sha),
                    if commit_msg.is_empty() {
                        None
                    } else {
                        Some(commit_msg)
                    },
                    commit_date,
                    changelog_snapshot,
                    Some("manifest".to_string()),
                );
            }
        }

pub fn extract_semver_from_text(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    for i in 0..bytes.len() {
        if !bytes[i].is_ascii_digit() {
            continue;
        }
        if i > 0 && (bytes[i - 1].is_ascii_digit() || bytes[i - 1] == b'.') {
            continue;
        }
        let rest = &input[i..];
        let mut parts = rest.splitn(4, '.');
        let major = parts.next()?;
        let minor = parts.next()?;
        let patch_raw = parts.next()?;
        let patch: String = patch_raw.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !major.is_empty()
            && major.chars().all(|c| c.is_ascii_digit())
            && !minor.is_empty()
            && minor.chars().all(|c| c.is_ascii_digit())
            && !patch.is_empty()
        {
            return Some(format!("{major}.{minor}.{patch}"));
        }
    }
    None
}

pub fn resolve_branch_version_label(
    branch: &str,
    pkg_version: Option<&str>,
    changelog_snapshot: Option<&str>,
) -> String {
    let mut best: Option<(u64, u64, u64, String)> = None;
    let mut consider = |candidate: Option<String>| {
        if let Some(s) = candidate {
            if let Some(ver) = extract_semver_from_text(&s) {
                let nums: Vec<u64> = ver.split('.').filter_map(|p| p.parse::<u64>().ok()).collect();
                if nums.len() == 3 {
                    let (a, b, c) = (nums[0], nums[1], nums[2]);
                    if best.as_ref().map(|(ba, bb, bc, _)| (a, b, c) > (*ba, *bb, *bc)).unwrap_or(true) {
                        best = Some((a, b, c, ver));
                    }
                }
            }
        }
    };

    consider(pkg_version.map(|s| s.to_string()));
    consider(extract_semver_from_text(branch));
    if let Some(snap) = changelog_snapshot {
        if let Some(first_line) = snap.lines().find(|l| l.trim_start().starts_with('#')) {
            consider(Some(first_line.to_string()));
        }
    }

    best.map(|(_, _, _, v)| v)
        .or_else(|| pkg_version.map(|s| s.to_string()))
        .unwrap_or_else(|| branch.to_string())
}

        let short_sha: String = sha.chars().take(7).collect();
        let display_name = if branch_owned == "main" {
            format!("Main ({short_sha})")
        } else {
            format!("{} ({short_sha})", branch_owned)
        };
        let id_hint = format!("{}-{short_sha}", branch_owned.replace('/', "-"));

        install_dist_dir_as_version(
            &dist_dir,
            &versions_owned,
            &id_hint,
            VersionInstallOptions {
                display_name: Some(display_name),
                version_label: Some(version_label),
                source: VersionSource::Branch,
                release_tag: None,
                asset_name: None,
                branch: Some(branch_owned),
                commit_sha: Some(sha),
                commit_message: if commit_msg.is_empty() {
                    None
                } else {
                    Some(commit_msg)
                },
                commit_date,
                pinned: false,
                release_notes: None,
                changelog_snapshot,
                sha256: None,
                checksum_status: None,
            },
        )
    })
    .await
    .map_err(|err| AppError::io("UklĂˇdĂˇnĂ­ sestavenĂ© verze selhalo.", err))??;

    Ok((installed, npm_ci_sec, npm_build_sec))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_branch_names_strictly() {
        assert!(validate_branch_name("main").is_ok());
        assert!(validate_branch_name("dev/v0.21.0-survival-2").is_ok());
        assert!(validate_branch_name("dev/feature_1.2").is_ok());

        assert!(validate_branch_name("").is_err());
        assert!(validate_branch_name("-flag").is_err());
        assert!(validate_branch_name("dev/../main").is_err());
        assert!(validate_branch_name("dev\\main").is_err());
        assert!(validate_branch_name("dev main").is_err());
        assert!(validate_branch_name("dev;rm -rf").is_err());
        assert!(validate_branch_name("main@{1}").is_err());

        assert!(is_safe_tag_name("v0.20.0"));
        assert!(is_safe_tag_name("v0.21.0-rc.1"));
        assert!(!is_safe_tag_name("-flag"));
        assert!(!is_safe_tag_name("v1..2"));
        assert!(!is_safe_tag_name("v1/2"));
    }

    #[test]
    fn parses_ls_remote_heads_and_sorts_main_first() {
        let sample = "\
4b2d5c1f847b1973c4dba46644421be6752472a8\trefs/heads/dev/v0.21.0-survival-2
725ce57a38dc193bc3f33a613315306edf4fa2e4\trefs/heads/main
not-a-valid-sha\trefs/heads/dev/broken
aaaaaaaa11111111222222223333333344444444\trefs/heads/feature/unrelated
bbbbbbbb11111111222222223333333344444444\trefs/heads/dev/v0.20.0-world
";
        let list = parse_ls_remote_heads(sample);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].name, "main");
        assert!(list[0].is_main);
        assert_eq!(list[0].short_sha, "725ce57");
        assert_eq!(list[1].name, "dev/v0.21.0-survival-2");
        assert_eq!(list[2].name, "dev/v0.20.0-world");
    }

    #[test]
    fn summarizes_ci_check_runs_with_startup_failure_stale_and_skipped() {
        let startup_fail = vec![
            ApiCheckRun {
                status: "completed".to_string(),
                conclusion: Some("success".to_string()),
            },
            ApiCheckRun {
                status: "completed".to_string(),
                conclusion: Some("startup_failure".to_string()),
            },
        ];
        let res = summarize_check_runs(&startup_fail).expect("summary");
        assert_eq!(res.state, "failure");
        assert!(res.summary.contains("1/2"));

        let stale_fail = vec![ApiCheckRun {
            status: "completed".to_string(),
            conclusion: Some("stale".to_string()),
        }];
        assert_eq!(
            summarize_check_runs(&stale_fail).expect("stale").state,
            "failure"
        );

        let with_skipped = vec![
            ApiCheckRun {
                status: "completed".to_string(),
                conclusion: Some("success".to_string()),
            },
            ApiCheckRun {
                status: "completed".to_string(),
                conclusion: Some("skipped".to_string()),
            },
        ];
        let skipped_res = summarize_check_runs(&with_skipped).expect("skipped");
        assert_eq!(skipped_res.state, "success");
        assert_eq!(skipped_res.summary, "CI proĹˇlo (1/1)");

        let all_skipped = vec![ApiCheckRun {
            status: "completed".to_string(),
            conclusion: Some("skipped".to_string()),
        }];
        let all_skipped_res = summarize_check_runs(&all_skipped).expect("all skipped");
        assert_eq!(all_skipped_res.state, "neutral");
        assert!(all_skipped_res.summary.contains("0/1"));
    }

    #[test]
    fn bounded_changelog_snapshot_trims_partial_utf8_at_boundary() {
        let dir = tempfile::tempdir().expect("tempdir");
        let chunk = "ÄŤ".repeat(MAX_CHANGELOG_SNAPSHOT_BYTES / 2 + 100);
        fs::write(dir.path().join("CHANGELOG.md"), chunk.as_bytes()).expect("write");

        let snap = read_bounded_changelog_snapshot(dir.path()).expect("snapshot");
        assert!(!snap.contains('\u{FFFD}'));
        assert!(snap.len() <= MAX_CHANGELOG_SNAPSHOT_BYTES);
    }

    #[test]
    fn real_git_repo_commands_rev_parse_log_and_second_checkout_work() {
        let dir = tempfile::tempdir().expect("tempdir");
        let origin_dir = dir.path().join("origin");
        fs::create_dir_all(&origin_dir).expect("mkdir");

        run_git_checked(Some(&origin_dir), &["init", "-b", "main"], "init").expect("init");
        run_git_checked(Some(&origin_dir), &["config", "user.email", "test@example.com"], "email").expect("email");
        run_git_checked(Some(&origin_dir), &["config", "user.name", "Test"], "name").expect("name");

        fs::write(origin_dir.join("file.txt"), "one").expect("write 1");
        run_git_checked(Some(&origin_dir), &["add", "--", "file.txt"], "add 1").expect("add 1");
        run_git_checked(Some(&origin_dir), &["commit", "-m", "feat: first commit"], "c1").expect("c1");
        let sha1 = run_git_checked(Some(&origin_dir), &["rev-parse", "--verify", "--end-of-options", "HEAD"], "sha1").expect("sha1");

        fs::write(origin_dir.join("file.txt"), "two").expect("write 2");
        run_git_checked(Some(&origin_dir), &["add", "--", "file.txt"], "add 2").expect("add 2");
        run_git_checked(Some(&origin_dir), &["commit", "-m", "fix: second commit"], "c2").expect("c2");
        let sha2 = run_git_checked(Some(&origin_dir), &["rev-parse", "--verify", "--end-of-options", "HEAD"], "sha2").expect("sha2");

        let mirror_dir = dir.path().join("mirror");
        let origin_url = origin_dir.to_string_lossy().to_string();
        let mirror_str = mirror_dir.to_string_lossy().to_string();
        run_git_checked(
            None,
            &["clone", "--no-checkout", "--", &origin_url, &mirror_str],
            "clone",
        )
        .expect("clone");

        let resolved = run_git_checked(
            Some(&mirror_dir),
            &["rev-parse", "--verify", "--end-of-options", "refs/remotes/origin/main"],
            "rev-parse remote ref",
        )
        .expect("rev-parse remote ref");
        assert_eq!(resolved, sha2);

        let range = format!("{sha1}..refs/remotes/origin/main");
        let log_range = run_git_checked(
            Some(&mirror_dir),
            &["log", "--oneline", "-n", "15", &range, "--"],
            "log range",
        )
        .expect("log range");
        let parsed = parse_git_log_oneline(&log_range, 15);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].message, "fix: second commit");

        let subj = run_git_checked(
            Some(&mirror_dir),
            &["log", "-1", "--format=%s", &sha2, "--"],
            "log subject",
        )
        .expect("log subject");
        assert_eq!(subj, "fix: second commit");

        let wt_dir = dir.path().join("build-worktree");
        let wt_str = wt_dir.to_string_lossy().to_string();
        run_git_checked(
            Some(&mirror_dir),
            &["worktree", "add", "--detach", "--", &wt_str, &sha1],
            "worktree add",
        )
        .expect("worktree add");
        assert_eq!(fs::read_to_string(wt_dir.join("file.txt")).expect("read 1"), "one");

        // Simulate 2nd build checkout on existing worktree.
        run_git_checked(
            Some(&wt_dir),
            &["checkout", "--detach", "--force", &sha2, "--"],
            "second checkout",
        )
        .expect("second checkout");
        assert_eq!(fs::read_to_string(wt_dir.join("file.txt")).expect("read 2"), "two");
    }

    #[test]
    fn parses_git_log_oneline_cleanly() {
        let log = "abc1234 feat: add oil rig\ndef5678 fix: terrain border\n\n";
        let items = parse_git_log_oneline(log, 10);
        assert_eq!(items.len(), 2);
        assert_eq!(
            items[0],
            BranchCommitSummary {
                short_sha: "abc1234".to_string(),
                message: "feat: add oil rig".to_string()
            }
        );
        assert_eq!(items[1].short_sha, "def5678");
    }

    #[test]
    fn compares_semver_tags_for_launcher_update() {
        assert!(is_newer_semver("v0.2.1", "0.2.0"));
        assert!(is_newer_semver("v1.0.0", "0.2.0"));
        assert!(!is_newer_semver("v0.2.0", "0.2.0"));
        assert!(!is_newer_semver("v0.1.9", "0.2.0"));
    }

    #[test]
    fn compares_short_and_full_commit_shas_safely() {
        assert!(same_commit_sha(
            "725ce57a38dc",
            "725ce57a38dc193bc3f33a613315306edf4fa2e4"
        ));
        assert!(same_commit_sha(
            "725CE57A38DC193BC3F33A613315306EDF4FA2E4",
            "725ce57"
        ));
        assert!(!same_commit_sha(
            "4b2d5c1f847b",
            "725ce57a38dc193bc3f33a613315306edf4fa2e4"
        ));
        assert!(!same_commit_sha("abc", "abc1234"));
    }

    #[test]
    fn launcher_update_only_considers_releases_for_this_system() {
        let parse = || -> Vec<ApiLauncherRelease> {
            serde_json::from_str(
                r#"[
                {"tag_name":"v0.6.0","html_url":"mac","assets":[{"name":"Tideland.Launcher_0.6.0_universal.dmg","browser_download_url":"https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v1/Tideland.dmg"}]},
                {"tag_name":"v0.5.2","html_url":"win","assets":[{"name":"Tideland.Launcher_0.5.2_x64-setup.exe","browser_download_url":"https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v2/Tideland.exe"}]},
                {"tag_name":"v0.7.0","html_url":"draft","draft":true,"assets":[{"name":"a.exe"}]},
                {"tag_name":"v9.0.0","html_url":"empty"}]"#,
            )
            .expect("releases")
        };
        let tag = |suffixes: &[&str]| newest_installable_release(parse(), suffixes).map(|r| r.tag_name);
        assert_eq!(tag(&[".dmg"]).as_deref(), Some("v0.6.0"));
        assert_eq!(tag(&[".exe", ".msi"]).as_deref(), Some("v0.5.2"));
        assert_eq!(tag(&[".deb"]), None);
        // Installed 0.5.2 sees the shared 0.6.0 as an update, an installed 0.6.0 does not.
        assert!(is_newer_semver("v0.6.0", "0.5.2"));
        assert!(!is_newer_semver("v0.6.0", "0.6.0"));
        assert!(is_launcher_asset_eligible(
            "Tideland_0.6.0_x64-setup.exe",
            &[".exe"],
            true
        ));
        assert!(!is_launcher_asset_eligible(
            "Tideland_0.6.0_arm64-setup.exe",
            &[".exe"],
            true
        ));
        assert!(is_launcher_asset_eligible(
            "Tideland_0.6.0_universal.dmg",
            &[".dmg"],
            false
        ));
    }
}

```

### T:\Tideland-Launcher\src-tauri\src\browser.rs
```
use crate::config::{BenchmarkWindowSize, BrowserChoice, ProfileMode};
use crate::error::AppError;
use crate::platform;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserLaunchResult {
    pub browser_name: String,
    pub executable_path: String,
    pub url: String,
    pub profile_mode: ProfileMode,
    pub benchmark_unbounded_fps: bool,
    pub benchmark_disable_vsync: bool,
    pub benchmark_window_size: BenchmarkWindowSize,
    pub pid: u32,
}

pub fn validate_local_game_url(port: u16) -> Result<String, AppError> {
    if port < 1024 {
        return Err(AppError::invalid_input(
            "Port pro spuĹˇtÄ›nĂ­ hry nenĂ­ platnĂ˝.",
            format!("port={port}"),
        ));
    }

    let raw = format!("http://127.0.0.1:{port}/");
    let parsed = Url::parse(&raw).map_err(|err| {
        AppError::invalid_input(
            "NepodaĹ™ilo se sestavit platnou lokĂˇlnĂ­ URL hry.",
            err.to_string(),
        )
    })?;

    if parsed.scheme() != "http"
        || parsed.host_str() != Some("127.0.0.1")
        || parsed.port() != Some(port)
        || parsed.path() != "/"
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(AppError::invalid_input(
            "OtevĂ­ranĂˇ URL adresa hry nesplĹuje omezenĂ­ na 127.0.0.1.",
            raw,
        ));
    }

    Ok(parsed.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedBrowser {
    pub name: String,
    /// Chromium binary, or an app bundle when `app_mode` is false (empty = system default browser).
    pub path: PathBuf,
    /// Supports `--app` and `--user-data-dir`. Arc and Safari do not and open a normal window.
    pub app_mode: bool,
}

impl ResolvedBrowser {
    fn chromium(name: &str, path: impl Into<PathBuf>) -> Self {
        Self {
            name: name.to_string(),
            path: path.into(),
            app_mode: true,
        }
    }

    fn plain_window(name: &str, path: impl Into<PathBuf>) -> Self {
        Self {
            name: name.to_string(),
            path: path.into(),
            app_mode: false,
        }
    }
}

pub fn resolve_browser_executable(
    choice: BrowserChoice,
    custom_path: Option<&str>,
) -> Result<ResolvedBrowser, AppError> {
    resolve_from_detection(platform::detect_browsers()?, choice, custom_path)
}

fn resolve_from_detection(
    detected: platform::BrowserDetection,
    choice: BrowserChoice,
    custom_path: Option<&str>,
) -> Result<ResolvedBrowser, AppError> {
    let missing = |name: &str| {
        AppError::not_found(
            format!("{name} nebyl na tomto poÄŤĂ­taÄŤi nalezen. Zvolte Auto nebo jinĂ˝ prohlĂ­ĹľeÄŤ."),
            format!("{name} not found"),
        )
    };

    match choice {
        BrowserChoice::Auto => {
            if let Some(chrome) = detected.chrome_path {
                return Ok(ResolvedBrowser::chromium("Google Chrome", chrome));
            }
            if let Some(edge) = detected.edge_path {
                return Ok(ResolvedBrowser::chromium("Microsoft Edge", edge));
            }
            if let Some(brave) = detected.brave_path {
                return Ok(ResolvedBrowser::chromium("Brave", brave));
            }
            if let Some(arc) = detected.arc_path {
                return Ok(ResolvedBrowser::plain_window("Arc", arc));
            }
            if let Some(safari) = detected.safari_path {
                return Ok(ResolvedBrowser::plain_window("Safari", safari));
            }
            if detected.platform == "macos" {
                return Ok(ResolvedBrowser::plain_window("VĂ˝chozĂ­ prohlĂ­ĹľeÄŤ", ""));
            }
            Err(AppError::not_found(
                "V systĂ©mu nebyl nalezen Google Chrome ani Microsoft Edge. Nastavte vlastnĂ­ cestu k prohlĂ­ĹľeÄŤi v NastavenĂ­.",
                "Neither Chrome nor Edge found in standard Windows directories",
            ))
        }
        BrowserChoice::Chrome => {
            let Some(chrome) = detected.chrome_path else {
                return Err(AppError::not_found(
                    "Google Chrome nebyl na tomto poÄŤĂ­taÄŤi nalezen. Zvolte Auto, Edge nebo vlastnĂ­ prohlĂ­ĹľeÄŤ.",
                    "Chrome executable not found",
                ));
            };
            Ok(ResolvedBrowser::chromium("Google Chrome", chrome))
        }
        BrowserChoice::Edge => {
            let Some(edge) = detected.edge_path else {
                return Err(AppError::not_found(
                    "Microsoft Edge nebyl na tomto poÄŤĂ­taÄŤi nalezen. Zvolte Chrome nebo vlastnĂ­ prohlĂ­ĹľeÄŤ.",
                    "Edge executable not found",
                ));
            };
            Ok(ResolvedBrowser::chromium("Microsoft Edge", edge))
        }
        BrowserChoice::Brave => detected
            .brave_path
            .map(|p| ResolvedBrowser::chromium("Brave", p))
            .ok_or_else(|| missing("Brave")),
        BrowserChoice::Arc => detected
            .arc_path
            .map(|p| ResolvedBrowser::plain_window("Arc", p))
            .ok_or_else(|| missing("Arc")),
        BrowserChoice::Safari => detected
            .safari_path
            .map(|p| ResolvedBrowser::plain_window("Safari", p))
            .ok_or_else(|| missing("Safari")),
        BrowserChoice::Custom => {
            let raw = custom_path
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    AppError::invalid_input(
                        "V NastavenĂ­ nenĂ­ vyplnÄ›nĂˇ cesta k vlastnĂ­mu prohlĂ­ĹľeÄŤi.",
                        "customBrowserPath is empty",
                    )
                })?;
            let path = PathBuf::from(raw);
            #[cfg(target_os = "macos")]
            if platform::macos::is_app_bundle(&path) {
                return resolve_custom_bundle(&path);
            }
            if !path.is_file() {
                return Err(AppError::not_found(
                    "ZadanĂ˝ spustitelnĂ˝ soubor vlastnĂ­ho prohlĂ­ĹľeÄŤe neexistuje.",
                    path.display().to_string(),
                ));
            }
            Ok(ResolvedBrowser::chromium("VlastnĂ­ prohlĂ­ĹľeÄŤ", path))
        }
    }
}

/// The file picker on macOS returns the `.app` folder, not the binary inside it.
#[cfg(target_os = "macos")]
fn resolve_custom_bundle(bundle: &Path) -> Result<ResolvedBrowser, AppError> {
    let stem = bundle.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if matches!(stem, "Safari" | "Arc") {
        return Ok(ResolvedBrowser::plain_window(stem, bundle));
    }
    platform::macos::bundle_executable(bundle)
        .map(|exe| ResolvedBrowser::chromium("VlastnĂ­ prohlĂ­ĹľeÄŤ", exe))
        .ok_or_else(|| {
            AppError::not_found(
                "Ve vybranĂ© aplikaci nebyl nalezen spustitelnĂ˝ soubor prohlĂ­ĹľeÄŤe.",
                bundle.display().to_string(),
            )
        })
}

pub fn build_launch_args(
    port: u16,
    profile_mode: ProfileMode,
    isolated_profile_dir: &Path,
    benchmark_unbounded_fps: bool,
    benchmark_disable_vsync: bool,
    benchmark_window_size: BenchmarkWindowSize,
) -> Result<(String, Vec<OsString>), AppError> {
    let url = validate_local_game_url(port)?;
    let mut args: Vec<OsString> = Vec::with_capacity(6);
    args.push(OsString::from(format!("--app={url}")));

    if profile_mode == ProfileMode::Isolated {
        let mut dir_arg = OsString::from("--user-data-dir=");
        dir_arg.push(isolated_profile_dir.as_os_str());
        args.push(dir_arg);
    }

    if benchmark_unbounded_fps {
        args.push(OsString::from("--disable-frame-rate-limit"));
    }

    if benchmark_disable_vsync {
        args.push(OsString::from("--disable-gpu-vsync"));
    }

    match benchmark_window_size {
        BenchmarkWindowSize::Default => {}
        BenchmarkWindowSize::W1280x720 => args.push(OsString::from("--window-size=1280,720")),
        BenchmarkWindowSize::W1600x900 => args.push(OsString::from("--window-size=1600,900")),
        BenchmarkWindowSize::W1920x1080 => args.push(OsString::from("--window-size=1920,1080")),
        BenchmarkWindowSize::Maximized => args.push(OsString::from("--start-maximized")),
    }

    Ok((url, args))
}

#[derive(Clone)]
pub struct BrowserTracker {
    /// Most recently started browser process.
    pub active_pid: Arc<Mutex<Option<u32>>>,
    /// Running processes with a launcher-owned profile; only these may be closed on exit.
    pub isolated_pids: Arc<Mutex<Vec<u32>>>,
}

#[allow(clippy::too_many_arguments)]
pub fn launch_browser_app_with_tracker(
    app_data_dir: &Path,
    port: u16,
    browser_choice: BrowserChoice,
    custom_browser_path: Option<&str>,
    profile_mode: ProfileMode,
    profile_dir_name: Option<&str>,
    benchmark_unbounded_fps: bool,
    benchmark_disable_vsync: bool,
    benchmark_window_size: BenchmarkWindowSize,
    tracker: BrowserTracker,
) -> Result<BrowserLaunchResult, AppError> {
    let browser = resolve_browser_executable(browser_choice, custom_browser_path)?;
    if !browser.app_mode {
        return open_in_plain_window(browser, port, benchmark_window_size);
    }
    let (browser_name, exe_path) = (browser.name, browser.path);

    let folder = profile_dir_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("isolated");
    if !crate::config::is_safe_identifier(folder) {
        return Err(AppError::invalid_input(
            "NeplatnĂ˝ identifikĂˇtor profilu prohlĂ­ĹľeÄŤe.",
            folder.to_string(),
        ));
    }
    let profiles_root = app_data_dir.join("browser-profiles");
    let isolated_dir = profiles_root.join(folder);
    if profile_mode == ProfileMode::Isolated {
        std::fs::create_dir_all(&isolated_dir).map_err(|err| {
            AppError::io(
                "NepodaĹ™ilo se pĹ™ipravit sloĹľku oddÄ›lenĂ©ho profilu prohlĂ­ĹľeÄŤe.",
                err,
            )
        })?;
        if let (Ok(canon_root), Ok(canon_prof)) = (
            std::fs::canonicalize(&profiles_root),
            std::fs::canonicalize(&isolated_dir),
        ) {
            if !canon_prof.starts_with(&canon_root) {
                return Err(AppError::invalid_input(
                    "Cesta profilu mĂ­Ĺ™Ă­ mimo povolenou sloĹľku.",
                    canon_prof.display().to_string(),
                ));
            }
        }
    }

    let (url, args) = build_launch_args(
        port,
        profile_mode,
        &isolated_dir,
        benchmark_unbounded_fps,
        benchmark_disable_vsync,
        benchmark_window_size,
    )?;

    let mut child = platform::spawn_guarded(Command::new(&exe_path).args(&args)).map_err(|err| {
        AppError::io(
            format!("NepodaĹ™ilo se spustit prohlĂ­ĹľeÄŤ {browser_name}."),
            err,
        )
    })?;

    let pid = child.id();
    if let Ok(mut guard) = tracker.active_pid.lock() {
        *guard = Some(pid);
    }
    if profile_mode == ProfileMode::Isolated {
        if let Ok(mut guard) = tracker.isolated_pids.lock() {
            guard.push(pid);
        }
    }
    std::thread::spawn(move || {
        let _ = child.wait();
        if let Ok(mut guard) = tracker.active_pid.lock() {
            if *guard == Some(pid) {
                *guard = None;
            }
        }
        if let Ok(mut guard) = tracker.isolated_pids.lock() {
            guard.retain(|p| *p != pid);
        }
    });

    Ok(BrowserLaunchResult {
        browser_name,
        executable_path: exe_path.to_string_lossy().to_string(),
        url,
        profile_mode,
        benchmark_unbounded_fps,
        benchmark_disable_vsync,
        benchmark_window_size,
        pid,
    })
}

/// Arc, Safari and the default browser: no `--app`, no separate profile and no process to track.
#[cfg(target_os = "macos")]
fn open_in_plain_window(
    browser: ResolvedBrowser,
    port: u16,
    benchmark_window_size: BenchmarkWindowSize,
) -> Result<BrowserLaunchResult, AppError> {
    let url = validate_local_game_url(port)?;
    let context = format!("NepodaĹ™ilo se spustit prohlĂ­ĹľeÄŤ {}.", browser.name);
    if browser.path.as_os_str().is_empty() {
        platform::macos::run_open(&[url.as_ref()], &context)?;
    } else {
        platform::macos::run_open(
            &["-a".as_ref(), browser.path.as_os_str(), url.as_ref()],
            &context,
        )?;
    }
    Ok(BrowserLaunchResult {
        browser_name: browser.name,
        executable_path: browser.path.to_string_lossy().to_string(),
        url,
        profile_mode: ProfileMode::System,
        benchmark_unbounded_fps: false,
        benchmark_disable_vsync: false,
        benchmark_window_size,
        pid: 0,
    })
}

#[cfg(not(target_os = "macos"))]
fn open_in_plain_window(
    browser: ResolvedBrowser,
    _port: u16,
    _benchmark_window_size: BenchmarkWindowSize,
) -> Result<BrowserLaunchResult, AppError> {
    Err(AppError::not_found(
        format!("ProhlĂ­ĹľeÄŤ {} nenĂ­ na tĂ©to platformÄ› podporovĂˇn.", browser.name),
        "plain window launch is macOS only",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_safe_args_with_spaces_czech_diacritics_and_benchmark_flags() {
        let profile = PathBuf::from(
            r"C:\Users\ĹehoĹ™ NovĂˇk\AppData\Local\TidelandLauncher\browser-profiles\isolated",
        );
        let (url, args) = build_launch_args(
            4173,
            ProfileMode::Isolated,
            &profile,
            true,
            true,
            BenchmarkWindowSize::W1920x1080,
        )
        .expect("build args");

        assert_eq!(url, "http://127.0.0.1:4173/");
        assert_eq!(args.len(), 5);
        assert_eq!(args[0], OsString::from("--app=http://127.0.0.1:4173/"));
        assert_eq!(
            args[1],
            OsString::from(
                r"--user-data-dir=C:\Users\ĹehoĹ™ NovĂˇk\AppData\Local\TidelandLauncher\browser-profiles\isolated"
            )
        );
        assert_eq!(args[2], OsString::from("--disable-frame-rate-limit"));
        assert_eq!(args[3], OsString::from("--disable-gpu-vsync"));
        assert_eq!(args[4], OsString::from("--window-size=1920,1080"));
    }

    #[test]
    fn auto_choice_prefers_chromium_and_falls_back_to_plain_windows() {
        let mut detected = platform::BrowserDetection {
            chrome_path: None,
            edge_path: None,
            brave_path: Some("/b".to_string()),
            arc_path: Some("/a".to_string()),
            safari_path: Some("/s".to_string()),
            platform: "macos".to_string(),
            stage_note: None,
        };
        let auto = |d: &platform::BrowserDetection| {
            resolve_from_detection(d.clone(), BrowserChoice::Auto, None).expect("auto")
        };
        assert_eq!(auto(&detected), ResolvedBrowser::chromium("Brave", "/b"));
        detected.brave_path = None;
        assert_eq!(auto(&detected), ResolvedBrowser::plain_window("Arc", "/a"));
        detected.arc_path = None;
        assert_eq!(auto(&detected), ResolvedBrowser::plain_window("Safari", "/s"));
        detected.safari_path = None;
        assert!(!auto(&detected).app_mode);
        detected.platform = "windows".to_string();
        assert!(resolve_from_detection(detected, BrowserChoice::Auto, None).is_err());
    }

    #[test]
    fn rejects_invalid_port_in_url_validation() {
        assert!(validate_local_game_url(80).is_err());
        assert!(validate_local_game_url(0).is_err());
        assert_eq!(
            validate_local_game_url(4173).expect("valid"),
            "http://127.0.0.1:4173/"
        );
    }
}

```

### T:\Tideland-Launcher\src-tauri\src\changelog.rs
```
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::Path;
use url::Url;

const MAX_CHANGELOG_READ_BYTES: u64 = 512 * 1024;
const MAX_SECTIONS: usize = 8;
const MAX_ITEMS_PER_SECTION: usize = 90;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChangelogCategory {
    Added,
    Fixed,
    Changed,
    Perf,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum InlineToken {
    Text { text: String },
    Bold { text: String },
    Code { text: String },
    Link { text: String, url: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogItem {
    pub category: ChangelogCategory,
    pub tokens: Vec<InlineToken>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogSection {
    pub title: String,
    pub date: Option<String>,
    pub items: Vec<ChangelogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuredChangelog {
    pub source_label: String,
    pub sections: Vec<ChangelogSection>,
    pub truncated: bool,
}

pub fn read_dev_changelog(repo_path: &Path) -> Result<Option<StructuredChangelog>, AppError> {
    let changelog_path = repo_path.join("CHANGELOG.md");
    if !changelog_path.is_file() {
        return Ok(None);
    }
    read_changelog_file(&changelog_path, "CHANGELOG.md (dev repozitĂˇĹ™)")
}

pub fn read_changelog_file(
    changelog_path: &Path,
    source_label: &str,
) -> Result<Option<StructuredChangelog>, AppError> {
    if !changelog_path.is_file() {
        return Ok(None);
    }

    let meta = fs::metadata(changelog_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se zjistit velikost CHANGELOG.md.", err))?;
    if meta.len() > MAX_CHANGELOG_READ_BYTES {
        let content = read_bounded_utf8_safe(changelog_path, MAX_CHANGELOG_READ_BYTES as usize)?;
        return Ok(Some(parse_markdown_sections(
            content.trim_start_matches('\u{FEFF}'),
            source_label,
            true,
        )));
    }

    let bytes = fs::read(changelog_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st CHANGELOG.md.", err))?;
    let content = String::from_utf8_lossy(&bytes);
    Ok(Some(parse_markdown_sections(
        content.trim_start_matches('\u{FEFF}'),
        source_label,
        false,
    )))
}

pub fn parse_changelog_text(raw: &str, source_label: &str) -> StructuredChangelog {
    parse_markdown_sections(raw.trim_start_matches('\u{FEFF}'), source_label, false)
}

pub fn preview_release_notes(tag: &str, body: &str) -> StructuredChangelog {
    let clean = body.trim_start_matches('\u{FEFF}');
    let mut parsed = parse_markdown_sections(clean, &format!("GitHub Release {tag}"), false);
    if parsed.sections.len() == 1 && parsed.sections[0].title == "PĹ™ehled zmÄ›n" {
        parsed.sections[0].title = format!("VydĂˇnĂ­ {tag}");
    }
    parsed
}

pub(crate) fn read_bounded_utf8_safe(path: &Path, limit: usize) -> Result<String, AppError> {
    let file = fs::File::open(path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se otevĹ™Ă­t CHANGELOG.md.", err))?;
    let mut buf = Vec::with_capacity(limit.min(65_536));
    file.take(limit as u64)
        .read_to_end(&mut buf)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st zaÄŤĂˇtek CHANGELOG.md.", err))?;

    // Trim trailing partial UTF-8 sequence when truncated mid-character.
    while !buf.is_empty() && std::str::from_utf8(&buf).is_err() && buf.len() > limit.saturating_sub(4) {
        buf.pop();
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

pub fn parse_markdown_sections(
    raw: &str,
    source_label: &str,
    pre_truncated: bool,
) -> StructuredChangelog {
    let mut sections: Vec<ChangelogSection> = Vec::new();
    let mut current_section: Option<ChangelogSection> = None;
    let mut current_category = ChangelogCategory::Other;
    let mut truncated = pre_truncated;

    for raw_line in raw.lines() {
        let mut trimmed = raw_line.trim();
        if let Some(quoted) = trimmed.strip_prefix("> ") {
            trimmed = quoted.trim();
        } else if trimmed == ">" {
            continue;
        }
        if trimmed.is_empty()
            || trimmed == "---"
            || trimmed == "***"
            || trimmed == "___"
            || matches!(
                trimmed,
                "[!NOTE]" | "[!TIP]" | "[!IMPORTANT]" | "[!WARNING]" | "[!CAUTION]"
            )
        {
            continue;
        }

        if let Some(heading) = trimmed.strip_prefix("## ") {
            if let Some(sec) = current_section.take() {
                sections.push(sec);
                if sections.len() >= MAX_SECTIONS {
                    truncated = true;
                    break;
                }
            }
            let (title, date) = split_heading_and_date(heading);
            current_section = Some(ChangelogSection {
                title,
                date,
                items: Vec::new(),
            });
            current_category = ChangelogCategory::Other;
            continue;
        }

        // Handle top-level `# Heading` if file has no `##` headings yet.
        if trimmed.starts_with("# ") && current_section.is_none() && sections.is_empty() {
            continue;
        }

        let section = current_section.get_or_insert_with(|| ChangelogSection {
            title: "PĹ™ehled zmÄ›n".to_string(),
            date: None,
            items: Vec::new(),
        });

        if let Some(sub) = trimmed.strip_prefix("### ") {
            current_category = classify_category(sub);
            continue;
        }

        if section.items.len() >= MAX_ITEMS_PER_SECTION {
            truncated = true;
            continue;
        }

        if let Some(bullet) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            let category = refine_item_category(current_category, bullet);
            let tokens = tokenize_inline(bullet);
            if !tokens.is_empty() {
                section.items.push(ChangelogItem { category, tokens });
            }
        } else {
            let tokens = tokenize_inline(trimmed);
            if !tokens.is_empty() {
                section.items.push(ChangelogItem {
                    category: current_category,
                    tokens,
                });
            }
        }
    }

    if let Some(sec) = current_section.take() {
        if sections.len() < MAX_SECTIONS {
            sections.push(sec);
        } else {
            truncated = true;
        }
    }

    // Remove completely empty sections unless it's the only one
    if sections.len() > 1 {
        sections.retain(|s| !s.items.is_empty());
    }

    StructuredChangelog {
        source_label: source_label.to_string(),
        sections,
        truncated,
    }
}

fn split_heading_and_date(heading: &str) -> (String, Option<String>) {
    let clean = strip_plain(heading);
    if let Some(start) = clean.rfind('(') {
        if let Some(end_rel) = clean[start + 1..].find(')') {
            let candidate = clean[start + 1..start + 1 + end_rel].trim();
            if is_iso_date_like(candidate) {
                let date_str = candidate.to_string();
                let title = clean[..start].trim().trim_end_matches('â€”').trim().to_string();
                return (
                    if title.is_empty() { clean } else { title },
                    Some(date_str),
                );
            }
        }
    }
    (clean, None)
}

fn is_iso_date_like(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 10
        && bytes[0..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(u8::is_ascii_digit)
}

fn classify_category(sub: &str) -> ChangelogCategory {
    let lower = sub.trim().to_ascii_lowercase();
    if lower.contains("add") || lower.contains("pĹ™id") || lower.contains("nov") {
        ChangelogCategory::Added
    } else if lower.contains("fix") || lower.contains("oprav") {
        ChangelogCategory::Fixed
    } else if lower.contains("perf") || lower.contains("vĂ˝kon") || lower.contains("optimal") {
        ChangelogCategory::Perf
    } else if lower.contains("chang") || lower.contains("zmÄ›n") || lower.contains("upr") {
        ChangelogCategory::Changed
    } else {
        ChangelogCategory::Other
    }
}

fn refine_item_category(base: ChangelogCategory, text: &str) -> ChangelogCategory {
    if base == ChangelogCategory::Changed || base == ChangelogCategory::Other {
        let lower = text.to_ascii_lowercase();
        if lower.contains("draw call")
            || lower.contains("fps")
            || lower.contains("frame time")
            || lower.contains("faster")
            || lower.contains("ms ")
            || lower.contains("sooner")
        {
            return ChangelogCategory::Perf;
        }
    }
    base
}

pub(crate) fn is_allowed_tideland_github_url(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url.trim()) else {
        return false;
    };
    if parsed.scheme() != "https"
        || parsed.host_str() != Some("github.com")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return false;
    }

    let path = parsed.path();
    let matches_repo = |prefix: &str| {
        path == prefix
            || path
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with('/'))
    };

    matches_repo("/rsvora-bit/Tideland") || matches_repo("/rsvora-bit/Tideland-Launcher")
}

pub fn is_allowed_tideland_link(raw_url: &str) -> bool {
    is_allowed_tideland_github_url(raw_url)
}

pub fn tokenize_inline(input: &str) -> Vec<InlineToken> {
    let mut tokens: Vec<InlineToken> = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    let flush_text = |buf: &mut String, tokens: &mut Vec<InlineToken>| {
        if !buf.is_empty() {
            tokens.push(InlineToken::Text {
                text: std::mem::take(buf),
            });
        }
    };

    while i < chars.len() {
        // Inline code: `...`
        if chars[i] == '`' {
            if let Some(end_rel) = chars[i + 1..].iter().position(|&c| c == '`') {
                let code_text: String = chars[i + 1..i + 1 + end_rel].iter().collect();
                if !code_text.is_empty() {
                    flush_text(&mut buf, &mut tokens);
                    tokens.push(InlineToken::Code { text: code_text });
                    i = i + 1 + end_rel + 1;
                    continue;
                }
            }
        }

        // Bold: **...**
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            if let Some(end_rel) = chars[i + 2..]
                .windows(2)
                .position(|w| w[0] == '*' && w[1] == '*')
            {
                let bold_text: String = chars[i + 2..i + 2 + end_rel].iter().collect();
                if !bold_text.is_empty() {
                    flush_text(&mut buf, &mut tokens);
                    tokens.push(InlineToken::Bold { text: bold_text });
                    i = i + 2 + end_rel + 2;
                    continue;
                }
            }
        }

        // Markdown link: [label](url)
        if chars[i] == '[' {
            if let Some(close_bracket_rel) = chars[i + 1..].iter().position(|&c| c == ']') {
                let label_end = i + 1 + close_bracket_rel;
                if label_end + 1 < chars.len() && chars[label_end + 1] == '(' {
                    if let Some(close_paren_rel) =
                        chars[label_end + 2..].iter().position(|&c| c == ')')
                    {
                        let label: String = chars[i + 1..label_end].iter().collect();
                        let url_str: String =
                            chars[label_end + 2..label_end + 2 + close_paren_rel]
                                .iter()
                                .collect();
                        flush_text(&mut buf, &mut tokens);
                        if is_allowed_tideland_link(&url_str) {
                            tokens.push(InlineToken::Link {
                                text: label,
                                url: url_str.trim().to_string(),
                            });
                        } else {
                            tokens.push(InlineToken::Text { text: label });
                        }
                        i = label_end + 2 + close_paren_rel + 1;
                        continue;
                    }
                }
            }
        }

        buf.push(chars[i]);
        i += 1;
    }

    flush_text(&mut buf, &mut tokens);
    tokens
}

fn strip_plain(input: &str) -> String {
    tokenize_inline(input)
        .into_iter()
        .map(|tok| match tok {
            InlineToken::Text { text }
            | InlineToken::Bold { text }
            | InlineToken::Code { text }
            | InlineToken::Link { text, .. } => text,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_sections_categories_and_inline_tokens() {
        let md = "## v0.21.0 â€” Survival 2 (2026-12-28)\n\
            ### Added\n\
            - Added **Oil Rig** with `?world=12` and [release](https://github.com/rsvora-bit/Tideland/releases/tag/v0.20.0)\n\
            - Unsafe [link](https://evil.example.com/phish) or [js](javascript:alert(1))\n\
            ### Fixed\n\
            - Fixed terrain seam\n\
            ### Changed\n\
            - Reduced draw call count by 50% (10.3 ms faster)\n\n\
            ## v0.20.0 â€” World Overhaul (2026-12-27)\n\
            ### Added\n\
            - Trains and stations\n";

        let parsed = parse_markdown_sections(md, "CHANGELOG.md", false);
        assert_eq!(parsed.sections.len(), 2);
        assert_eq!(parsed.sections[0].title, "v0.21.0 â€” Survival 2");
        assert_eq!(parsed.sections[0].date.as_deref(), Some("2026-12-28"));

        let first_item = &parsed.sections[0].items[0];
        assert_eq!(first_item.category, ChangelogCategory::Added);
        assert!(first_item
            .tokens
            .iter()
            .any(|t| matches!(t, InlineToken::Bold { text } if text == "Oil Rig")));
        assert!(first_item
            .tokens
            .iter()
            .any(|t| matches!(t, InlineToken::Code { text } if text == "?world=12")));
        assert!(first_item.tokens.iter().any(|t| matches!(
            t,
            InlineToken::Link { text, url }
            if text == "release" && url == "https://github.com/rsvora-bit/Tideland/releases/tag/v0.20.0"
        )));

        let second_item = &parsed.sections[0].items[1];
        assert!(!second_item
            .tokens
            .iter()
            .any(|t| matches!(t, InlineToken::Link { .. })));

        assert_eq!(parsed.sections[0].items[2].category, ChangelogCategory::Fixed);
        assert_eq!(parsed.sections[0].items[3].category, ChangelogCategory::Perf);
        assert_eq!(parsed.sections[1].title, "v0.20.0 â€” World Overhaul");
    }

    #[test]
    fn validates_github_repo_links_strictly() {
        assert!(is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/Tideland"
        ));
        assert!(is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/Tideland/releases/tag/v0.20.0"
        ));
        assert!(is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/Tideland-Launcher"
        ));
        assert!(is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/Tideland-Launcher/releases/latest"
        ));

        assert!(!is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/TidelandEvil"
        ));
        assert!(!is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/TidelandEvil/releases"
        ));
        assert!(!is_allowed_tideland_github_url(
            "https://user:pass@github.com/rsvora-bit/Tideland"
        ));
        assert!(!is_allowed_tideland_github_url(
            "http://github.com/rsvora-bit/Tideland"
        ));
    }
}

```

### T:\Tideland-Launcher\src-tauri\src\config.rs
```
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub const DEFAULT_PORT: u16 = 4173;
#[allow(dead_code)]
pub const CURRENT_TERMS_VERSION: &str = "1.0";
static CONFIG_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum BrowserChoice {
    #[default]
    Auto,
    Chrome,
    Edge,
    Brave,
    Arc,
    Safari,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ProfileMode {
    #[default]
    System,
    Isolated,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum BenchmarkWindowSize {
    #[default]
    Default,
    #[serde(rename = "1280x720")]
    W1280x720,
    #[serde(rename = "1600x900")]
    W1600x900,
    #[serde(rename = "1920x1080")]
    W1920x1080,
    Maximized,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BrowserProfile {
    pub id: String,
    pub name: String,
    pub mode: ProfileMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherConfig {
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_active_source")]
    pub active_source: String,
    #[serde(default)]
    pub dev_repo_path: Option<String>,
    #[serde(default)]
    pub browser_choice: BrowserChoice,
    #[serde(default)]
    pub custom_browser_path: Option<String>,
    #[serde(default)]
    pub profile_mode: ProfileMode,
    #[serde(default)]
    pub benchmark_unbounded_fps: bool,
    #[serde(default)]
    pub benchmark_disable_vsync: bool,
    #[serde(default)]
    pub benchmark_window_size: BenchmarkWindowSize,
    #[serde(default = "default_true")]
    pub auto_stop_server_on_exit: bool,
    #[serde(default = "default_tracked_branches")]
    pub tracked_branches: Vec<String>,
    #[serde(default = "default_true")]
    pub auto_track_latest_dev: bool,
    #[serde(default)]
    pub per_channel_port: bool,
    #[serde(default)]
    pub friend_mode: bool,
    #[serde(default = "default_true")]
    pub auto_activate_updated_build: bool,
    #[serde(default = "default_true")]
    pub replace_same_commit_slot: bool,
    #[serde(default)]
    pub last_npm_ci_sec: Option<u32>,
    #[serde(default)]
    pub last_npm_build_sec: Option<u32>,
    #[serde(default = "default_browser_profiles")]
    pub browser_profiles: Vec<BrowserProfile>,
    #[serde(default)]
    pub default_profile_id: String,
    #[serde(default)]
    pub version_ports: BTreeMap<String, u16>,
    #[serde(default)]
    pub version_profiles: BTreeMap<String, String>,
    #[serde(default)]
    pub minimize_to_tray_on_close: bool,
    #[serde(default = "default_true")]
    pub notify_on_build_complete: bool,
    #[serde(default)]
    pub developer_mode: bool,
    #[serde(default)]
    pub launch_presets: Vec<LaunchPreset>,
    #[serde(default = "default_true")]
    pub auto_backup_reminder_on_switch: bool,
    #[serde(default)]
    pub disk_limit_gb: Option<u32>,
    #[serde(default)]
    pub auto_check_integrity_on_startup: bool,
    #[serde(default)]
    pub auto_clean_debug_target: bool,
    #[serde(default = "default_true")]
    pub keep_only_latest_per_branch: bool,
    /// Set once the user has seen the list of old builds and agreed to delete them.
    #[serde(default)]
    pub branch_cleanup_confirmed: bool,
    #[serde(default)]
    pub first_run_completed: bool,
    #[serde(default)]
    pub terms_accepted_version: Option<String>,
    #[serde(default)]
    pub custom_data_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LaunchPreset {
    pub id: String,
    pub name: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_profile_id")]
    pub profile_id: String,
    #[serde(default)]
    pub benchmark_unbounded_fps: bool,
    #[serde(default)]
    pub benchmark_disable_vsync: bool,
    #[serde(default)]
    pub benchmark_window_size: BenchmarkWindowSize,
    #[serde(default)]
    pub friend_mode: bool,
    #[serde(default)]
    pub developer_mode: bool,
}

#[derive(Debug, Clone)]
pub struct ConfigLoadResult {
    pub config: LauncherConfig,
    pub warning: Option<String>,
}

fn default_port() -> u16 {
    DEFAULT_PORT
}

fn default_profile_id() -> String {
    "system".to_string()
}

fn default_active_source() -> String {
    "dev".to_string()
}

fn default_true() -> bool {
    true
}

fn default_tracked_branches() -> Vec<String> {
    vec!["main".to_string()]
}

fn default_browser_profiles() -> Vec<BrowserProfile> {
    vec![
        BrowserProfile {
            id: "system".to_string(),
            name: "SystĂ©movĂ˝".to_string(),
            mode: ProfileMode::System,
        },
        BrowserProfile {
            id: "isolated".to_string(),
            name: "IzolovanĂ˝".to_string(),
            mode: ProfileMode::Isolated,
        },
    ]
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            active_source: default_active_source(),
            dev_repo_path: None,
            browser_choice: BrowserChoice::Auto,
            custom_browser_path: None,
            profile_mode: ProfileMode::System,
            benchmark_unbounded_fps: false,
            benchmark_disable_vsync: false,
            benchmark_window_size: BenchmarkWindowSize::Default,
            auto_stop_server_on_exit: true,
            tracked_branches: default_tracked_branches(),
            auto_track_latest_dev: true,
            per_channel_port: false,
            friend_mode: false,
            auto_activate_updated_build: true,
            replace_same_commit_slot: true,
            last_npm_ci_sec: None,
            last_npm_build_sec: None,
            browser_profiles: default_browser_profiles(),
            default_profile_id: "system".to_string(),
            version_ports: BTreeMap::new(),
            version_profiles: BTreeMap::new(),
            minimize_to_tray_on_close: false,
            notify_on_build_complete: true,
            developer_mode: false,
            launch_presets: Vec::new(),
            auto_backup_reminder_on_switch: true,
            disk_limit_gb: None,
            auto_check_integrity_on_startup: false,
            auto_clean_debug_target: false,
            keep_only_latest_per_branch: true,
            branch_cleanup_confirmed: false,
            first_run_completed: false,
            terms_accepted_version: None,
            custom_data_dir: None,
        }
    }
}

pub fn validate_custom_data_dir(raw: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid_input(
            "Cesta k datovĂ© sloĹľce nesmĂ­ bĂ˝t prĂˇzdnĂˇ.",
            "empty custom_data_dir",
        ));
    }
    let path = std::path::PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(AppError::invalid_input(
            "Cesta k datovĂ© sloĹľce musĂ­ bĂ˝t absolutnĂ­.",
            trimmed.to_string(),
        ));
    }
    let norm = trimmed.replace('/', "\\").to_ascii_lowercase();
    let trimmed_norm = norm.trim_end_matches('\\');
    if trimmed_norm.len() <= 2 && trimmed_norm.ends_with(':') {
        return Err(AppError::invalid_input(
            "DatovĂˇ sloĹľka nesmĂ­ ukazovat na koĹ™en disku.",
            trimmed.to_string(),
        ));
    }
    for forbidden in ["\\windows", "\\system32", "\\program files", "\\program files (x86)"] {
        if trimmed_norm.ends_with(forbidden) || trimmed_norm.contains(&format!("{forbidden}\\")) {
            return Err(AppError::invalid_input(
                "DatovĂˇ sloĹľka nesmĂ­ ukazovat do systĂ©movĂ©ho adresĂˇĹ™e Windows.",
                trimmed.to_string(),
            ));
        }
    }
    #[cfg(unix)]
    if is_forbidden_unix_data_dir(&path) {
        return Err(AppError::invalid_input(
            "DatovĂˇ sloĹľka nesmĂ­ ukazovat na koĹ™en disku ani do systĂ©movĂ©ho adresĂˇĹ™e.",
            trimmed.to_string(),
        ));
    }
    fs::create_dir_all(&path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it datovou sloĹľku.", err))?;
    let probe = path.join(format!(".tideland-write-test-{}.tmp", std::process::id()));
    fs::write(&probe, b"ok")
        .map_err(|err| AppError::io("Do vybranĂ© datovĂ© sloĹľky nelze zapisovat.", err))?;
    let _ = fs::remove_file(&probe);
    Ok(path)
}

/// Rejects system locations, including ones reached through `..` or a symlinked parent.
#[cfg(unix)]
fn is_forbidden_unix_data_dir(path: &Path) -> bool {
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return true;
    }
    let resolved = path.ancestors().find_map(|ancestor| {
        let real = fs::canonicalize(ancestor).ok()?;
        let rest = path.strip_prefix(ancestor).ok()?;
        Some(real.join(rest))
    });
    is_unix_system_location(path) || resolved.is_some_and(|p| is_unix_system_location(&p))
}

#[cfg(unix)]
fn is_unix_system_location(path: &Path) -> bool {
    const ROOTS_ONLY: [&str; 9] = [
        "users", "home", "volumes", "private", "private/var", "private/tmp", "var", "tmp", "opt",
    ];
    const WHOLE_TREES: [&str; 9] = [
        "system", "library", "applications", "usr", "bin", "sbin", "etc", "private/etc", "dev",
    ];
    // APFS is case-insensitive by default.
    let parts: Vec<String> = path
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect();
    let joined = parts.join("/");
    joined.is_empty()
        || ROOTS_ONLY.contains(&joined.as_str())
        || (parts.len() == 2 && parts[0] == "volumes")
        || WHOLE_TREES
            .iter()
            .any(|tree| joined == *tree || joined.starts_with(&format!("{tree}/")))
}

pub fn is_safe_branch_name(branch: &str) -> bool {
    if branch.is_empty() || branch.len() > 128 {
        return false;
    }
    if branch.starts_with('-')
        || branch.starts_with('/')
        || branch.starts_with('.')
        || branch.ends_with('/')
        || branch.ends_with('.')
        || branch.ends_with(".lock")
    {
        return false;
    }
    if branch.contains("..")
        || branch.contains("//")
        || branch.contains("@{")
        || branch.contains('\\')
        || branch.contains(':')
        || branch.contains('\0')
    {
        return false;
    }
    branch
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-'))
}

pub fn is_safe_identifier(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn validate_config(config: &LauncherConfig) -> Result<(), AppError> {
    if config.port < 1024 {
        return Err(AppError::invalid_input(
            "Port musĂ­ bĂ˝t v rozsahu 1024 aĹľ 65535.",
            format!("Invalid port {}", config.port),
        ));
    }

    if config.per_channel_port && config.port == u16::MAX {
        return Err(AppError::invalid_input(
            "Pro oddÄ›lenĂ˝ port kanĂˇlĹŻ musĂ­ bĂ˝t zĂˇkladnĂ­ port menĹˇĂ­ neĹľ 65535.",
            format!("perChannelPort with port={}", config.port),
        ));
    }

    if config.active_source != "dev" {
        let Some(version_id) = config.active_source.strip_prefix("version:") else {
            return Err(AppError::invalid_input(
                "NeplatnĂ˝ aktivnĂ­ zdroj buildu.",
                format!("activeSource={}", config.active_source),
            ));
        };
        if !is_safe_identifier(version_id) {
            return Err(AppError::invalid_input(
                "IdentifikĂˇtor vybranĂ© verze obsahuje nepovolenĂ© znaky.",
                format!("activeSource={}", config.active_source),
            ));
        }
    }

    if let Some(custom_path) = &config.custom_browser_path {
        if custom_path.trim().is_empty() {
            return Err(AppError::invalid_input(
                "Cesta k vlastnĂ­mu prohlĂ­ĹľeÄŤi nesmĂ­ bĂ˝t prĂˇzdnĂˇ.",
                "customBrowserPath is blank",
            ));
        }
    }

    for branch in &config.tracked_branches {
        if !is_safe_branch_name(branch) {
            return Err(AppError::invalid_input(
                format!("NĂˇzev sledovanĂ© vÄ›tve '{branch}' obsahuje nepovolenĂ© znaky."),
                format!("Invalid tracked branch: {branch}"),
            ));
        }
    }

    for (ver_id, port) in &config.version_ports {
        if !is_safe_identifier(ver_id) || *port < 1024 {
            return Err(AppError::invalid_input(
                format!("NeplatnĂ˝ port ({port}) pro verzi '{ver_id}'."),
                format!("versionPorts[{ver_id}]={port}"),
            ));
        }
    }

    for (ver_id, prof_id) in &config.version_profiles {
        if !is_safe_identifier(ver_id) || !is_safe_identifier(prof_id) {
            return Err(AppError::invalid_input(
                format!("NeplatnĂˇ vazba profilu '{prof_id}' pro verzi '{ver_id}'."),
                format!("versionProfiles[{ver_id}]={prof_id}"),
            ));
        }
    }

    Ok(())
}

impl LauncherConfig {
    /// Old builds may be overwritten or deleted only after the user agreed once.
    pub fn may_remove_old_builds(&self) -> bool {
        self.keep_only_latest_per_branch && self.branch_cleanup_confirmed
    }
}

pub fn effective_port_for_source(
    config: &LauncherConfig,
    is_dev_or_dev_branch: bool,
) -> u16 {
    if config.per_channel_port && is_dev_or_dev_branch && config.port < u16::MAX {
        config.port + 1
    } else {
        config.port
    }
}

pub fn load_config_from_path(path: &Path) -> ConfigLoadResult {
    if !path.exists() {
        return ConfigLoadResult {
            config: LauncherConfig::default(),
            warning: None,
        };
    }

    let raw = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            return ConfigLoadResult {
                config: LauncherConfig::default(),
                warning: Some(format!(
                    "Konfiguraci {} se nepodaĹ™ilo pĹ™eÄŤĂ­st ({err}). PouĹľity vĂ˝chozĂ­ hodnoty.",
                    path.display()
                )),
            };
        }
    };

    let clean_raw = raw.trim_start_matches('\u{FEFF}');
    match serde_json::from_str::<LauncherConfig>(clean_raw) {
        Ok(mut cfg) => {
            let mut fixes: Vec<String> = Vec::new();
            let fallback = LauncherConfig::default();

            if cfg.port < 1024 {
                fixes.push(format!(
                    "neplatnĂ˝ port {} nahrazen vĂ˝chozĂ­m {}",
                    cfg.port, fallback.port
                ));
                cfg.port = fallback.port;
            }

            if cfg.per_channel_port && cfg.port == u16::MAX {
                cfg.per_channel_port = false;
                fixes.push("oddÄ›lenĂ˝ port kanĂˇlĹŻ vypnut kvĹŻli portu 65535".to_string());
            }

            if cfg.active_source != "dev"
                && cfg
                    .active_source
                    .strip_prefix("version:")
                    .map(is_safe_identifier)
                    != Some(true)
            {
                fixes.push(format!(
                    "neplatnĂ˝ aktivnĂ­ zdroj '{}' nahrazen vĂ˝chozĂ­m",
                    cfg.active_source
                ));
                cfg.active_source = fallback.active_source;
            }

            if let Some(custom) = &cfg.custom_browser_path {
                if custom.trim().is_empty() {
                    cfg.custom_browser_path = None;
                    fixes.push(
                        "prĂˇzdnĂˇ cesta k vlastnĂ­mu prohlĂ­ĹľeÄŤi (customBrowserPath) byla vymazĂˇna"
                            .to_string(),
                    );
                }
            }

            let valid_branches: Vec<String> = cfg
                .tracked_branches
                .iter()
                .filter(|b| is_safe_branch_name(b))
                .cloned()
                .collect();
            if valid_branches.len() != cfg.tracked_branches.len() {
                cfg.tracked_branches = if valid_branches.is_empty() {
                    fallback.tracked_branches
                } else {
                    valid_branches
                };
                fixes.push("neplatnĂ© nĂˇzvy sledovanĂ˝ch vÄ›tvĂ­ byly odstranÄ›ny".to_string());
            }

            if cfg.browser_profiles.is_empty() {
                cfg.browser_profiles = default_browser_profiles();
            } else {
                cfg.browser_profiles.retain(|p| is_safe_identifier(&p.id) && !p.name.trim().is_empty());
                if cfg.browser_profiles.is_empty() {
                    cfg.browser_profiles = default_browser_profiles();
                }
            }

            if cfg.default_profile_id.trim().is_empty()
                || !cfg.browser_profiles.iter().any(|p| p.id == cfg.default_profile_id)
            {
                cfg.default_profile_id = match cfg.profile_mode {
                    ProfileMode::System => "system".to_string(),
                    ProfileMode::Isolated => "isolated".to_string(),
                };
            }

            let bad_ports: Vec<String> = cfg
                .version_ports
                .iter()
                .filter(|(k, v)| !is_safe_identifier(k) || **v < 1024)
                .map(|(k, _)| k.clone())
                .collect();
            if !bad_ports.is_empty() {
                for k in bad_ports {
                    cfg.version_ports.remove(&k);
                }
                fixes.push("neplatnĂ© porty jednotlivĂ˝ch verzĂ­ byly odstranÄ›ny".to_string());
            }

            let bad_profiles: Vec<String> = cfg
                .version_profiles
                .iter()
                .filter(|(k, v)| !is_safe_identifier(k) || !is_safe_identifier(v))
                .map(|(k, _)| k.clone())
                .collect();
            if !bad_profiles.is_empty() {
                for k in bad_profiles {
                    cfg.version_profiles.remove(&k);
                }
                fixes.push("neplatnĂ© vazby profilĹŻ verzĂ­ byly odstranÄ›ny".to_string());
            }

            let warning = if fixes.is_empty() {
                None
            } else {
                Some(format!(
                    "Konfigurace obsahovala neplatnĂ© hodnoty a byla bezpeÄŤnÄ› opravena: {}.",
                    fixes.join("; ")
                ))
            };

            ConfigLoadResult {
                config: cfg,
                warning,
            }
        }
        Err(err) => ConfigLoadResult {
            config: LauncherConfig::default(),
            warning: Some(format!(
                "Soubor config.json je poĹˇkozenĂ˝ ({err}). PouĹľity vĂ˝chozĂ­ hodnoty bez pĂˇdu aplikace."
            )),
        },
    }
}

pub fn save_config_atomic(path: &Path, config: &LauncherConfig) -> Result<(), AppError> {
    validate_config(config)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            AppError::io("NepodaĹ™ilo se vytvoĹ™it datovou sloĹľku pro konfiguraci.", err)
        })?;
    }

    let json = serde_json::to_string_pretty(config)
        .map_err(|err| AppError::io("NepodaĹ™ilo se serializovat konfiguraci do JSON.", err))?;

    let seq = CONFIG_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => format!("{name}.tmp.{}.{seq}", std::process::id()),
        None => format!("config.json.tmp.{}.{seq}", std::process::id()),
    };
    let tmp_path = path.with_file_name(tmp_name);

    {
        let mut file = fs::File::create(&tmp_path).map_err(|err| {
            AppError::io("NepodaĹ™ilo se vytvoĹ™it doÄŤasnĂ˝ konfiguraÄŤnĂ­ soubor.", err)
        })?;
        file.write_all(json.as_bytes()).map_err(|err| {
            AppError::io("NepodaĹ™ilo se zapsat data konfigurace.", err)
        })?;
        file.sync_all().map_err(|err| {
            AppError::io("NepodaĹ™ilo se synchronizovat zĂˇpis konfigurace na disk.", err)
        })?;
    }

    fs::rename(&tmp_path, path).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        AppError::io("NepodaĹ™ilo se atomicky uloĹľit config.json.", err)
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn missing_config_returns_defaults_without_warning() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        let res = load_config_from_path(&cfg_path);
        assert!(res.warning.is_none());
        assert_eq!(res.config, LauncherConfig::default());
        assert_eq!(res.config.port, 4173);
        assert_eq!(res.config.tracked_branches, vec!["main".to_string()]);
    }

    #[test]
    fn legacy_v010_config_deserializes_with_new_defaults() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        fs::write(
            &cfg_path,
            r#"{
              "port": 4173,
              "activeSource": "dev",
              "devRepoPath": "T:\\Tideland",
              "browserChoice": "auto",
              "customBrowserPath": null,
              "profileMode": "system",
              "benchmarkUnboundedFps": false,
              "autoStopServerOnExit": true
            }"#,
        )
        .expect("write");

        let res = load_config_from_path(&cfg_path);
        assert!(res.warning.is_none());
        assert_eq!(res.config.tracked_branches, vec!["main".to_string()]);
        assert!(res.config.auto_track_latest_dev);
        assert!(!res.config.per_channel_port);
        assert!(!res.config.benchmark_disable_vsync);
        assert_eq!(res.config.benchmark_window_size, BenchmarkWindowSize::Default);
        assert!(!res.config.friend_mode);
        assert!(res.config.keep_only_latest_per_branch);
        assert!(!res.config.may_remove_old_builds(), "an upgrade must ask first");
    }

    #[test]
    fn corrupted_json_falls_back_to_defaults_with_warning() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        fs::write(&cfg_path, "{ broken json !!!").expect("write");

        let res = load_config_from_path(&cfg_path);
        assert!(res.warning.is_some());
        assert_eq!(res.config, LauncherConfig::default());
    }

    #[test]
    fn atomic_save_and_reload_preserves_settings() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("nested").join("config.json");
        let cfg = LauncherConfig {
            port: 5174,
            active_source: "version:v0-19-0".to_string(),
            dev_repo_path: Some("T:\\Tideland-v021-playtest".to_string()),
            browser_choice: BrowserChoice::Chrome,
            custom_browser_path: None,
            profile_mode: ProfileMode::Isolated,
            benchmark_unbounded_fps: true,
            benchmark_disable_vsync: true,
            benchmark_window_size: BenchmarkWindowSize::W1920x1080,
            auto_stop_server_on_exit: false,
            tracked_branches: vec!["main".to_string(), "dev/v0.21.0-survival-2".to_string()],
            auto_track_latest_dev: false,
            per_channel_port: true,
            friend_mode: true,
            auto_activate_updated_build: false,
            replace_same_commit_slot: true,
            last_npm_ci_sec: Some(18),
            last_npm_build_sec: Some(12),
            browser_profiles: default_browser_profiles(),
            default_profile_id: "isolated".to_string(),
            version_ports: BTreeMap::new(),
            version_profiles: BTreeMap::new(),
            minimize_to_tray_on_close: false,
            notify_on_build_complete: true,
            developer_mode: false,
            launch_presets: Vec::new(),
            auto_backup_reminder_on_switch: true,
            disk_limit_gb: None,
            auto_check_integrity_on_startup: false,
            auto_clean_debug_target: false,
            keep_only_latest_per_branch: true,
            branch_cleanup_confirmed: false,
            first_run_completed: false,
            terms_accepted_version: None,
            custom_data_dir: None,
        };

        save_config_atomic(&cfg_path, &cfg).expect("save");
        let loaded = load_config_from_path(&cfg_path);
        assert!(loaded.warning.is_none());
        assert_eq!(loaded.config, cfg);
        assert_eq!(effective_port_for_source(&cfg, true), 5175);
        assert_eq!(effective_port_for_source(&cfg, false), 5174);
    }

    #[test]
    fn loads_config_with_utf8_bom_cleanly() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        let bom_json = "\u{FEFF}{\"port\":5174,\"activeSource\":\"dev\"}";
        fs::write(&cfg_path, bom_json).expect("write");

        let res = load_config_from_path(&cfg_path);
        assert!(res.warning.is_none());
        assert_eq!(res.config.port, 5174);
    }

    #[test]
    fn repairs_blank_custom_browser_path_with_accurate_warning() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        fs::write(
            &cfg_path,
            r#"{"port":4173,"activeSource":"dev","customBrowserPath":"   "}"#,
        )
        .expect("write");

        let res = load_config_from_path(&cfg_path);
        assert_eq!(res.config.custom_browser_path, None);
        assert_eq!(res.config.port, 4173);
        let warn = res.warning.expect("warning expected");
        assert!(warn.contains("customBrowserPath"));
        assert!(!warn.contains("port="));
    }

    #[test]
    fn launch_presets_and_v031_backward_compat() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        let v031_json = r#"{"port":4173,"activeSource":"dev","developerMode":true}"#;
        fs::write(&cfg_path, v031_json).expect("write");
        let loaded = load_config_from_path(&cfg_path);
        assert!(loaded.warning.is_none());
        assert!(loaded.config.launch_presets.is_empty());
        assert!(loaded.config.auto_backup_reminder_on_switch);
        assert_eq!(loaded.config.disk_limit_gb, None);

        let mut cfg = loaded.config;
        cfg.launch_presets.push(LaunchPreset {
            id: "p1".to_string(),
            name: "RTX Benchmark".to_string(),
            port: 4175,
            profile_id: "isolated".to_string(),
            benchmark_unbounded_fps: true,
            benchmark_disable_vsync: true,
            benchmark_window_size: BenchmarkWindowSize::W1920x1080,
            friend_mode: false,
            developer_mode: true,
        });
        cfg.disk_limit_gb = Some(10);
        save_config_atomic(&cfg_path, &cfg).expect("save");
        let reloaded = load_config_from_path(&cfg_path);
        assert_eq!(reloaded.config.launch_presets.len(), 1);
        assert_eq!(reloaded.config.launch_presets[0].name, "RTX Benchmark");
        assert_eq!(reloaded.config.disk_limit_gb, Some(10));
    }

    #[test]
    fn first_run_wizard_migration_and_custom_data_dir_validation() {
        let dir = tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.json");
        let legacy_json = r#"{"port":4173,"activeSource":"dev"}"#;
        fs::write(&cfg_path, legacy_json).expect("write");
        let loaded = load_config_from_path(&cfg_path);
        assert!(!loaded.config.first_run_completed);
        assert_eq!(loaded.config.terms_accepted_version, None);

        assert!(validate_custom_data_dir("C:\\").is_err());
        assert!(validate_custom_data_dir("C:\\Windows\\System32").is_err());
        let valid_dir = dir.path().join("custom-data");
        assert!(validate_custom_data_dir(&valid_dir.to_string_lossy()).is_ok());

        let mut cfg = loaded.config;
        cfg.first_run_completed = true;
        cfg.terms_accepted_version = Some(CURRENT_TERMS_VERSION.to_string());
        cfg.custom_data_dir = Some(valid_dir.to_string_lossy().to_string());
        save_config_atomic(&cfg_path, &cfg).expect("save");
        let reloaded = load_config_from_path(&cfg_path);
        assert!(reloaded.config.first_run_completed);
        assert_eq!(
            reloaded.config.terms_accepted_version.as_deref(),
            Some(CURRENT_TERMS_VERSION)
        );
    }

    #[cfg(unix)]
    #[test]
    fn unix_data_dir_rejects_system_locations_and_accepts_user_folders() {
        for bad in [
            "/", "/System", "/system/Library", "/Library", "/Library/Foo", "/Users", "/Users/",
            "/Users/roman/../../System", "/Applications/X", "/usr/local/x", "/Volumes/USB", "relative",
        ] {
            assert!(validate_custom_data_dir(bad).is_err(), "{bad} must be rejected");
        }
        assert!(!is_unix_system_location(Path::new("/Users/roman/Library/Application Support/X")));
        assert!(!is_unix_system_location(Path::new("/Volumes/USB/Tideland")));

        let dir = tempdir().expect("tempdir");
        let good = dir.path().join("Data Tideland");
        assert_eq!(validate_custom_data_dir(&good.to_string_lossy()).expect("valid"), good);

        let link = dir.path().join("link");
        std::os::unix::fs::symlink("/usr", &link).expect("symlink");
        assert!(validate_custom_data_dir(&link.join("tideland").to_string_lossy()).is_err());
    }

    #[test]
    fn old_and_new_browser_choices_deserialize() {
        for (raw, expected) in [
            ("{}", BrowserChoice::Auto),
            (r#"{"browserChoice":"edge"}"#, BrowserChoice::Edge),
            (r#"{"browserChoice":"safari"}"#, BrowserChoice::Safari),
        ] {
            let cfg: LauncherConfig = serde_json::from_str(raw).expect("config");
            assert_eq!(cfg.browser_choice, expected);
        }
    }
}

```

### T:\Tideland-Launcher\src-tauri\src\dev_mode.rs
```
use crate::error::AppError;
use crate::platform;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command as TokioCommand;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevRepoStatus {
    pub configured: bool,
    pub valid: bool,
    pub repo_path: Option<String>,
    pub package_name: Option<String>,
    pub package_version: Option<String>,
    pub git_branch: Option<String>,
    pub git_commit: Option<String>,
    pub has_uncommitted_changes: bool,
    pub changed_files_count: usize,
    pub dist_ready: bool,
    pub dist_modified_at: Option<String>,
    pub validation_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildStatusEvent {
    pub running: bool,
    pub success: Option<bool>,
    pub cancelled: bool,
    pub exit_code: Option<i32>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_steps: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_total_sec: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_version_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_version_name: Option<String>,
}

impl BuildStatusEvent {
    pub fn simple(
        running: bool,
        success: Option<bool>,
        cancelled: bool,
        exit_code: Option<i32>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            running,
            success,
            cancelled,
            exit_code,
            message: message.into(),
            step: None,
            total_steps: None,
            phase: None,
            started_at_ms: None,
            estimated_total_sec: None,
            installed_version_id: None,
            installed_version_name: None,
            percent: None,
        }
    }
}

pub struct ActiveBuildHandle {
    pub pid: Option<u32>,
    pub cancelled: Arc<AtomicBool>,
}

pub fn validate_dev_repo_dir(path: &Path) -> Result<(), AppError> {
    if !path.is_dir() {
        return Err(AppError::not_found(
            "VybranĂˇ sloĹľka dev repozitĂˇĹ™e neexistuje.",
            path.display().to_string(),
        ));
    }
    if !path.join("package.json").is_file() {
        return Err(AppError::invalid_input(
            "Ve vybranĂ© sloĹľce chybĂ­ soubor package.json (nejde o repozitĂˇĹ™ Tideland).",
            path.display().to_string(),
        ));
    }
    if !path.join("vite.config.ts").is_file() {
        return Err(AppError::invalid_input(
            "Ve vybranĂ© sloĹľce chybĂ­ soubor vite.config.ts.",
            path.display().to_string(),
        ));
    }
    Ok(())
}

pub fn inspect_dev_repo(repo_path: Option<&str>) -> DevRepoStatus {
    let Some(raw_path) = repo_path.map(str::trim).filter(|s| !s.is_empty()) else {
        return DevRepoStatus {
            configured: false,
            valid: false,
            repo_path: None,
            package_name: None,
            package_version: None,
            git_branch: None,
            git_commit: None,
            has_uncommitted_changes: false,
            changed_files_count: 0,
            dist_ready: false,
            dist_modified_at: None,
            validation_error: None,
        };
    };

    let path = PathBuf::from(raw_path);
    if let Err(err) = validate_dev_repo_dir(&path) {
        return DevRepoStatus {
            configured: true,
            valid: false,
            repo_path: Some(raw_path.to_string()),
            package_name: None,
            package_version: None,
            git_branch: None,
            git_commit: None,
            has_uncommitted_changes: false,
            changed_files_count: 0,
            dist_ready: false,
            dist_modified_at: None,
            validation_error: Some(err.message),
        };
    }

    let (package_name, package_version) = read_package_metadata(&path.join("package.json"));
    let git_branch = run_git_read(&path, &["rev-parse", "--abbrev-ref", "HEAD"]);
    let git_commit = run_git_read(&path, &["rev-parse", "--short", "HEAD"]);
    let status_lines = run_git_read(&path, &["status", "--short"])
        .map(|s| {
            s.lines()
                .filter(|line| !line.trim().is_empty())
                .count()
        })
        .unwrap_or(0);

    let dist_index = path.join("dist").join("index.html");
    let dist_ready = dist_index.is_file();
    let dist_modified_at = if dist_ready {
        fs::metadata(&dist_index)
            .ok()
            .and_then(|m| m.modified().ok())
            .map(|st| {
                let dt: DateTime<Local> = DateTime::from(st);
                dt.format("%Y-%m-%d %H:%M:%S").to_string()
            })
    } else {
        None
    };

    DevRepoStatus {
        configured: true,
        valid: true,
        repo_path: Some(path.to_string_lossy().to_string()),
        package_name,
        package_version,
        git_branch,
        git_commit,
        has_uncommitted_changes: status_lines > 0,
        changed_files_count: status_lines,
        dist_ready,
        dist_modified_at,
        validation_error: None,
    }
}

fn read_package_metadata(pkg_path: &Path) -> (Option<String>, Option<String>) {
    let Ok(raw) = fs::read_to_string(pkg_path) else {
        return (None, None);
    };
    let clean_raw = raw.trim_start_matches('\u{FEFF}');
    let Ok(json) = serde_json::from_str::<Value>(clean_raw) else {
        return (None, None);
    };
    let name = json
        .get("name")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let version = json
        .get("version")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    (name, version)
}

fn run_git_read(repo_path: &Path, args: &[&str]) -> Option<String> {
    if !platform::git_ready() {
        return None;
    }
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo_path).args(args).stdin(Stdio::null());
    platform::configure_git_std_command(&mut cmd);
    let output = platform::output_guarded(&mut cmd).ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

pub async fn stream_pipe_lossy<R: AsyncRead + Unpin>(
    reader: R,
    level: &'static str,
    sink: Arc<dyn Fn(&str, &str) + Send + Sync>,
) {
    let mut buf_reader = BufReader::new(reader);
    let mut buf = Vec::with_capacity(512);
    while let Ok(n) = buf_reader.read_until(b'\n', &mut buf).await {
        if n == 0 {
            break;
        }
        while buf.last().copied().is_some_and(|b| b == b'\n' || b == b'\r') {
            buf.pop();
        }
        let line = String::from_utf8_lossy(&buf);
        sink(level, line.as_ref());
        buf.clear();
    }
}

pub async fn start_dev_build(
    app: AppHandle,
    repo_path: PathBuf,
    active_build: Arc<Mutex<Option<ActiveBuildHandle>>>,
    log_sink: Arc<dyn Fn(&str, &str) + Send + Sync>,
) -> Result<(), AppError> {
    validate_dev_repo_dir(&repo_path)?;
    let npm_cmd = platform::npm_executable()?;

    let mut guard = active_build.lock().await;
    if guard.is_some() {
        return Err(AppError::conflict(
            "Build dev repozitĂˇĹ™e jiĹľ bÄ›ĹľĂ­.",
            "active_build is occupied",
        ));
    }

    let mut cmd = TokioCommand::new(npm_cmd);
    cmd.args(["run", "build"])
        .current_dir(&repo_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    platform::configure_hidden_tokio_command(&mut cmd);

    let mut child = platform::spawn_tokio_guarded(&mut cmd).map_err(|err| {
        AppError::io(
            format!("NepodaĹ™ilo se spustit `{npm_cmd} run build`. Zkontrolujte instalaci Node.js."),
            err,
        )
    })?;

    let pid = child.id();
    let cancelled_flag = Arc::new(AtomicBool::new(false));
    *guard = Some(ActiveBuildHandle {
        pid,
        cancelled: cancelled_flag.clone(),
    });
    drop(guard);

    let started_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    let _ = app.emit(
        "build-status",
        BuildStatusEvent {
            running: true,
            success: None,
            cancelled: false,
            exit_code: None,
            message: "1/1 Sestavuji lokĂˇlnĂ­ dev build (`npm run build`)â€¦".to_string(),
            step: Some(1),
            total_steps: Some(1),
            phase: Some("build".to_string()),
            percent: None,
            started_at_ms: Some(started_ms),
            estimated_total_sec: None,
            installed_version_id: None,
            installed_version_name: None,
        },
    );
    log_sink("info", &format!("SpuĹˇtÄ›n dev build v {}", repo_path.display()));

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let sink_out = log_sink.clone();
    let stdout_task = tokio::spawn(async move {
        if let Some(out) = stdout {
            stream_pipe_lossy(out, "build", sink_out).await;
        }
    });

    let sink_err = log_sink.clone();
    let stderr_task = tokio::spawn(async move {
        if let Some(err) = stderr {
            stream_pipe_lossy(err, "warn", sink_err).await;
        }
    });

    tokio::spawn(async move {
        let status_res = child.wait().await;
        let _ = stdout_task.await;
        let _ = stderr_task.await;

        {
            let mut guard = active_build.lock().await;
            *guard = None;
        }

        let was_cancelled = cancelled_flag.load(Ordering::SeqCst);
        match status_res {
            Ok(status) => {
                let code = status.code();
                let success = status.success() && !was_cancelled;
                let message = if was_cancelled {
                    "SestavenĂ­ bylo zruĹˇeno uĹľivatelem.".to_string()
                } else if success {
                    "Dev build byl ĂşspÄ›ĹˇnÄ› sestaven (dist/ je pĹ™ipraveno).".to_string()
                } else {
                    format!(
                        "SestavenĂ­ selhalo (nĂˇvratovĂ˝ kĂłd {}). Zkontrolujte panel logĹŻ.",
                        code.unwrap_or(-1)
                    )
                };

                log_sink(if success { "info" } else { "error" }, &message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent::simple(false, Some(success), was_cancelled, code, message),
                );
            }
            Err(err) => {
                let message = format!("ÄŚekĂˇnĂ­ na dokonÄŤenĂ­ buildu selhalo: {err}");
                log_sink("error", &message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent::simple(false, Some(false), was_cancelled, None, message),
                );
            }
        }
    });

    Ok(())
}

pub async fn cancel_dev_build(
    active_build: &Arc<Mutex<Option<ActiveBuildHandle>>>,
) -> Result<(), AppError> {
    let guard = active_build.lock().await;
    let Some(handle) = guard.as_ref() else {
        return Err(AppError::not_found(
            "MomentĂˇlnÄ› nebÄ›ĹľĂ­ ĹľĂˇdnĂ˝ build ke zruĹˇenĂ­.",
            "active_build is None",
        ));
    };
    handle.cancelled.store(true, Ordering::SeqCst);
    if let Some(pid) = handle.pid {
        platform::kill_process_tree(pid)?;
    }
    Ok(())
}

```

### T:\Tideland-Launcher\src-tauri\src\error.rs
```
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
    pub detail: String,
}

impl AppError {
    pub fn new(
        code: impl Into<String>,
        message: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            detail: detail.into(),
        }
    }

    pub fn io(message: impl Into<String>, err: impl fmt::Display) -> Self {
        Self::new("IO_ERROR", message, err.to_string())
    }

    pub fn invalid_input(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new("INVALID_INPUT", message, detail)
    }

    pub fn not_found(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new("NOT_FOUND", message, detail)
    }

    pub fn conflict(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new("CONFLICT", message, detail)
    }

    pub fn network(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new("NETWORK_ERROR", message, detail)
    }

    pub fn zip_slip(detail: impl Into<String>) -> Self {
        Self::new(
            "ZIP_SLIP",
            "Archiv obsahuje nepovolenou cestu mimo cĂ­lovou sloĹľku a byl odmĂ­tnut.",
            detail,
        )
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {} ({})", self.code, self.message, self.detail)
    }
}

impl std::error::Error for AppError {}

```

### T:\Tideland-Launcher\src-tauri\src\lib.rs
```
mod backups;
mod benchmarks;
mod branches;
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
use branches::{
    check_updates, list_remote_branches, start_branch_snapshot_build, start_tag_snapshot_build,
    BranchBuildContext, RemoteBranchInfo, UpdateCaches, UpdateCheckResult,
};
use browser::{launch_browser_app_with_tracker, BrowserLaunchResult, BrowserTracker};
use changelog::{
    is_allowed_tideland_github_url, parse_changelog_text, preview_release_notes, read_dev_changelog,
    StructuredChangelog,
};
use config::{
    effective_port_for_source, load_config_from_path, save_config_atomic, LauncherConfig,
};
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
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, RunEvent, State,
};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;
use tokio::sync::{Mutex as AsyncMutex, RwLock as AsyncRwLock};
use versions::{
    build_storage_usage_stats, check_free_disk_space_for_build,
    cleanup_obsolete_branch_versions, cleanup_unpinned_versions,
    compute_detailed_storage_sizes, create_baseline_manifest, delete_installed_version,
    download_github_release_asset, fetch_github_releases, import_zip_build,
    list_installed_versions, preview_obsolete_branch_versions, record_version_play_start, record_version_playtime,
    replace_version_dist_preserving_meta, set_version_pinned, update_version_meta,
    verify_version_integrity, CleanupSummary, DetailedStorageSizes, GithubReleaseInfo,
    InstalledVersion, IntegrityReport, StorageUsageStats, VersionSource,
};

const MAX_LOG_ENTRIES: usize = 500;
const MAX_BACKDROP_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LauncherUpdaterInfo {
    latest_tag: String,
    html_url: String,
    update_available: bool,
    release_notes: String,
    installer_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LauncherUpdaterProgress {
    downloaded_bytes: usize,
    total_bytes: Option<u64>,
    finished: bool,
}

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
    pub launcher_version: String,
    pub config: LauncherConfig,
    pub effective_port: u16,
    pub server: ServerStatus,
    pub dev_status: DevRepoStatus,
    pub versions: Vec<InstalledVersion>,
    pub backups: Vec<SaveBackupEntry>,
    pub browsers: BrowserDetection,
    pub changelog: Option<StructuredChangelog>,
    pub build_running: bool,
    pub data_dir: String,
    pub isolated_profile_dir: String,
    pub storage: StorageUsageStats,
    pub last_updates: Option<UpdateCheckResult>,
    pub config_warning: Option<String>,
}

struct LogStore {
    next_id: u64,
    entries: VecDeque<LogEntry>,
}

pub struct AppState {
    pub app_data_dir: PathBuf,
    pub config_path: PathBuf,
    pub config: Arc<Mutex<LauncherConfig>>,
    pub initial_warning: Mutex<Option<String>>,
    pub server: Arc<AsyncMutex<Option<ServerHandle>>>,
    pub active_build: Arc<AsyncMutex<Option<ActiveBuildHandle>>>,
    pub launcher_update_lock: Arc<AsyncRwLock<()>>,
    pub update_caches: UpdateCaches,
    pub last_updates: Arc<AsyncMutex<Option<UpdateCheckResult>>>,
    pub cached_dir_sizes: Arc<Mutex<Option<DetailedStorageSizes>>>,
    pub active_play_session: Arc<Mutex<Option<(String, std::time::Instant)>>>,
    pub active_browser_pid: Arc<Mutex<Option<u32>>>,
    pub isolated_browser_pids: Arc<Mutex<Vec<u32>>>,
    pub quitting: Arc<AtomicBool>,
    logs: Arc<Mutex<LogStore>>,
}

fn try_launcher_operation_guard(
    lock: &AsyncRwLock<()>,
) -> Result<tokio::sync::RwLockReadGuard<'_, ()>, AppError> {
    lock.try_read().map_err(|_| {
        AppError::conflict(
            "ProbĂ­hĂˇ aktualizace launcheru. Zkuste akci znovu po jejĂ­m dokonÄŤenĂ­.",
            "launcher update write lock is held",
        )
    })
}

fn try_launcher_update_guard(
    lock: &AsyncRwLock<()>,
) -> Result<tokio::sync::RwLockWriteGuard<'_, ()>, AppError> {
    lock.try_write().map_err(|_| {
        AppError::conflict(
            "PoÄŤkejte na dokonÄŤenĂ­ aktivnĂ­ho stahovĂˇnĂ­, sestavovĂˇnĂ­ nebo jinĂ© operace launcheru a zkuste aktualizaci znovu.",
            "launcher operation read lock is held",
        )
    })
}

impl AppState {
    fn initialize() -> Result<Self, AppError> {
        let default_data_dir = platform::app_data_root()?;
        let default_config_path = default_data_dir.join("config.json");
        let preloaded = load_config_from_path(&default_config_path);

        let mut custom_dir_warn: Option<String> = None;
        let app_data_dir = if let Some(ref custom_raw) = preloaded.config.custom_data_dir {
            match crate::config::validate_custom_data_dir(custom_raw) {
                Ok(valid_dir) => valid_dir,
                Err(err) => {
                    custom_dir_warn = Some(format!(
                        "VlastnĂ­ datovĂˇ sloĹľka '{}' nenĂ­ dostupnĂˇ ({}), pouĹľit vĂ˝chozĂ­ adresĂˇĹ™.",
                        custom_raw, err.message
                    ));
                    default_data_dir.clone()
                }
            }
        } else {
            default_data_dir.clone()
        };

        fs::create_dir_all(&app_data_dir)
            .and_then(|_| fs::create_dir_all(app_data_dir.join("versions")))
            .and_then(|_| fs::create_dir_all(app_data_dir.join("save-backups")))
            .and_then(|_| fs::create_dir_all(app_data_dir.join("browser-profiles")))
            .and_then(|_| fs::create_dir_all(app_data_dir.join("git-cache")))
            .map_err(|err| {
                AppError::io("NepodaĹ™ilo se pĹ™ipravit datovou sloĹľku launcheru.", err)
            })?;

        let config_path = app_data_dir.join("config.json");
        let loaded = if app_data_dir == default_data_dir {
            preloaded
        } else if config_path.is_file() {
            load_config_from_path(&config_path)
        } else {
            let _ = save_config_atomic(&config_path, &preloaded.config);
            preloaded
        };

        let mut initial_logs = VecDeque::with_capacity(MAX_LOG_ENTRIES);
        let mut next_id = 1u64;
        initial_logs.push_back(LogEntry {
            id: next_id,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            level: "info".to_string(),
            message: format!(
                "Tideland Launcher v{} inicializovĂˇn ({})",
                platform::LAUNCHER_VERSION,
                app_data_dir.display()
            ),
        });
        next_id += 1;

        if let Some(warn) = custom_dir_warn {
            initial_logs.push_back(LogEntry {
                id: next_id,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                level: "warn".to_string(),
                message: warn,
            });
            next_id += 1;
        }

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
            config: Arc::new(Mutex::new(loaded.config)),
            initial_warning: Mutex::new(loaded.warning),
            server: Arc::new(AsyncMutex::new(None)),
            active_build: Arc::new(AsyncMutex::new(None)),
            launcher_update_lock: Arc::new(AsyncRwLock::new(())),
            update_caches: UpdateCaches::default(),
            last_updates: Arc::new(AsyncMutex::new(None)),
            cached_dir_sizes: Arc::new(Mutex::new(None)),
            active_play_session: Arc::new(Mutex::new(None)),
            active_browser_pid: Arc::new(Mutex::new(None)),
            isolated_browser_pids: Arc::new(Mutex::new(Vec::new())),
            quitting: Arc::new(AtomicBool::new(false)),
            logs: Arc::new(Mutex::new(LogStore {
                next_id,
                entries: initial_logs,
            })),
        })
    }

    fn browser_running(&self) -> bool {
        self.active_browser_pid.lock().is_ok_and(|g| g.is_some())
            || self.isolated_browser_pids.lock().is_ok_and(|g| !g.is_empty())
    }

    /// Closes windows that use a launcher-owned profile. A browser with the user's own
    /// profile is never touched, because that would close all of their tabs.
    fn close_isolated_browsers(&self) {
        if let Ok(pids) = self.isolated_browser_pids.lock() {
            for pid in pids.iter() {
                platform::request_process_quit(*pid);
            }
        }
    }

    pub fn invalidate_storage_cache(&self) {
        if let Ok(mut guard) = self.cached_dir_sizes.lock() {
            *guard = None;
        }
    }

    pub fn versions_dir(&self) -> PathBuf {
        self.app_data_dir.join("versions")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.app_data_dir.join("save-backups")
    }

    pub fn git_cache_dir(&self) -> PathBuf {
        self.app_data_dir.join("git-cache")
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

    fn build_log_sink(&self, app: &AppHandle) -> Arc<dyn Fn(&str, &str) + Send + Sync> {
        let logs_arc = self.logs.clone();
        let app_for_log = app.clone();
        Arc::new(move |level: &str, line: &str| {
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
        })
    }
}

fn read_config_clone(state: &AppState) -> Result<LauncherConfig, AppError> {
    state
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| AppError::new("LOCK_ERROR", "Chyba pĹ™Ă­stupu ke konfiguraci.", "Mutex poisoned"))
}

fn is_version_dev_channel(ver: &InstalledVersion) -> bool {
    ver.branch
        .as_deref()
        .map(|b| b.starts_with("dev/"))
        .unwrap_or(false)
}

fn compute_effective_port(config: &LauncherConfig, versions: &[InstalledVersion]) -> u16 {
    let is_dev_channel = if config.active_source == "dev" {
        true
    } else if let Some(id) = config.active_source.strip_prefix("version:") {
        versions
            .iter()
            .find(|v| v.id == id)
            .map(is_version_dev_channel)
            .unwrap_or(false)
    } else {
        false
    };
    if let Some(ver_id) = config.active_source.strip_prefix("version:") {
        if let Some(&custom_port) = config.version_ports.get(ver_id) {
            return custom_port;
        }
    }
    effective_port_for_source(config, is_dev_channel)
}

fn resolve_active_source_dirs(
    versions_dir: &Path,
    config: &LauncherConfig,
) -> Result<(String, String, PathBuf, bool), AppError> {
    if config.active_source == "dev" {
        if config.friend_mode {
            return Err(AppError::invalid_input(
                "V reĹľimu pro kamarĂˇda nenĂ­ spouĹˇtÄ›nĂ­ lokĂˇlnĂ­ho dev repozitĂˇĹ™e povoleno. Vyberte nainstalovanou verzi v KnihovnÄ› verzĂ­.",
                "friendMode blocks activeSource=dev",
            ));
        }
        let repo_str = config
            .dev_repo_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                AppError::not_found(
                    "NenĂ­ vybranĂˇ sloĹľka dev repozitĂˇĹ™e Tideland. Nastavte ji v NastavenĂ­ nebo zvolte nainstalovanou verzi.",
                    "devRepoPath is None",
                )
            })?;
        let repo_path = PathBuf::from(repo_str);
        validate_dev_repo_dir(&repo_path)?;
        let dist_dir = repo_path.join("dist");
        if !dist_dir.join("index.html").is_file() {
            return Err(AppError::not_found(
                "Dev build zatĂ­m nebyl sestaven (chybĂ­ dist/index.html). KliknÄ›te na Sestavit.",
                dist_dir.display().to_string(),
            ));
        }
        return Ok((
            "dev".to_string(),
            "Dev build (lokĂˇlnĂ­ repozitĂˇĹ™)".to_string(),
            dist_dir,
            true,
        ));
    }

    let version_id = config
        .active_source
        .strip_prefix("version:")
        .ok_or_else(|| {
            AppError::invalid_input(
                "NeplatnĂ˝ aktivnĂ­ zdroj hry.",
                config.active_source.clone(),
            )
        })?;

    let versions = list_installed_versions(versions_dir)?;
    let found = versions
        .into_iter()
        .find(|v| v.id == version_id)
        .ok_or_else(|| {
            AppError::not_found(
                "VybranĂˇ verze hry uĹľ v knihovnÄ› nenĂ­ dostupnĂˇ.",
                version_id.to_string(),
            )
        })?;

    let is_dev_branch = is_version_dev_channel(&found);
    Ok((
        format!("version:{}", found.id),
        format!("{} ({})", found.name, found.version),
        PathBuf::from(found.dist_path),
        is_dev_branch,
    ))
}

fn resolve_active_source(
    state: &AppState,
    config: &LauncherConfig,
) -> Result<(String, String, PathBuf, bool), AppError> {
    resolve_active_source_dirs(&state.versions_dir(), config)
}

#[tauri::command]
async fn get_launcher_snapshot(state: State<'_, AppState>) -> Result<LauncherSnapshot, AppError> {
    let config = read_config_clone(&state)?;
    let mut server_status = {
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
                browser_running: false,
            })
    };
    server_status.browser_running = state.browser_running();

    let dev_repo_path = config.dev_repo_path.clone();
    let active_source = config.active_source.clone();
    let friend_mode = config.friend_mode;
    let versions_dir = state.versions_dir();
    let backups_dir = state.backups_dir();
    let size_cache_arc = state.cached_dir_sizes.clone();

    let (dev_status, versions, backups, browsers, changelog, storage) =
        tokio::task::spawn_blocking(move || -> Result<_, AppError> {
            let dev_status = if friend_mode && dev_repo_path.is_none() {
                inspect_dev_repo(None)
            } else {
                inspect_dev_repo(dev_repo_path.as_deref())
            };
            let versions = list_installed_versions(&versions_dir)?;
            let backups = list_backups(&backups_dir)?;
            let browsers = platform::detect_browsers()?;

            let cached_sizes = size_cache_arc.lock().ok().and_then(|g| *g);
            let sizes = match cached_sizes {
                Some(s) => s,
                None => {
                    let s = compute_detailed_storage_sizes(
                        versions_dir.parent().unwrap_or(&versions_dir),
                    );
                    if let Ok(mut guard) = size_cache_arc.lock() {
                        *guard = Some(s);
                    }
                    s
                }
            };
            let storage = build_storage_usage_stats(&versions, &active_source, sizes);

            let changelog = if active_source == "dev" {
                if !friend_mode && dev_status.valid {
                    dev_repo_path
                        .as_deref()
                        .and_then(|p| read_dev_changelog(Path::new(p)).ok().flatten())
                } else {
                    None
                }
            } else if let Some(ver_id) = active_source.strip_prefix("version:") {
                versions.iter().find(|v| v.id == ver_id).and_then(|ver| {
                    if let Some(snap) = ver.changelog_snapshot.as_deref() {
                        Some(parse_changelog_text(
                            snap,
                            &format!("Changelog ({})", ver.name),
                        ))
                    } else {
                        ver.release_notes
                            .as_deref()
                            .map(|notes| preview_release_notes(&ver.version, notes))
                    }
                })
            } else {
                None
            };

            Ok((dev_status, versions, backups, browsers, changelog, storage))
        })
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i naÄŤĂ­tĂˇnĂ­ stavu launcheru na pozadĂ­.", err))??;

    let effective_port = compute_effective_port(&config, &versions);
    let build_running = state.active_build.lock().await.is_some();
    let last_updates = state.last_updates.lock().await.clone();
    let config_warning = state
        .initial_warning
        .lock()
        .ok()
        .and_then(|mut g| g.take());

    Ok(LauncherSnapshot {
        launcher_version: platform::LAUNCHER_VERSION.to_string(),
        config,
        effective_port,
        server: server_status,
        dev_status,
        versions,
        backups,
        browsers,
        changelog,
        build_running,
        data_dir: state.app_data_dir.to_string_lossy().to_string(),
        isolated_profile_dir: state.isolated_profile_dir().to_string_lossy().to_string(),
        storage,
        last_updates,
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
            AppError::new(
                "LOCK_ERROR",
                "Chyba pĹ™i uloĹľenĂ­ konfigurace do pamÄ›ti.",
                "Mutex poisoned",
            )
        })?;
        *guard = config.clone();
    }

    let active_port_changed = previous
        .active_source
        .strip_prefix("version:")
        .map(|vid| previous.version_ports.get(vid) != config.version_ports.get(vid))
        .unwrap_or(false);

    if previous.active_source != config.active_source
        || previous.port != config.port
        || previous.per_channel_port != config.per_channel_port
        || active_port_changed
    {
        flush_active_play_session(&state, Some(&app));
        let mut srv_guard = state.server.lock().await;
        if let Some(handle) = srv_guard.take() {
            let old_port = handle.port;
            handle.stop().await;
            state.append_log(
                Some(&app),
                "info",
                &format!("Server na portu {old_port} zastaven kvĹŻli zmÄ›nÄ› verze nebo portu."),
            );
        }
    }

    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Konfigurace uloĹľena (zdroj={}, port={}, profil={:?}, kamarĂˇd={}).",
            config.active_source, config.port, config.profile_mode, config.friend_mode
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
            AppError::new("LOCK_ERROR", "Chyba pĹ™Ă­stupu ke konfiguraci.", "Mutex poisoned")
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
                &format!("Server na portu {old_port} zastaven kvĹŻli zmÄ›nÄ› dev repozitĂˇĹ™e."),
            );
        }
    }

    state.append_log(
        Some(&app),
        "info",
        &format!("Nastaven dev repozitĂˇĹ™ Tideland: {trimmed}"),
    );

    tokio::task::spawn_blocking(move || inspect_dev_repo(Some(&trimmed)))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i kontrole dev repozitĂˇĹ™e.", err))
}

#[tauri::command]
async fn refresh_dev_status(state: State<'_, AppState>) -> Result<DevRepoStatus, AppError> {
    let cfg = read_config_clone(&state)?;
    let path = cfg.dev_repo_path;
    tokio::task::spawn_blocking(move || inspect_dev_repo(path.as_deref()))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i obnovenĂ­ stavu dev repozitĂˇĹ™e.", err))
}

#[tauri::command]
async fn trigger_dev_build(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let cfg = read_config_clone(&state)?;
    if cfg.friend_mode {
        return Err(AppError::invalid_input(
            "V reĹľimu pro kamarĂˇda nelze sestavovat lokĂˇlnĂ­ dev repozitĂˇĹ™.",
            "friendMode blocks dev build",
        ));
    }
    let repo_str = cfg
        .dev_repo_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::not_found(
                "Nejprve v NastavenĂ­ nebo na HlavnĂ­ obrazovce vyberte sloĹľku dev repozitĂˇĹ™e Tideland.",
                "devRepoPath is None",
            )
        })?;

    let sink = state.build_log_sink(&app);
    start_dev_build(
        app,
        PathBuf::from(repo_str),
        state.active_build.clone(),
        sink,
    )
    .await
}

#[tauri::command]
async fn cancel_build(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    cancel_dev_build(&state.active_build).await?;
    state.append_log(Some(&app), "warn", "PoĹľadovĂˇno zruĹˇenĂ­ bÄ›ĹľĂ­cĂ­ho buildu.");
    Ok(())
}

#[tauri::command]
async fn list_remote_branches_cmd() -> Result<Vec<RemoteBranchInfo>, AppError> {
    tokio::task::spawn_blocking(list_remote_branches)
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i naÄŤĂ­tĂˇnĂ­ vÄ›tvĂ­ z GitHubu.", err))?
}

#[tauri::command]
#[cfg(target_os = "macos")]
fn can_update_launcher_cmd() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(app_bundle) = exe
        .ancestors()
        .find(|path| path.extension().is_some_and(|ext| ext == "app"))
    else {
        return false;
    };
    let Some(parent) = app_bundle.parent() else {
        return false;
    };
    let parent_text = parent.to_string_lossy();
    parent_text == "/Applications" || parent_text.ends_with("/Applications")
}

#[tauri::command]
#[cfg(target_os = "windows")]
fn can_update_launcher_cmd() -> bool {
    windows_installer_is_nsis()
}

#[tauri::command]
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn can_update_launcher_cmd() -> bool {
    true
}

#[tauri::command]
async fn check_signed_launcher_update_cmd(
    app: AppHandle,
) -> Result<Option<LauncherUpdaterInfo>, String> {
    let updater = app.updater().map_err(|error| error.to_string())?;
    let update = match updater.check().await {
        Ok(update) => update,
        Err(tauri_plugin_updater::Error::ReleaseNotFound) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let Some(update) = update else {
        return Ok(None);
    };
    Ok(Some(LauncherUpdaterInfo {
        latest_tag: format!("v{}", update.version),
        html_url: "https://github.com/rsvora-bit/Tideland-Launcher/releases".to_string(),
        update_available: true,
        release_notes: update.body.unwrap_or_default(),
        installer_url: update.download_url.to_string(),
    }))
}

#[tauri::command]
async fn install_signed_launcher_update_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let _update_guard = try_launcher_update_guard(&state.launcher_update_lock)
        .map_err(|error| error.message)?;
    if state.active_build.lock().await.is_some() {
        return Err("Aktualizaci launcheru nelze spustit bÄ›hem sestavovĂˇnĂ­ hry.".to_string());
    }
    if !can_update_launcher_cmd() {
        return Err(if cfg!(target_os = "macos") {
            "PĹ™esuĹte Tideland Launcher do sloĹľky Aplikace a spusĹĄte jej znovu. Aktualizaci nelze provĂ©st z pĹ™ipojenĂ©ho DMG nebo doÄŤasnĂ©ho umĂ­stÄ›nĂ­.".to_string()
        } else {
            "AutomatickĂˇ aktualizace nenĂ­ pro tento typ instalace dostupnĂˇ. PouĹľijte stejnĂ˝ instalĂˇtor Windows, kterĂ˝ jste pĹŻvodnÄ› pouĹľili.".to_string()
        });
    }
    if state.server.lock().await.is_some() || state.browser_running() {
        return Err("PĹ™ed aktualizacĂ­ zavĹ™ete hru a zastavte jejĂ­ server. Launcher bÄ›ĹľĂ­cĂ­ hru automaticky neukonÄŤuje.".to_string());
    }
    let updater = app.updater().map_err(|error| error.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "Aktualizace uĹľ nenĂ­ dostupnĂˇ. Zkontrolujte vydĂˇnĂ­ znovu.".to_string())?;
    let progress_app = app.clone();
    let mut downloaded = 0usize;
    let bytes = update
        .download(
            move |chunk_length, total_bytes| {
                downloaded = downloaded.saturating_add(chunk_length);
                let _ = progress_app.emit(
                    "launcher-update-progress",
                    LauncherUpdaterProgress {
                        downloaded_bytes: downloaded,
                        total_bytes,
                        finished: false,
                    },
                );
            },
            || {},
        )
        .await
        .map_err(|error| error.to_string())?;
    if state.active_build.lock().await.is_some() {
        return Err("Aktualizace launcheru byla zruĹˇena, protoĹľe mezitĂ­m zaÄŤalo sestavovĂˇnĂ­ hry.".to_string());
    }
    update.install(bytes).map_err(|error| error.to_string())?;
    let _ = app.emit(
        "launcher-update-progress",
        LauncherUpdaterProgress {
            downloaded_bytes: 0,
            total_bytes: None,
            finished: true,
        },
    );
    #[cfg(target_os = "macos")]
    {
        app.restart()
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(())
    }
}

#[cfg(target_os = "windows")]
fn windows_installer_is_nsis() -> bool {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    let paths = [
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
    ];
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let root = RegKey::predef(hive);
        for path in paths {
            let Ok(uninstall_root) = root.open_subkey(path) else {
                continue;
            };
            for name in uninstall_root.enum_keys().flatten() {
                let Ok(entry) = uninstall_root.open_subkey(name) else {
                    continue;
                };
                let display_name: String = entry.get_value("DisplayName").unwrap_or_default();
                if !display_name.eq_ignore_ascii_case("Tideland Launcher") {
                    continue;
                }
                let uninstall: String = entry.get_value("UninstallString").unwrap_or_default();
                return !uninstall.to_ascii_lowercase().contains("msiexec");
            }
        }
    }
    false
}

#[tauri::command]
async fn check_updates_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    force: bool,
    check_launcher_update: bool,
) -> Result<UpdateCheckResult, AppError> {
    let cfg = read_config_clone(&state)?;
    let versions_dir = state.versions_dir();
    let installed = tokio::task::spawn_blocking(move || list_installed_versions(&versions_dir))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ nainstalovanĂ˝ch verzĂ­.", err))??;

    let res = check_updates(
        &state.app_data_dir,
        &cfg,
        &installed,
        &state.update_caches,
        force,
        check_launcher_update,
    )
    .await;

    {
        let mut guard = state.last_updates.lock().await;
        *guard = Some(res.clone());
    }

    if let Some(git_err) = &res.git_error {
        state.append_log(
            Some(&app),
            "warn",
            &format!("VarovĂˇnĂ­ pĹ™i kontrole vÄ›tvĂ­: {git_err}"),
        );
    }

    let pending_branches = res
        .branch_updates
        .iter()
        .filter(|b| b.update_available)
        .count();
    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Kontrola aktualizacĂ­ dokonÄŤena (vÄ›tvĂ­ s aktualizacĂ­: {pending_branches}, releasĹŻ: {}).",
            res.releases.len()
        ),
    );
    Ok(res)
}

fn maybe_notify_build_result(app: &AppHandle, state: &AppState, title: &str, body: &str) {
    let notify_enabled = read_config_clone(state)
        .map(|c| c.notify_on_build_complete)
        .unwrap_or(false);
    if !notify_enabled {
        return;
    }
    let is_focused = app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false);
    if is_focused {
        return;
    }
    use tauri_plugin_notification::NotificationExt;
    let _ = app.notification().builder().title(title).body(body).show();
}

#[tauri::command]
async fn build_branch_snapshot_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    branch: String,
) -> Result<(), AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let sink = state.build_log_sink(&app);
    let build_ctx = BranchBuildContext {
        app_data_dir: state.app_data_dir.clone(),
        config_path: state.config_path.clone(),
        config_mutex: state.config.clone(),
        server_mutex: state.server.clone(),
        versions_root: state.versions_dir(),
        active_build: state.active_build.clone(),
        storage_cache: state.cached_dir_sizes.clone(),
        force_npm_ci: false,
        replace_slot_id: None,
    };
    let res = start_branch_snapshot_build(app.clone(), build_ctx, branch.clone(), sink).await;
    match &res {
        Ok(()) => maybe_notify_build_result(
            &app,
            &state,
            "Tideland Launcher",
            &format!("Build vÄ›tve {branch} byl dokonÄŤen."),
        ),
        Err(err) => maybe_notify_build_result(
            &app,
            &state,
            "Tideland Launcher â€” chyba buildu",
            &err.message,
        ),
    }
    res
}

#[tauri::command]
async fn build_tag_snapshot_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    tag: String,
    release_name: String,
    release_notes: Option<String>,
) -> Result<(), AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let sink = state.build_log_sink(&app);
    let build_ctx = BranchBuildContext {
        app_data_dir: state.app_data_dir.clone(),
        config_path: state.config_path.clone(),
        config_mutex: state.config.clone(),
        server_mutex: state.server.clone(),
        versions_root: state.versions_dir(),
        active_build: state.active_build.clone(),
        storage_cache: state.cached_dir_sizes.clone(),
        force_npm_ci: false,
        replace_slot_id: None,
    };
    let res = start_tag_snapshot_build(
        app.clone(),
        build_ctx,
        tag.clone(),
        release_name,
        release_notes,
        sink,
    )
    .await;
    match &res {
        Ok(()) => maybe_notify_build_result(
            &app,
            &state,
            "Tideland Launcher",
            &format!("Instalace vydĂˇnĂ­ {tag} byla dokonÄŤena."),
        ),
        Err(err) => maybe_notify_build_result(
            &app,
            &state,
            "Tideland Launcher â€” chyba instalace",
            &err.message,
        ),
    }
    res
}

async fn ensure_server_running_inner(
    app: &AppHandle,
    state: &AppState,
    config: &LauncherConfig,
) -> Result<(ServerStatus, u16), AppError> {
    // Caller holds a shared operation guard. The updater's exclusive guard prevents server starts.
    let (source_id, source_label, dist_dir, is_dev_channel) =
        resolve_active_source(state, config)?;
    let port = if let Some(ver_id) = config.active_source.strip_prefix("version:") {
        config
            .version_ports
            .get(ver_id)
            .copied()
            .unwrap_or_else(|| effective_port_for_source(config, is_dev_channel))
    } else {
        effective_port_for_source(config, is_dev_channel)
    };
    let canon_dist = fs::canonicalize(&dist_dir).map_err(|err| {
        AppError::io("NepodaĹ™ilo se zkanonikalizovat sloĹľku buildu.", err)
    })?;

    let mut srv_guard = state.server.lock().await;
    if let Some(existing) = srv_guard.as_ref() {
        if existing.port == port
            && existing.source_id == source_id
            && existing.root_dir == canon_dist
        {
            return Ok((existing.status(), port));
        }
        if let Some(old) = srv_guard.take() {
            let old_port = old.port;
            old.stop().await;
            state.append_log(
                Some(app),
                "info",
                &format!("PĹ™edchozĂ­ server na portu {old_port} byl zastaven."),
            );
        }
    }

    let handle = start_server(canon_dist, port, source_id, source_label.clone()).await?;
    let status = handle.status();
    *srv_guard = Some(handle);
    state.append_log(
        Some(app),
        "info",
        &format!(
            "LokĂˇlnĂ­ HTTP server spuĹˇtÄ›n na http://127.0.0.1:{port}/ ({source_label})"
        ),
    );
    Ok((status, port))
}

#[tauri::command]
async fn start_server_only(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ServerStatus, AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let cfg = read_config_clone(&state)?;
    let (status, _) = ensure_server_running_inner(&app, &state, &cfg).await?;
    Ok(status)
}

fn flush_active_play_session(state: &AppState, app: Option<&AppHandle>) {
    let session = state
        .active_play_session
        .lock()
        .ok()
        .and_then(|mut g| g.take());
    if let Some((ver_id, started)) = session {
        let secs = started.elapsed().as_secs();
        if secs > 0 {
            if let Err(err) = record_version_playtime(&state.versions_dir(), &ver_id, secs) {
                state.append_log(
                    app,
                    "warn",
                    &format!("NepodaĹ™ilo se zapsat hernĂ­ ÄŤas pro {ver_id}: {}", err.message),
                );
            }
        }
    }
}

#[tauri::command]
async fn stop_server(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ServerStatus, AppError> {
    flush_active_play_session(&state, Some(&app));
    {
        let mut srv_guard = state.server.lock().await;
        if let Some(handle) = srv_guard.take() {
            let port = handle.port;
            handle.stop().await;
            state.append_log(
                Some(&app),
                "info",
                &format!("Server na portu {port} byl zastaven a port uvolnÄ›n."),
            );
        }
    }
    let cfg = read_config_clone(&state)?;
    if cfg.may_remove_old_builds() {
        let versions_dir = state.versions_dir();
        let preserve_ids = selected_version_ids(&cfg);
        match tokio::task::spawn_blocking(move || {
            cleanup_obsolete_branch_versions(&versions_dir, &preserve_ids, None, None)
        })
        .await
        {
            Ok(Ok(removed)) if removed.deleted_count > 0 => state.append_log(
                Some(&app),
                "info",
                &format!(
                    "Po zastavenĂ­ hry odstranÄ›no {} starĹˇĂ­ch nepĹ™ipnutĂ˝ch instalacĂ­ sledovanĂ˝ch vÄ›tvĂ­.",
                    removed.deleted_count
                ),
            ),
            Ok(Ok(_)) => {}
            Ok(Err(err)) => state.append_log(
                Some(&app),
                "warn",
                &format!("Ăšklid starĹˇĂ­ch instalacĂ­ se nezdaĹ™il: {}", err.message),
            ),
            Err(err) => state.append_log(
                Some(&app),
                "warn",
                &format!("Ăšklid starĹˇĂ­ch instalacĂ­ se nezdaĹ™il: {err}"),
            ),
        }
    }
    Ok(ServerStatus {
        running: false,
        port: None,
        url: None,
        source_id: None,
        source_label: None,
        root_dir: None,
        started_at: None,
        browser_running: state.browser_running(),
    })
}

async fn launch_resolved_game(
    app: &AppHandle,
    state: &AppState,
    cfg: &LauncherConfig,
) -> Result<BrowserLaunchResult, AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    let (_server, port) = ensure_server_running_inner(app, state, cfg).await?;

    let active_profile_id = cfg
        .active_source
        .strip_prefix("version:")
        .and_then(|vid| cfg.version_profiles.get(vid))
        .cloned()
        .unwrap_or_else(|| cfg.default_profile_id.clone());

    let (eff_profile_mode, eff_profile_dir_name) = cfg
        .browser_profiles
        .iter()
        .find(|p| p.id == active_profile_id)
        .map(|p| (p.mode, Some(p.id.as_str())))
        .unwrap_or((cfg.profile_mode, None));

    let result = launch_browser_app_with_tracker(
        &state.app_data_dir,
        port,
        cfg.browser_choice,
        cfg.custom_browser_path.as_deref(),
        eff_profile_mode,
        eff_profile_dir_name,
        cfg.benchmark_unbounded_fps,
        cfg.benchmark_disable_vsync,
        cfg.benchmark_window_size,
        BrowserTracker {
            active_pid: state.active_browser_pid.clone(),
            isolated_pids: state.isolated_browser_pids.clone(),
        },
    )?;

    if eff_profile_mode != result.profile_mode {
        state.append_log(
            Some(app),
            "warn",
            &format!(
                "{} nepodporuje reĹľim --app ani oddÄ›lenĂ˝ profil. Hra se otevĹ™ela v bÄ›ĹľnĂ©m oknÄ› a savy zĹŻstanou v profilu tohoto prohlĂ­ĹľeÄŤe.",
                result.browser_name
            ),
        );
    }

    if let Some(ver_id) = cfg.active_source.strip_prefix("version:") {
        flush_active_play_session(state, Some(app));
        if let Err(err) = record_version_play_start(&state.versions_dir(), ver_id) {
            state.append_log(
                Some(app),
                "warn",
                &format!("NepodaĹ™ilo se zapsat spuĹˇtÄ›nĂ­ verze {ver_id}: {}", err.message),
            );
        } else if let Ok(mut g) = state.active_play_session.lock() {
            *g = Some((ver_id.to_string(), std::time::Instant::now()));
        }
    }

    state.append_log(
        Some(app),
        "info",
        &if result.pid == 0 {
            format!("Hra otevĹ™ena v prohlĂ­ĹľeÄŤi {} na {}.", result.browser_name, result.url)
        } else { format!(
            "SpuĹˇtÄ›n {} (PID {}) v reĹľimu --app={} (profil: {:?}, FPS bez limitu: {}, bez VSync: {}, okno: {:?}).",
            result.browser_name,
            result.pid,
            result.url,
            result.profile_mode,
            result.benchmark_unbounded_fps,
            result.benchmark_disable_vsync,
            result.benchmark_window_size
        ) },
    );
    Ok(result)
}

fn validate_launch_target(target: &str, friend_mode: bool) -> Option<String> {
    let trimmed = target.trim();
    if trimmed == "dev" {
        if friend_mode {
            None
        } else {
            Some("dev".to_string())
        }
    } else if let Some(vid) = trimmed.strip_prefix("version:") {
        if config::is_safe_identifier(vid) {
            Some(trimmed.to_string())
        } else {
            None
        }
    } else {
        None
    }
}

#[tauri::command]
async fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<BrowserLaunchResult, AppError> {
    let cfg = read_config_clone(&state)?;
    launch_resolved_game(&app, &state, &cfg).await
}

#[tauri::command]
async fn list_versions_cmd(state: State<'_, AppState>) -> Result<Vec<InstalledVersion>, AppError> {
    let dir = state.versions_dir();
    tokio::task::spawn_blocking(move || list_installed_versions(&dir))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i naÄŤĂ­tĂˇnĂ­ verzĂ­.", err))?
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
            None,
        )
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i rozbalovĂˇnĂ­ .zip buildu na pozadĂ­.", err))??;

    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!(
            "NaimportovĂˇna verze {} (ID {}, {} B).",
            installed.name, installed.id, installed.size_bytes
        ),
    );
    Ok(installed)
}

#[tauri::command]
async fn set_version_pinned_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    pinned: bool,
) -> Result<InstalledVersion, AppError> {
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    let updated = tokio::task::spawn_blocking(move || {
        set_version_pinned(&versions_dir, &id_clone, pinned)
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i zmÄ›nÄ› pĹ™ipnutĂ­ verze.", err))??;

    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Verze {} {}.",
            id,
            if pinned { "pĹ™ipnuta" } else { "odepnuta" }
        ),
    );
    Ok(updated)
}

#[tauri::command]
async fn update_version_meta_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    custom_label: Option<String>,
    note: Option<String>,
) -> Result<InstalledVersion, AppError> {
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    let updated = tokio::task::spawn_blocking(move || {
        update_version_meta(&versions_dir, &id_clone, custom_label, note)
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i ĂşpravÄ› metadat verze.", err))??;

    state.append_log(
        Some(&app),
        "info",
        &format!("Upraveny poznĂˇmky/nĂˇzev pro verzi {id}."),
    );
    Ok(updated)
}

fn selected_version_ids(cfg: &LauncherConfig) -> Vec<String> {
    cfg.active_source
        .strip_prefix("version:")
        .map(str::to_string)
        .into_iter()
        .collect()
}

/// Old builds waiting for the first confirmation. Empty when there is nothing to ask about.
#[tauri::command]
async fn preview_branch_cleanup_cmd(
    state: State<'_, AppState>,
) -> Result<Vec<InstalledVersion>, AppError> {
    let cfg = read_config_clone(&state)?;
    if !cfg.keep_only_latest_per_branch || cfg.branch_cleanup_confirmed {
        return Ok(Vec::new());
    }
    let active_root = {
        let guard = state.server.lock().await;
        guard.as_ref().map(|s| s.root_dir.clone())
    };
    let versions_dir = state.versions_dir();
    let preserve_ids = selected_version_ids(&cfg);
    tokio::task::spawn_blocking(move || {
        preview_obsolete_branch_versions(&versions_dir, &preserve_ids, active_root.as_deref())
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i hledĂˇnĂ­ starĹˇĂ­ch buildĹŻ.", err))?
}

/// Deletes the builds shown in the dialog and allows the automatic cleanup from now on.
#[tauri::command]
async fn confirm_branch_cleanup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<CleanupSummary, AppError> {
    let summary = {
        // Held during the deletion, so no build can start running meanwhile.
        let guard = state.server.lock().await;
        let active_root = guard.as_ref().map(|s| s.root_dir.clone());
        let versions_dir = state.versions_dir();
        let preserve_ids = selected_version_ids(&read_config_clone(&state)?);
        tokio::task::spawn_blocking(move || {
            cleanup_obsolete_branch_versions(
                &versions_dir,
                &preserve_ids,
                active_root.as_deref(),
                Some(&ids),
            )
        })
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i mazĂˇnĂ­ starĹˇĂ­ch buildĹŻ.", err))??
    };
    let mut cfg = read_config_clone(&state)?;
    cfg.branch_cleanup_confirmed = true;
    save_config_atomic(&state.config_path, &cfg)?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = cfg;
    }
    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!(
            "Po potvrzenĂ­ odstranÄ›no {} starĹˇĂ­ch buildĹŻ (uvolnÄ›no {} B).",
            summary.deleted_count, summary.freed_bytes
        ),
    );
    Ok(summary)
}

#[tauri::command]
async fn cleanup_unpinned_versions_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CleanupSummary, AppError> {
    let cfg = read_config_clone(&state)?;
    let active_root = {
        let guard = state.server.lock().await;
        guard.as_ref().map(|s| s.root_dir.clone())
    };
    let versions_dir = state.versions_dir();
    let active_source = cfg.active_source.clone();

    let summary = tokio::task::spawn_blocking(move || {
        cleanup_unpinned_versions(&versions_dir, &active_source, active_root.as_deref())
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i ÄŤiĹˇtÄ›nĂ­ nepĹ™ipnutĂ˝ch buildĹŻ.", err))??;

    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!(
            "VyÄŤiĹˇtÄ›no {} nepĹ™ipnutĂ˝ch verzĂ­ (uvolnÄ›no {} B).",
            summary.deleted_count, summary.freed_bytes
        ),
    );
    Ok(summary)
}

#[tauri::command]
async fn fetch_github_releases_cmd(
    state: State<'_, AppState>,
) -> Result<Vec<GithubReleaseInfo>, AppError> {
    let versions_dir = state.versions_dir();
    let installed = tokio::task::spawn_blocking(move || list_installed_versions(&versions_dir))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i naÄŤĂ­tĂˇnĂ­ verzĂ­.", err))??;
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
    release_notes: Option<String>,
    expected_sha256: Option<String>,
    expected_size_bytes: Option<u64>,
) -> Result<InstalledVersion, AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    state.append_log(
        Some(&app),
        "info",
        &format!("ZahĂˇjeno stahovĂˇnĂ­ {asset_name} pro release {tag_name}â€¦"),
    );
    let installed = match download_github_release_asset(
        &app,
        &state.versions_dir(),
        &tag_name,
        &release_name,
        &asset_name,
        &download_url,
        release_notes,
        expected_sha256.as_deref(),
        expected_size_bytes,
    )
    .await
    {
        Ok(v) => v,
        Err(err) => {
            maybe_notify_build_result(
                &app,
                &state,
                "Tideland Launcher â€” chyba stahovĂˇnĂ­",
                &err.message,
            );
            return Err(err);
        }
    };
    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!("Release {tag_name} ĂşspÄ›ĹˇnÄ› nainstalovĂˇn jako {}.", installed.id),
    );
    maybe_notify_build_result(
        &app,
        &state,
        "Tideland Launcher",
        &format!("Release {tag_name} byl staĹľen a nainstalovĂˇn."),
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
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    tokio::task::spawn_blocking(move || {
        delete_installed_version(&versions_dir, &id_clone, active_root.as_deref())
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i mazĂˇnĂ­ verze.", err))??;

    state.invalidate_storage_cache();
    let versions_dir_after = state.versions_dir();
    let mut cfg = read_config_clone(&state)?;
    if cfg.active_source == format!("version:{id}") {
        cfg.active_source = if cfg.friend_mode {
            list_installed_versions(&versions_dir_after)
                .ok()
                .and_then(|list| list.into_iter().next())
                .map(|v| format!("version:{}", v.id))
                .unwrap_or_else(|| "dev".to_string())
        } else {
            "dev".to_string()
        };
        save_config_atomic(&state.config_path, &cfg)?;
        if let Ok(mut guard) = state.config.lock() {
            *guard = cfg;
        }
    }

    state.append_log(
        Some(&app),
        "info",
        &format!("OdstranÄ›na verze z knihovny: {id}"),
    );
    Ok(())
}

#[tauri::command]
async fn verify_version_integrity_cmd(
    state: State<'_, AppState>,
    id: String,
) -> Result<IntegrityReport, AppError> {
    let versions_dir = state.versions_dir();
    tokio::task::spawn_blocking(move || verify_version_integrity(&versions_dir, &id))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i ovÄ›Ĺ™ovĂˇnĂ­ integrity verze.", err))?
}

#[tauri::command]
async fn create_baseline_manifest_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<IntegrityReport, AppError> {
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    let report = tokio::task::spawn_blocking(move || {
        create_baseline_manifest(&versions_dir, &id_clone)
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i vytvĂˇĹ™enĂ­ manifestu verze.", err))??;
    state.append_log(
        Some(&app),
        "info",
        &format!("VytvoĹ™en zĂˇkladnĂ­ manifest.json pro verzi {id} ({} souborĹŻ).", report.checked_count),
    );
    Ok(report)
}

#[tauri::command]
async fn reinstall_version_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    zip_path: Option<String>,
) -> Result<(), AppError> {
    let _operation_guard = try_launcher_operation_guard(&state.launcher_update_lock)?;
    if state.active_build.lock().await.is_some() {
        return Err(AppError::conflict(
            "Nelze reinstalovat verzi, dokud probĂ­hĂˇ jinĂ˝ build.",
            "active_build is running",
        ));
    }
    check_free_disk_space_for_build(&state.app_data_dir)?;
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    let installed = tokio::task::spawn_blocking(move || list_installed_versions(&versions_dir))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ knihovny verzĂ­.", err))??;

    let target = installed
        .into_iter()
        .find(|v| v.id == id_clone)
        .ok_or_else(|| {
            AppError::not_found(
                "VybranĂˇ verze pro reinstalaci neexistuje.",
                id_clone.clone(),
            )
        })?;

    // Stop server if currently serving this slot.
    {
        let mut srv_guard = state.server.lock().await;
        if let Some(existing) = srv_guard.as_ref() {
            if existing.source_id == format!("version:{id}") {
                if let Some(handle) = srv_guard.take() {
                    handle.stop().await;
                }
            }
        }
    }

    match target.source {
        VersionSource::Branch => {
            let branch = target.branch.ok_or_else(|| {
                AppError::invalid_input(
                    "U tĂ©to verze chybĂ­ nĂˇzev vÄ›tve pro reinstalaci.",
                    target.id.clone(),
                )
            })?;
            let sink = state.build_log_sink(&app);
            let build_ctx = BranchBuildContext {
                app_data_dir: state.app_data_dir.clone(),
                config_path: state.config_path.clone(),
                config_mutex: state.config.clone(),
                server_mutex: state.server.clone(),
                versions_root: state.versions_dir(),
                active_build: state.active_build.clone(),
                storage_cache: state.cached_dir_sizes.clone(),
                force_npm_ci: true,
                replace_slot_id: Some(id),
            };
            start_branch_snapshot_build(app, build_ctx, branch, sink).await?;
        }
        VersionSource::Github => {
            let tag = target.release_tag.ok_or_else(|| {
                AppError::invalid_input(
                    "U tĂ©to verze chybĂ­ release tag pro znovustaĹľenĂ­.",
                    target.id.clone(),
                )
            })?;
            let releases = fetch_github_releases(&[]).await?;
            let rel = releases
                .into_iter()
                .find(|r| r.tag_name == tag)
                .ok_or_else(|| {
                    AppError::not_found(
                        format!("Release {tag} nebyl na GitHubu nalezen."),
                        tag.clone(),
                    )
                })?;
            let asset = rel.zip_asset.ok_or_else(|| {
                AppError::not_found(
                    format!("Release {tag} neobsahuje .zip balĂ­k."),
                    tag.clone(),
                )
            })?;
            let temp_ver = download_github_release_asset(
                &app,
                &state.versions_dir(),
                &rel.tag_name,
                &rel.name,
                &asset.name,
                &asset.download_url,
                Some(rel.body),
                asset.sha256.as_deref(),
                Some(asset.size_bytes),
            )
            .await?;
            let versions_dir2 = state.versions_dir();
            let temp_id = temp_ver.id.clone();
            let temp_dist = PathBuf::from(&temp_ver.dist_path);
            tokio::task::spawn_blocking(move || -> Result<(), AppError> {
                let res = replace_version_dist_preserving_meta(
                    &versions_dir2,
                    &id,
                    &temp_dist,
                    true,
                    None,
                    None,
                    None,
                    None,
                    None,
                    temp_ver.checksum_status,
                );
                let _ = delete_installed_version(&versions_dir2, &temp_id, None);
                res.map(|_| ())
            })
            .await
            .map_err(|err| AppError::io("Chyba pĹ™i dokonÄŤenĂ­ reinstalace z GitHubu.", err))??;
            state.invalidate_storage_cache();
        }
        VersionSource::Zip => {
            let raw_zip = zip_path
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    AppError::invalid_input(
                        "Pro pĹ™einstalovĂˇnĂ­ lokĂˇlnĂ­ho ZIP buildu je nutnĂ© vybrat .zip archiv.",
                        "zip_path is None",
                    )
                })?
                .to_string();
            let versions_dir2 = state.versions_dir();
            tokio::task::spawn_blocking(move || -> Result<(), AppError> {
                let (staging_dir, source_dist) =
                    crate::versions::extract_zip_to_staging_dir(Path::new(&raw_zip), &versions_dir2)?;
                let res = replace_version_dist_preserving_meta(
                    &versions_dir2,
                    &id,
                    &source_dist,
                    true,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some("unverified".to_string()),
                );
                let _ = std::fs::remove_dir_all(&staging_dir);
                res.map(|_| ())
            })
            .await
            .map_err(|err| AppError::io("Chyba pĹ™i reinstalaci ze .zip archivu.", err))??;
            state.invalidate_storage_cache();
        }
    }
    Ok(())
}

#[tauri::command]
async fn uninstall_version_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    stop_server_if_running: bool,
) -> Result<(), AppError> {
    {
        let mut srv_guard = state.server.lock().await;
        if let Some(existing) = srv_guard.as_ref() {
            if existing.source_id == format!("version:{id}") {
                if stop_server_if_running {
                    if let Some(handle) = srv_guard.take() {
                        handle.stop().await;
                    }
                } else {
                    return Err(AppError::conflict(
                        "Tuto verzi prĂˇvÄ› pouĹľĂ­vĂˇ bÄ›ĹľĂ­cĂ­ server. Nejprve server zastavte.",
                        id,
                    ));
                }
            }
        }
    }

    let active_root = {
        let guard = state.server.lock().await;
        guard.as_ref().map(|s| s.root_dir.clone())
    };
    let versions_dir = state.versions_dir();
    let id_clone = id.clone();
    tokio::task::spawn_blocking(move || {
        delete_installed_version(&versions_dir, &id_clone, active_root.as_deref())
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i odinstalaci verze.", err))??;

    state.invalidate_storage_cache();
    let versions_dir_after = state.versions_dir();
    let mut cfg = read_config_clone(&state)?;
    let mut cfg_changed = cfg.version_ports.remove(&id).is_some()
        || cfg.version_profiles.remove(&id).is_some();
    if cfg.active_source == format!("version:{id}") {
        cfg.active_source = list_installed_versions(&versions_dir_after)
            .ok()
            .and_then(|list| list.into_iter().next())
            .map(|v| format!("version:{}", v.id))
            .unwrap_or_else(|| "dev".to_string());
        cfg_changed = true;
    }
    if cfg_changed {
        save_config_atomic(&state.config_path, &cfg)?;
        if let Ok(mut guard) = state.config.lock() {
            *guard = cfg;
        }
    }

    state.append_log(
        Some(&app),
        "info",
        &format!("OdinstalovĂˇna verze z knihovny: {id}"),
    );
    Ok(())
}

#[tauri::command]
async fn clear_git_cache_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: String,
) -> Result<(), AppError> {
    if state.active_build.lock().await.is_some() {
        return Err(AppError::conflict(
            "Nelze vyÄŤistit git-cache, dokud probĂ­hĂˇ build.",
            "active_build is running",
        ));
    }
    let git_cache_dir = state.git_cache_dir();
    let mode_clone = mode.clone();
    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        match mode_clone.as_str() {
            "worktree" => {
                let wt = git_cache_dir.join("build-worktree");
                if wt.exists() {
                    fs::remove_dir_all(&wt).map_err(|err| {
                        AppError::io("NepodaĹ™ilo se smazat git-cache/build-worktree.", err)
                    })?;
                }
                let repo = git_cache_dir.join("repo");
                if repo.join(".git").exists() {
                    let mut cmd = std::process::Command::new("git");
                    cmd.arg("-C").arg(&repo).args(["worktree", "prune"]);
                    platform::configure_git_std_command(&mut cmd);
                    let _ = platform::output_guarded(&mut cmd);
                }
                Ok(())
            }
            "all" => {
                if git_cache_dir.exists() {
                    fs::remove_dir_all(&git_cache_dir).map_err(|err| {
                        AppError::io("NepodaĹ™ilo se smazat sloĹľku git-cache.", err)
                    })?;
                }
                Ok(())
            }
            other => Err(AppError::invalid_input(
                "NeznĂˇmĂ˝ reĹľim ÄŤiĹˇtÄ›nĂ­ git-cache.",
                other.to_string(),
            )),
        }
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i ÄŤiĹˇtÄ›nĂ­ git-cache.", err))??;

    state.invalidate_storage_cache();
    state.append_log(
        Some(&app),
        "info",
        &format!("VyÄŤiĹˇtÄ›na internĂ­ git-cache (reĹľim: {mode})."),
    );
    Ok(())
}

#[tauri::command]
async fn list_backups_cmd(state: State<'_, AppState>) -> Result<Vec<SaveBackupEntry>, AppError> {
    let dir = state.backups_dir();
    tokio::task::spawn_blocking(move || list_backups(&dir))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i naÄŤĂ­tĂˇnĂ­ zĂˇloh savĹŻ.", err))?
}

#[tauri::command]
async fn import_backup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    source_path: String,
) -> Result<SaveBackupEntry, AppError> {
    let dir = state.backups_dir();
    let src = PathBuf::from(source_path.trim());
    let entry = tokio::task::spawn_blocking(move || import_backup(&src, &dir))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i importu zĂˇlohy.", err))??;
    state.append_log(
        Some(&app),
        "info",
        &format!("NaimportovĂˇna zĂˇloha savu: {}", entry.file_name),
    );
    Ok(entry)
}

#[tauri::command]
async fn compare_versions_cmd(
    state: State<'_, AppState>,
    id_a: String,
    id_b: String,
) -> Result<crate::versions::VersionDiffReport, AppError> {
    let versions_dir = state.versions_dir();
    tokio::task::spawn_blocking(move || crate::versions::compare_versions(&versions_dir, &id_a, &id_b))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i porovnĂˇvĂˇnĂ­ buildĹŻ.", err))?
}

#[tauri::command]
async fn export_version_bundle_cmd(
    state: State<'_, AppState>,
    version_id: String,
    dest_zip_path: String,
) -> Result<crate::versions::BundleExportResult, AppError> {
    let versions_dir = state.versions_dir();
    tokio::task::spawn_blocking(move || {
        crate::versions::export_version_bundle(&versions_dir, &version_id, Path::new(&dest_zip_path))
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i exportu offline balĂ­ÄŤku.", err))?
}

#[tauri::command]
async fn import_version_bundle_cmd(
    state: State<'_, AppState>,
    bundle_zip_path: String,
) -> Result<InstalledVersion, AppError> {
    let versions_dir = state.versions_dir();
    let installed = tokio::task::spawn_blocking(move || {
        crate::versions::import_version_bundle(Path::new(&bundle_zip_path), &versions_dir)
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i importu offline balĂ­ÄŤku.", err))??;
    state.invalidate_storage_cache();
    Ok(installed)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataDirCheckResult {
    pub valid: bool,
    pub path: String,
    pub free_bytes: Option<u64>,
    pub error: Option<String>,
}

#[tauri::command]
async fn validate_data_dir_cmd(path: String) -> Result<DataDirCheckResult, AppError> {
    tokio::task::spawn_blocking(move || match crate::config::validate_custom_data_dir(&path) {
        Ok(valid_path) => {
            let free_bytes = platform::disk_space_info(&valid_path).0;
            Ok(DataDirCheckResult {
                valid: true,
                path: valid_path.display().to_string(),
                free_bytes,
                error: None,
            })
        }
        Err(err) => Ok(DataDirCheckResult {
            valid: false,
            path,
            free_bytes: None,
            error: Some(err.message),
        }),
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i ovÄ›Ĺ™ovĂˇnĂ­ datovĂ© sloĹľky.", err))?
}

#[tauri::command]
async fn export_logs_cmd(state: State<'_, AppState>, dest_path: String) -> Result<(), AppError> {
    let entries = state
        .logs
        .lock()
        .map(|g| g.entries.iter().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut lines = Vec::with_capacity(entries.len());
    for e in entries {
        let sanitized = sanitize_path_str(&e.message);
        lines.push(format!("[{}] [{}] {}", e.timestamp, e.level.to_uppercase(), sanitized));
    }
    let content = lines.join("\n");
    tokio::task::spawn_blocking(move || {
        fs::write(&dest_path, content.as_bytes())
            .map_err(|err| AppError::io("NepodaĹ™ilo se uloĹľit exportovanĂ© logy.", err))
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i exportu logĹŻ.", err))?
}

#[tauri::command]
async fn set_backup_label_cmd(
    state: State<'_, AppState>,
    id: String,
    label: Option<String>,
) -> Result<(), AppError> {
    let backups_dir = state.backups_dir();
    tokio::task::spawn_blocking(move || crate::backups::set_backup_label(&backups_dir, &id, label))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i uklĂˇdĂˇnĂ­ ĹˇtĂ­tku zĂˇlohy.", err))?
}

#[tauri::command]
async fn export_backup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    dest_path: String,
) -> Result<(), AppError> {
    let dir = state.backups_dir();
    let dest = PathBuf::from(dest_path.trim());
    let id_clone = id.clone();
    tokio::task::spawn_blocking(move || export_backup(&dir, &id_clone, &dest))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i exportu zĂˇlohy.", err))??;
    state.append_log(
        Some(&app),
        "info",
        &format!("ExportovĂˇna zĂˇloha {id} do {dest_path}"),
    );
    Ok(())
}

#[tauri::command]
async fn delete_backup_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    let dir = state.backups_dir();
    let id_clone = id.clone();
    tokio::task::spawn_blocking(move || delete_backup(&dir, &id_clone))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i mazĂˇnĂ­ zĂˇlohy.", err))??;
    state.append_log(Some(&app), "info", &format!("SmazĂˇna zĂˇloha savu: {id}"));
    Ok(())
}

fn replace_case_insensitive_with(
    input: &str,
    needle: &str,
    replacement: &str,
    path_segment_only: bool,
) -> String {
    let n_chars: Vec<char> = needle.chars().collect();
    if n_chars.is_empty() {
        return input.to_string();
    }

    let h_chars: Vec<char> = input.chars().collect();
    if h_chars.len() < n_chars.len() {
        return input.to_string();
    }

    let is_sep = |c: char| c == '\\' || c == '/';
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < h_chars.len() {
        if i + n_chars.len() <= h_chars.len() {
            let segment_ok = !path_segment_only || {
                let prev_ok = i == 0 || is_sep(h_chars[i - 1]);
                let next_ok = i + n_chars.len() == h_chars.len() || is_sep(h_chars[i + n_chars.len()]);
                prev_ok && next_ok
            };

            if segment_ok
                && h_chars[i..i + n_chars.len()]
                    .iter()
                    .zip(n_chars.iter())
                    .all(|(hc, nc)| hc.to_lowercase().eq(nc.to_lowercase()))
            {
                out.push_str(replacement);
                i += n_chars.len();
                continue;
            }
        }
        out.push(h_chars[i]);
        i += 1;
    }

    out
}

#[cfg_attr(unix, allow(dead_code))]
fn sanitize_path_str_with(
    input: &str,
    local_app_data: Option<&str>,
    app_data: Option<&str>,
    user_profile: Option<&str>,
    username: Option<&str>,
) -> String {
    let mut env_prefixes: Vec<(&str, &str)> = [
        (local_app_data, "<LOCALAPPDATA>"),
        (app_data, "<APPDATA>"),
        (user_profile, "<USERPROFILE>"),
    ]
    .into_iter()
    .filter_map(|(opt, token)| opt.map(str::trim).filter(|s| !s.is_empty()).map(|s| (s, token)))
    .collect();

    // Longest paths first so LOCALAPPDATA / APPDATA always match before USERPROFILE.
    env_prefixes.sort_by(|a, b| b.0.len().cmp(&a.0.len()));

    let mut out = input.to_string();
    for (prefix, token) in env_prefixes {
        out = replace_case_insensitive_with(&out, prefix, token, false);
    }

    if let Some(user) = username.map(str::trim).filter(|s| !s.is_empty()) {
        out = replace_case_insensitive_with(&out, user, "<USER>", true);
    }

    out
}

#[cfg_attr(windows, allow(dead_code))]
fn sanitize_unix_paths(input: &str, home: Option<&str>, username: Option<&str>) -> String {
    let mut out = input.to_string();
    if let Some(home) = home.map(|h| h.trim_end_matches('/')).filter(|h| h.len() > 1) {
        out = replace_case_insensitive_with(&out, home, "<HOME>", false);
    }
    if let Some(user) = username.map(str::trim).filter(|s| !s.is_empty()) {
        out = replace_case_insensitive_with(&out, user, "<USER>", true);
    }
    out
}

#[cfg(unix)]
fn sanitize_path_str(input: &str) -> String {
    let home = std::env::var("HOME").ok();
    let username = std::env::var("USER").ok();
    sanitize_unix_paths(input, home.as_deref(), username.as_deref())
}

#[cfg(windows)]
fn sanitize_path_str(input: &str) -> String {
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(|v| v.to_string_lossy().into_owned());
    let app_data = std::env::var_os("APPDATA").map(|v| v.to_string_lossy().into_owned());
    let user_profile = std::env::var_os("USERPROFILE").map(|v| v.to_string_lossy().into_owned());
    let username = std::env::var_os("USERNAME").map(|v| v.to_string_lossy().into_owned());

    sanitize_path_str_with(
        input,
        local_app_data.as_deref(),
        app_data.as_deref(),
        user_profile.as_deref(),
        username.as_deref(),
    )
}

#[tauri::command]
async fn export_diagnostics_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    dest_path: String,
) -> Result<(), AppError> {
    let cfg = read_config_clone(&state)?;
    let versions_dir = state.versions_dir();
    let active_source = cfg.active_source.clone();

    let (browsers, versions, storage) = tokio::task::spawn_blocking(move || -> Result<_, AppError> {
        let browsers = platform::detect_browsers()?;
        let versions = list_installed_versions(&versions_dir)?;
        let sizes = compute_detailed_storage_sizes(
            versions_dir.parent().unwrap_or(&versions_dir),
        );
        let storage = build_storage_usage_stats(&versions, &active_source, sizes);
        Ok((browsers, versions, storage))
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i pĹ™Ă­pravÄ› diagnostiky na pozadĂ­.", err))??;

    let server_status = {
        let guard = state.server.lock().await;
        guard.as_ref().map(ServerHandle::status)
    };
    let logs: Vec<LogEntry> = {
        let guard = state
            .logs
            .lock()
            .map_err(|_| AppError::new("LOCK_ERROR", "Chyba ÄŤtenĂ­ logĹŻ.", "Mutex poisoned"))?;
        let total = guard.entries.len();
        guard
            .entries
            .iter()
            .skip(total.saturating_sub(200))
            .map(|entry| LogEntry {
                id: entry.id,
                timestamp: entry.timestamp.clone(),
                level: entry.level.clone(),
                message: sanitize_path_str(&entry.message),
            })
            .collect()
    };

    let sanitized_versions: Vec<serde_json::Value> = versions
        .into_iter()
        .map(|v| {
            serde_json::json!({
                "id": v.id,
                "name": v.name,
                "version": v.version,
                "source": v.source,
                "installedAt": v.installed_at,
                "sizeBytes": v.size_bytes,
                "branch": v.branch,
                "commitSha": v.commit_sha,
                "pinned": v.pinned,
            })
        })
        .collect();

    let payload = serde_json::json!({
        "launcherVersion": platform::LAUNCHER_VERSION,
        "exportedAt": chrono::Local::now().to_rfc3339(),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "config": {
            "port": cfg.port,
            "activeSource": cfg.active_source,
            "browserChoice": cfg.browser_choice,
            "customBrowserConfigured": cfg.custom_browser_path.is_some(),
            "devRepoConfigured": cfg.dev_repo_path.is_some(),
            "profileMode": cfg.profile_mode,
            "benchmarkUnboundedFps": cfg.benchmark_unbounded_fps,
            "benchmarkDisableVsync": cfg.benchmark_disable_vsync,
            "benchmarkWindowSize": cfg.benchmark_window_size,
            "trackedBranches": cfg.tracked_branches,
            "perChannelPort": cfg.per_channel_port,
            "friendMode": cfg.friend_mode,
        },
        "browsers": {
            "chromeDetected": browsers.chrome_path.is_some(),
            "edgeDetected": browsers.edge_path.is_some(),
            "braveDetected": browsers.brave_path.is_some(),
            "arcDetected": browsers.arc_path.is_some(),
            "safariDetected": browsers.safari_path.is_some(),
            "platform": browsers.platform,
        },
        "server": server_status.map(|s| serde_json::json!({
            "running": s.running,
            "port": s.port,
            "sourceId": s.source_id,
            "startedAt": s.started_at,
        })),
        "storage": storage,
        "installedVersions": sanitized_versions,
        "recentLogs": logs,
    });

    let json = serde_json::to_string_pretty(&payload)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it diagnostickĂ˝ JSON.", err))?;
    let dest = PathBuf::from(dest_path.trim());
    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        let mut f = fs::File::create(&dest)
            .map_err(|err| AppError::io("NepodaĹ™ilo se uloĹľit diagnostiku.", err))?;
        f.write_all(json.as_bytes())
            .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat diagnostiku.", err))?;
        f.sync_all()
            .map_err(|err| AppError::io("NepodaĹ™ilo se synchronizovat diagnostiku.", err))?;
        Ok(())
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i zĂˇpisu diagnostiky.", err))??;

    state.append_log(
        Some(&app),
        "info",
        "ExportovĂˇn sanitizovanĂ˝ diagnostickĂ˝ report.",
    );
    Ok(())
}

#[tauri::command]
async fn create_desktop_shortcut_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    version_id: String,
) -> Result<String, AppError> {
    let versions_dir = state.versions_dir();
    let vid = version_id.clone();
    let display_name = tokio::task::spawn_blocking(move || -> Result<String, AppError> {
        let list = list_installed_versions(&versions_dir)?;
        let found = list
            .into_iter()
            .find(|v| v.id == vid)
            .ok_or_else(|| AppError::not_found("VybranĂˇ verze neexistuje.", vid.clone()))?;
        Ok(found.custom_label.unwrap_or(found.name))
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i hledĂˇnĂ­ verze pro zĂˇstupce.", err))??;

    let path = tokio::task::spawn_blocking(move || {
        platform::create_desktop_shortcut(&version_id, &display_name)
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i vytvĂˇĹ™enĂ­ zĂˇstupce na ploĹˇe.", err))??;
    state.append_log(
        Some(&app),
        "info",
        &format!("VytvoĹ™en zĂˇstupce na ploĹˇe: {path}"),
    );
    Ok(path)
}

#[tauri::command]
async fn export_config_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    dest_path: String,
) -> Result<(), AppError> {
    let mut cfg = read_config_clone(&state)?;
    cfg.dev_repo_path = None;
    cfg.custom_browser_path = None;
    let json = serde_json::to_string_pretty(&cfg)
        .map_err(|err| AppError::io("NepodaĹ™ilo se serializovat konfiguraci.", err))?;
    let dest = PathBuf::from(dest_path.trim());
    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        let mut f = fs::File::create(&dest)
            .map_err(|err| AppError::io("NepodaĹ™ilo se uloĹľit export konfigurace.", err))?;
        f.write_all(json.as_bytes())
            .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat export konfigurace.", err))?;
        f.sync_all()
            .map_err(|err| AppError::io("NepodaĹ™ilo se synchronizovat export konfigurace.", err))?;
        Ok(())
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i exportu konfigurace.", err))??;

    state.append_log(Some(&app), "info", "ExportovĂˇna konfigurace launcheru.");
    Ok(())
}

#[tauri::command]
async fn import_config_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    source_path: String,
) -> Result<LauncherConfig, AppError> {
    let src = PathBuf::from(source_path.trim());
    let mut next_cfg: LauncherConfig = tokio::task::spawn_blocking(move || -> Result<LauncherConfig, AppError> {
        let raw = fs::read_to_string(&src)
            .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st soubor konfigurace.", err))?;
        let parsed: LauncherConfig = serde_json::from_str(raw.trim_start_matches('\u{FEFF}'))
            .map_err(|err| AppError::invalid_input("Soubor konfigurace nenĂ­ platnĂ˝ JSON.", err.to_string()))?;
        config::validate_config(&parsed)?;
        Ok(parsed)
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ importovanĂ© konfigurace.", err))??;

    let current = read_config_clone(&state)?;
    if next_cfg
        .dev_repo_path
        .as_deref()
        .is_some_and(|p| !Path::new(p).is_dir())
    {
        next_cfg.dev_repo_path = current.dev_repo_path.clone();
    }
    // Consent to delete builds belongs to this library, not to an imported file.
    next_cfg.branch_cleanup_confirmed = current.branch_cleanup_confirmed;

    save_config_atomic(&state.config_path, &next_cfg)?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = next_cfg.clone();
    }
    if current.active_source != next_cfg.active_source || current.port != next_cfg.port {
        flush_active_play_session(&state, Some(&app));
        let mut srv_guard = state.server.lock().await;
        if let Some(handle) = srv_guard.take() {
            handle.stop().await;
        }
    }
    state.append_log(Some(&app), "info", "ImportovĂˇna konfigurace launcheru.");
    Ok(next_cfg)
}

#[tauri::command]
async fn read_benchmark_json_cmd(path: String) -> Result<serde_json::Value, AppError> {
    let p = PathBuf::from(path.trim());
    tokio::task::spawn_blocking(move || benchmarks::read_benchmark_json(&p))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ benchmarku.", err))?
}

#[tauri::command]
async fn list_benchmarks_cmd(
    state: State<'_, AppState>,
) -> Result<Vec<benchmarks::SavedBenchmarkRun>, AppError> {
    let dir = state.app_data_dir.join("benchmarks");
    tokio::task::spawn_blocking(move || benchmarks::list_saved_benchmarks(&dir))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i naÄŤĂ­tĂˇnĂ­ historie benchmarkĹŻ.", err))?
}

#[tauri::command]
async fn save_benchmark_cmd(
    state: State<'_, AppState>,
    label: String,
    version_tag: Option<String>,
    data: serde_json::Value,
) -> Result<benchmarks::SavedBenchmarkRun, AppError> {
    let dir = state.app_data_dir.join("benchmarks");
    tokio::task::spawn_blocking(move || {
        benchmarks::save_benchmark_run(&dir, label, version_tag, data)
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i uklĂˇdĂˇnĂ­ benchmarku.", err))?
}

#[tauri::command]
async fn delete_benchmark_cmd(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    let dir = state.app_data_dir.join("benchmarks");
    tokio::task::spawn_blocking(move || benchmarks::delete_saved_benchmark(&dir, &id))
        .await
        .map_err(|err| AppError::io("Chyba pĹ™i mazĂˇnĂ­ benchmarku.", err))?
}

#[tauri::command]
async fn open_folder(state: State<'_, AppState>, target: String) -> Result<(), AppError> {
    let path = match target.as_str() {
        "data" => state.app_data_dir.clone(),
        "backups" => state.backups_dir(),
        "versions" => state.versions_dir(),
        "gitCache" => state.git_cache_dir(),
        "browserProfiles" => {
            let p = state.app_data_dir.join("browser-profiles");
            fs::create_dir_all(&p).map_err(|err| {
                AppError::io("NepodaĹ™ilo se pĹ™ipravit sloĹľku profilĹŻ prohlĂ­ĹľeÄŤe.", err)
            })?;
            p
        }
        "isolatedProfile" => {
            let p = state.isolated_profile_dir();
            fs::create_dir_all(&p).map_err(|err| {
                AppError::io("NepodaĹ™ilo se pĹ™ipravit sloĹľku oddÄ›lenĂ©ho profilu.", err)
            })?;
            p
        }
        "devRepo" => {
            let cfg = read_config_clone(&state)?;
            let raw = cfg.dev_repo_path.ok_or_else(|| {
                AppError::not_found(
                    "Cesta k dev repozitĂˇĹ™i nenĂ­ nastavena.",
                    "devRepoPath is None",
                )
            })?;
            PathBuf::from(raw)
        }
        other => {
            return Err(AppError::invalid_input(
                "NeznĂˇmĂ˝ cĂ­l pro otevĹ™enĂ­ sloĹľky.",
                other.to_string(),
            ));
        }
    };
    platform::open_in_file_manager(&path)
}

fn validate_open_release_url(raw_url: &str) -> Result<String, AppError> {
    let trimmed = raw_url.trim();
    if !is_allowed_tideland_github_url(trimmed) {
        return Err(AppError::invalid_input(
            "OtevĂ­rĂˇnĂ­ odkazĹŻ je omezeno na repozitĂˇĹ™e rsvora-bit/Tideland a rsvora-bit/Tideland-Launcher.",
            raw_url.to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

#[tauri::command]
async fn open_release_url(app: AppHandle, url: String) -> Result<(), AppError> {
    let validated = validate_open_release_url(&url)?;

    app.opener()
        .open_url(&validated, None::<&str>)
        .map_err(|err| {
            AppError::io("NepodaĹ™ilo se otevĹ™Ă­t strĂˇnku release v prohlĂ­ĹľeÄŤi.", err)
        })
}

#[tauri::command]
async fn get_hero_backdrop(state: State<'_, AppState>) -> Result<Option<String>, AppError> {
    let cfg = read_config_clone(&state)?;
    let mut candidates: Vec<PathBuf> = Vec::new();

    if cfg.active_source == "dev" && !cfg.friend_mode {
        if let Some(repo) = cfg
            .dev_repo_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let root = PathBuf::from(repo);
            candidates.push(
                root.join("dist")
                    .join("assets")
                    .join("world-art")
                    .join("ui-v19")
                    .join("coast.webp"),
            );
            candidates.push(root.join("dist").join("assets").join("coast.webp"));
            candidates.push(
                root.join("public")
                    .join("assets")
                    .join("world-art")
                    .join("ui-v19")
                    .join("coast.webp"),
            );
            candidates.push(root.join("public").join("assets").join("coast.webp"));
            candidates.push(root.join("public").join("coast.webp"));
        }
    } else if let Some(version_id) = cfg.active_source.strip_prefix("version:") {
        if config::is_safe_identifier(version_id) {
            let dist = state.versions_dir().join(version_id).join("dist");
            candidates.push(
                dist.join("assets")
                    .join("world-art")
                    .join("ui-v19")
                    .join("coast.webp"),
            );
            candidates.push(dist.join("assets").join("coast.webp"));
            candidates.push(dist.join("coast.webp"));
        }
    }

    tokio::task::spawn_blocking(move || {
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
            if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
                let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
                return Ok(Some(format!("data:image/webp;base64,{encoded}")));
            }
        }
        Ok(None)
    })
    .await
    .map_err(|err| AppError::io("Chyba pĹ™i naÄŤĂ­tĂˇnĂ­ pozadĂ­.", err))?
}

#[tauri::command]
async fn fetch_diff_preview(url: String) -> Result<String, AppError> {
    versions::fetch_trusted_diff_preview(&url).await
}

#[tauri::command]
async fn get_logs(state: State<'_, AppState>) -> Result<Vec<LogEntry>, AppError> {
    let guard = state
        .logs
        .lock()
        .map_err(|_| AppError::new("LOCK_ERROR", "Chyba ÄŤtenĂ­ logĹŻ.", "Mutex poisoned"))?;
    Ok(guard.entries.iter().cloned().collect())
}

#[tauri::command]
fn parse_release_notes(tag: String, body: String) -> StructuredChangelog {
    preview_release_notes(&tag, &body)
}

#[tauri::command]
async fn clear_logs(state: State<'_, AppState>) -> Result<(), AppError> {
    let mut guard = state
        .logs
        .lock()
        .map_err(|_| AppError::new("LOCK_ERROR", "Chyba mazĂˇnĂ­ logĹŻ.", "Mutex poisoned"))?;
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
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
            if let Some(launch_arg) = args.iter().find_map(|a| a.strip_prefix("--launch=")) {
                let raw_target = launch_arg.to_string();
                let app_handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    let st = app_handle.state::<AppState>();
                    if let Ok(mut cfg) = read_config_clone(&st) {
                        if let Some(valid) = validate_launch_target(&raw_target, cfg.friend_mode) {
                            cfg.active_source = valid;
                            let _ = save_config_atomic(&st.config_path, &cfg);
                            if let Ok(mut g) = st.config.lock() {
                                *g = cfg.clone();
                            }
                            let _ = launch_resolved_game(&app_handle, &st, &cfg).await;
                        }
                    }
                });
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(initial_state)
        .setup(|app| {
            let show_item = MenuItemBuilder::with_id("tray_show", "OtevĹ™Ă­t Tideland Launcher").build(app)?;
            let play_item = MenuItemBuilder::with_id("tray_play", "Spustit poslednĂ­ verzi").build(app)?;
            let stop_item = MenuItemBuilder::with_id("tray_stop", "Zastavit HTTP server").build(app)?;
            let quit_item = MenuItemBuilder::with_id("tray_quit", "UkonÄŤit launcher").build(app)?;
            let menu = MenuBuilder::new(app)
                .items(&[&show_item, &play_item, &stop_item, &quit_item])
                .build()?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Tideland Launcher")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "tray_show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "tray_play" => {
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = app_handle.state::<AppState>();
                            if let Ok(cfg) = read_config_clone(&st) {
                                let _ = launch_resolved_game(&app_handle, &st, &cfg).await;
                            }
                        });
                    }
                    "tray_stop" => {
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = app_handle.state::<AppState>();
                            flush_active_play_session(&st, Some(&app_handle));
                            let mut srv = st.server.lock().await;
                            if let Some(handle) = srv.take() {
                                handle.stop().await;
                            }
                        });
                    }
                    "tray_quit" => {
                        let st = app.state::<AppState>();
                        st.quitting.store(true, Ordering::SeqCst);
                        app.exit(0);
                    }
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app);

            let args: Vec<String> = std::env::args().collect();
            let preset_arg = args.iter().find_map(|a| a.strip_prefix("--preset=").map(str::to_string));
            let launch_arg = args.iter().find_map(|a| a.strip_prefix("--launch=").map(str::to_string));
            let serve_only = args.iter().any(|a| a == "--serve-only");

            if preset_arg.is_some() || launch_arg.is_some() || serve_only {
                let app_handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let st = app_handle.state::<AppState>();
                    let Ok(mut cfg) = read_config_clone(&st) else {
                        if serve_only {
                            std::process::exit(1);
                        }
                        return;
                    };

                    if let Some(pid) = preset_arg {
                        if let Some(preset) = cfg.launch_presets.iter().find(|p| p.id == pid).cloned() {
                            cfg.port = preset.port;
                            cfg.default_profile_id = preset.profile_id.clone();
                            cfg.profile_mode = if preset.profile_id == "system" {
                                crate::config::ProfileMode::System
                            } else {
                                crate::config::ProfileMode::Isolated
                            };
                            cfg.benchmark_unbounded_fps = preset.benchmark_unbounded_fps;
                            cfg.benchmark_disable_vsync = preset.benchmark_disable_vsync;
                            cfg.benchmark_window_size = preset.benchmark_window_size;
                            cfg.friend_mode = preset.friend_mode;
                            cfg.developer_mode = preset.developer_mode;
                            let _ = save_config_atomic(&st.config_path, &cfg);
                            if let Ok(mut g) = st.config.lock() {
                                *g = cfg.clone();
                            }
                        } else if serve_only {
                            eprintln!("INVALID_INPUT: Preset '{pid}' nebyl nalezen.");
                            std::process::exit(2);
                        }
                    }

                    if let Some(target) = launch_arg {
                        if let Some(valid) = validate_launch_target(&target, cfg.friend_mode) {
                            cfg.active_source = valid;
                            let _ = save_config_atomic(&st.config_path, &cfg);
                            if let Ok(mut g) = st.config.lock() {
                                *g = cfg.clone();
                            }
                            if !serve_only {
                                let _ = launch_resolved_game(&app_handle, &st, &cfg).await;
                            }
                        } else if serve_only {
                            eprintln!("INVALID_INPUT: NeplatnĂ˝ cĂ­l --launch={target}");
                            std::process::exit(2);
                        }
                    }

                    if serve_only {
                        match ensure_server_running_inner(&app_handle, &st, &cfg).await {
                            Ok((srv, _port)) => {
                                let payload = serde_json::json!({
                                    "port": srv.port,
                                    "url": srv.url,
                                    "pid": std::process::id(),
                                    "sourceId": srv.source_id,
                                });
                                println!("{payload}");
                            }
                            Err(err) => {
                                eprintln!("{}: {}", err.code, err.message);
                                let code = match err.code.as_str() {
                                    "PORT_IN_USE" => 10,
                                    "CHECKSUM_MISMATCH" => 11,
                                    "BUILD_FAILED" => 12,
                                    "INVALID_INPUT" => 2,
                                    _ => 1,
                                };
                                std::process::exit(code);
                            }
                        }
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Must be handled here: by the time of `ExitRequested` the window no longer exists.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let minimize_to_tray = state
                    .config
                    .lock()
                    .map(|c| c.minimize_to_tray_on_close)
                    .unwrap_or(false);
                if minimize_to_tray && !state.quitting.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_launcher_snapshot,
            update_config,
            select_dev_repo,
            refresh_dev_status,
            trigger_dev_build,
            cancel_build,
            list_remote_branches_cmd,
            check_updates_cmd,
            can_update_launcher_cmd,
            check_signed_launcher_update_cmd,
            install_signed_launcher_update_cmd,
            build_branch_snapshot_cmd,
            build_tag_snapshot_cmd,
            start_server_only,
            stop_server,
            launch_game,
            list_versions_cmd,
            import_zip_version,
            set_version_pinned_cmd,
            update_version_meta_cmd,
            cleanup_unpinned_versions_cmd,
            preview_branch_cleanup_cmd,
            confirm_branch_cleanup_cmd,
            fetch_github_releases_cmd,
            download_github_release_cmd,
            delete_version_cmd,
            verify_version_integrity_cmd,
            create_baseline_manifest_cmd,
            reinstall_version_cmd,
            uninstall_version_cmd,
            clear_git_cache_cmd,
            list_backups_cmd,
            import_backup_cmd,
            compare_versions_cmd,
            export_version_bundle_cmd,
            import_version_bundle_cmd,
            validate_data_dir_cmd,
            export_logs_cmd,
            set_backup_label_cmd,
            export_backup_cmd,
            delete_backup_cmd,
            read_benchmark_json_cmd,
            list_benchmarks_cmd,
            save_benchmark_cmd,
            delete_benchmark_cmd,
            export_diagnostics_cmd,
            create_desktop_shortcut_cmd,
            export_config_cmd,
            import_config_cmd,
            open_folder,
            open_release_url,
            get_hero_backdrop,
            fetch_diff_preview,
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
        RunEvent::ExitRequested { .. } => {
            let state = app_handle.state::<AppState>();
            flush_active_play_session(&state, None);
            let srv = state.server.clone();
            tauri::async_runtime::block_on(async move {
                if let Some(handle) = srv.lock().await.take() {
                    handle.stop().await;
                }
            });
        }
        // Clicking the Dock icon brings back a window hidden to the menu bar.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => {
            if let Some(win) = app_handle.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }
        RunEvent::Exit => {
            let state = app_handle.state::<AppState>();
            state.close_isolated_browsers();
            flush_active_play_session(&state, None);
            let srv = state.server.clone();
            let build = state.active_build.clone();
            tauri::async_runtime::block_on(async move {
                if let Some(handle) = srv.lock().await.take() {
                    handle.stop().await;
                }
                let _ = cancel_dev_build(&build).await;
            });
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_launcher_operations_coexist_but_updater_requires_exclusive_access() {
        let lock = AsyncRwLock::new(());
        let first_operation = try_launcher_operation_guard(&lock).expect("first operation guard");
        let second_operation = try_launcher_operation_guard(&lock).expect("second operation guard");
        assert!(try_launcher_update_guard(&lock).is_err());

        drop(first_operation);
        drop(second_operation);
        let update = try_launcher_update_guard(&lock).expect("exclusive update guard");
        assert!(try_launcher_operation_guard(&lock).is_err());
        drop(update);
        assert!(try_launcher_operation_guard(&lock).is_ok());
    }
    use tempfile::tempdir;

    #[test]
    fn sanitize_path_orders_longest_prefixes_first_and_only_replaces_username_segments() {
        let input = r"Chyba v C:\Users\dev\AppData\Local\TidelandLauncher a C:\Users\Dev\work\dev\dist (dev build)";
        let sanitized = sanitize_path_str_with(
            input,
            Some(r"C:\Users\dev\AppData\Local"),
            Some(r"C:\Users\dev\AppData\Roaming"),
            Some(r"C:\Users\dev"),
            Some("dev"),
        );

        assert!(sanitized.contains("<LOCALAPPDATA>\\TidelandLauncher"));
        assert!(sanitized.contains("<USERPROFILE>\\work\\<USER>\\dist"));
        assert!(sanitized.contains("(dev build)"));
        assert!(!sanitized.contains(r"C:\Users\dev"));
        assert!(!sanitized.contains(r"C:\Users\Dev"));
    }

    #[test]
    fn sanitize_unix_paths_hides_home_and_username() {
        let out = sanitize_unix_paths(
            "Chyba v /Users/roman/Library/Application Support/TidelandLauncher a /Volumes/roman/x",
            Some("/Users/roman/"),
            Some("roman"),
        );
        assert_eq!(
            out,
            "Chyba v <HOME>/Library/Application Support/TidelandLauncher a /Volumes/<USER>/x"
        );
    }

    #[test]
    fn open_release_url_rejects_prefix_lookalikes() {
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/Tideland/releases/tag/v0.20.0"
        )
        .is_ok());
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/Tideland-Launcher/releases/latest"
        )
        .is_ok());
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.7.0/Tideland.Launcher_0.7.0_universal.dmg"
        )
        .is_ok());
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/TidelandEvil"
        )
        .is_err());
        assert!(validate_open_release_url(
            "https://github.com/rsvora-bit/TidelandEvil/releases"
        )
        .is_err());
        assert!(validate_open_release_url(
            "https://user:pass@github.com/rsvora-bit/Tideland"
        )
        .is_err());
    }

    #[test]
    fn friend_mode_blocks_dev_source_but_allows_installed_version() {
        let dir = tempdir().expect("tempdir");
        let versions_dir = dir.path().join("versions");
        let vdir = versions_dir.join("main-abc1234");
        fs::create_dir_all(vdir.join("dist")).expect("mkdir");
        fs::write(vdir.join("dist").join("index.html"), "<html>ok</html>").expect("index");
        fs::write(
            vdir.join("meta.json"),
            r#"{"id":"main-abc1234","name":"Main","version":"0.20.0","source":"branch","installedAt":"2026-12-28 12:00:00","sizeBytes":15,"branch":"main"}"#,
        )
        .expect("meta");

        let blocked_cfg = LauncherConfig {
            active_source: "dev".to_string(),
            friend_mode: true,
            ..LauncherConfig::default()
        };
        let err = resolve_active_source_dirs(&versions_dir, &blocked_cfg)
            .expect_err("friend mode must reject dev source");
        assert_eq!(err.code, "INVALID_INPUT");

        let allowed_cfg = LauncherConfig {
            active_source: "version:main-abc1234".to_string(),
            friend_mode: true,
            ..LauncherConfig::default()
        };
        let resolved = resolve_active_source_dirs(&versions_dir, &allowed_cfg)
            .expect("friend mode must allow installed version");
        assert_eq!(resolved.0, "version:main-abc1234");
    }
}

```

### T:\Tideland-Launcher\src-tauri\src\main.rs
```
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tideland_launcher_lib::run();
}

```

### T:\Tideland-Launcher\src-tauri\src\platform.rs
```
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{PoisonError, RwLock};

/// One version for every platform.
pub const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// macOS cannot create a socket that is close-on-exec from the start. A process spawned between
/// `socket()` and `fcntl(FD_CLOEXEC)` inherits the listener and keeps the port busy until it exits.
/// Spawning holds this lock for reading, creating a listener holds it for writing.
static SPAWN_LOCK: RwLock<()> = RwLock::new(());

pub fn spawn_guarded(cmd: &mut Command) -> std::io::Result<Child> {
    let _guard = SPAWN_LOCK.read().unwrap_or_else(PoisonError::into_inner);
    cmd.spawn()
}

pub fn spawn_tokio_guarded(
    cmd: &mut tokio::process::Command,
) -> std::io::Result<tokio::process::Child> {
    let _guard = SPAWN_LOCK.read().unwrap_or_else(PoisonError::into_inner);
    cmd.spawn()
}

/// Like `Command::output`, but only the spawn itself holds the lock.
pub fn output_guarded(cmd: &mut Command) -> std::io::Result<Output> {
    spawn_guarded(cmd.stdout(Stdio::piped()).stderr(Stdio::piped()))?.wait_with_output()
}

pub fn bind_listener_guarded(addr: SocketAddr) -> std::io::Result<TcpListener> {
    let _guard = SPAWN_LOCK.write().unwrap_or_else(PoisonError::into_inner);
    TcpListener::bind(addr)
}

#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserDetection {
    pub chrome_path: Option<String>,
    pub edge_path: Option<String>,
    #[serde(default)]
    pub brave_path: Option<String>,
    #[serde(default)]
    pub arc_path: Option<String>,
    #[serde(default)]
    pub safari_path: Option<String>,
    pub platform: String,
    pub stage_note: Option<String>,
}

pub fn configure_hidden_std_command(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Own process group, so `kill_process_tree` can signal the whole tree at once.
        cmd.process_group(0);
    }
    #[cfg(target_os = "macos")]
    cmd.env("PATH", macos::tool_search_path());
}

pub fn configure_git_std_command(cmd: &mut Command) {
    configure_hidden_std_command(cmd);
    cmd.env("GIT_TERMINAL_PROMPT", "0");
}

pub fn disk_space_info(path: &Path) -> (Option<u64>, Option<u64>) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;

        #[link(name = "kernel32")]
        extern "system" {
            fn GetDiskFreeSpaceExW(
                lpDirectoryName: *const u16,
                lpFreeBytesAvailableToCaller: *mut u64,
                lpTotalNumberOfBytes: *mut u64,
                lpTotalNumberOfFreeBytes: *mut u64,
            ) -> i32;
        }

        let target = if path.exists() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        let mut wide: Vec<u16> = target.as_os_str().encode_wide().collect();
        wide.push(0);

        let mut free_avail: u64 = 0;
        let mut total_bytes: u64 = 0;
        let mut total_free: u64 = 0;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free_avail,
                &mut total_bytes,
                &mut total_free,
            )
        };
        if ok != 0 {
            (Some(free_avail), Some(total_bytes))
        } else {
            (None, None)
        }
    }

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;

        let target = path.ancestors().find(|p| p.exists()).unwrap_or(path);
        let Ok(c_path) = std::ffi::CString::new(target.as_os_str().as_bytes()) else {
            return (None, None);
        };
        let mut stats = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
        // SAFETY: `c_path` is NUL-terminated and `stats` is a valid, zero-initialized out pointer.
        let stats = unsafe {
            if libc::statvfs(c_path.as_ptr(), stats.as_mut_ptr()) != 0 {
                return (None, None);
            }
            stats.assume_init()
        };
        // Field widths differ between macOS (u32) and Linux (u64).
        #[allow(clippy::unnecessary_cast)]
        let (unit, avail, total) = (
            stats.f_frsize as u64,
            stats.f_bavail as u64,
            stats.f_blocks as u64,
        );
        (
            Some(avail.saturating_mul(unit)),
            Some(total.saturating_mul(unit)),
        )
    }
}

pub fn create_desktop_shortcut(version_id: &str, display_name: &str) -> Result<String, AppError> {
    if !crate::config::is_safe_identifier(version_id) {
        return Err(AppError::invalid_input(
            "NeplatnĂ˝ identifikĂˇtor verze pro zĂˇstupce.",
            version_id.to_string(),
        ));
    }
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe().map_err(|err| {
            AppError::io("NepodaĹ™ilo se zjistit cestu ke spustitelnĂ©mu souboru launcheru.", err)
        })?;
        let safe_file: String = display_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let lnk_name = format!("Tideland - {}.lnk", safe_file.trim());

        let ps_script = "$desktop = [Environment]::GetFolderPath('Desktop'); if (-not $desktop) { throw 'Desktop path unavailable' }; $lnk = Join-Path $desktop $env:TL_SHORTCUT_NAME; $w = New-Object -ComObject WScript.Shell; $s = $w.CreateShortcut($lnk); $s.TargetPath = $env:TL_SHORTCUT_EXE; $s.Arguments = $env:TL_SHORTCUT_ARGS; $s.Description = $env:TL_SHORTCUT_DESC; $s.Save(); Write-Output $lnk";
        let mut cmd = Command::new("powershell.exe");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", ps_script])
            .env("TL_SHORTCUT_NAME", &lnk_name)
            .env("TL_SHORTCUT_EXE", &exe)
            .env("TL_SHORTCUT_ARGS", format!("--launch=version:{version_id}"))
            .env("TL_SHORTCUT_DESC", format!("Spustit Tideland ({display_name})"));
        configure_hidden_std_command(&mut cmd);

        let out = cmd.output().map_err(|err| {
            AppError::io("NepodaĹ™ilo se spustit PowerShell pro vytvoĹ™enĂ­ zĂˇstupce.", err)
        })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(AppError::io(
                "VytvoĹ™enĂ­ zĂˇstupce na ploĹˇe selhalo.",
                std::io::Error::other(stderr),
            ));
        }
        let created = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(created)
    }

    #[cfg(target_os = "macos")]
    {
        macos::create_desktop_command(version_id, display_name)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = (version_id, display_name);
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "VytvĂˇĹ™enĂ­ zĂˇstupcĹŻ nenĂ­ na tĂ©to platformÄ› podporovĂˇno.",
            std::env::consts::OS,
        ))
    }
}

pub fn configure_hidden_tokio_command(cmd: &mut tokio::process::Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    cmd.process_group(0);
    #[cfg(target_os = "macos")]
    cmd.env("PATH", macos::tool_search_path());
}

pub fn app_data_root() -> Result<PathBuf, AppError> {
    #[cfg(target_os = "windows")]
    {
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            let p = PathBuf::from(local_app_data);
            if !p.as_os_str().is_empty() {
                return Ok(p.join("TidelandLauncher"));
            }
        }
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            let p = PathBuf::from(profile);
            if !p.as_os_str().is_empty() {
                return Ok(p.join("AppData").join("Local").join("TidelandLauncher"));
            }
        }
        Err(AppError::new(
            "APP_DATA_UNAVAILABLE",
            "NepodaĹ™ilo se urÄŤit sloĹľku %LOCALAPPDATA% pro uloĹľenĂ­ dat launcheru.",
            "Neither LOCALAPPDATA nor USERPROFILE environment variable is set.",
        ))
    }

    #[cfg(target_os = "macos")]
    {
        macos::home_dir()
            .map(|home| macos::app_data_root_in(&home))
            .ok_or_else(|| {
                AppError::new(
                    "APP_DATA_UNAVAILABLE",
                    "NepodaĹ™ilo se urÄŤit domovskou sloĹľku pro uloĹľenĂ­ dat launcheru.",
                    "HOME environment variable is not set to an absolute path.",
                )
            })
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "Tento operaÄŤnĂ­ systĂ©m zatĂ­m nenĂ­ podporovĂˇn.",
            std::env::consts::OS,
        ))
    }
}

pub fn open_in_file_manager(path: &Path) -> Result<(), AppError> {
    if !path.exists() {
        return Err(AppError::not_found(
            "CĂ­lovĂˇ sloĹľka neexistuje.",
            path.display().to_string(),
        ));
    }

    #[cfg(target_os = "windows")]
    {
        let target = if path.is_file() {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        Command::new("explorer.exe")
            .arg(target)
            .spawn()
            .map_err(|err| {
                AppError::io("NepodaĹ™ilo se otevĹ™Ă­t sloĹľku v PrĹŻzkumnĂ­ku Windows.", err)
            })?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let target = if path.is_file() {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        macos::run_open(
            &[target.as_os_str()],
            "NepodaĹ™ilo se otevĹ™Ă­t sloĹľku ve Finderu.",
        )
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = path;
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "OtevĹ™enĂ­ sprĂˇvce souborĹŻ nenĂ­ na tĂ©to platformÄ› implementovĂˇno.",
            std::env::consts::OS,
        ))
    }
}

pub fn detect_browsers() -> Result<BrowserDetection, AppError> {
    #[cfg(target_os = "windows")]
    {
        let mut chrome_candidates: Vec<PathBuf> = Vec::new();
        let mut edge_candidates: Vec<PathBuf> = Vec::new();

        for env_key in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(env_key) {
                let root = PathBuf::from(base);
                chrome_candidates.push(root.join("Google").join("Chrome").join("Application").join("chrome.exe"));
                edge_candidates.push(root.join("Microsoft").join("Edge").join("Application").join("msedge.exe"));
            }
        }

        let chrome_path = chrome_candidates
            .into_iter()
            .find(|p| p.is_file())
            .map(|p| p.to_string_lossy().to_string());
        let edge_path = edge_candidates
            .into_iter()
            .find(|p| p.is_file())
            .map(|p| p.to_string_lossy().to_string());

        Ok(BrowserDetection {
            chrome_path,
            edge_path,
            brave_path: None,
            arc_path: None,
            safari_path: None,
            platform: "windows".to_string(),
            stage_note: None,
        })
    }

    #[cfg(target_os = "macos")]
    {
        Ok(macos::detect_browsers_in(&macos::application_dirs()))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Ok(BrowserDetection {
            chrome_path: None,
            edge_path: None,
            brave_path: None,
            arc_path: None,
            safari_path: None,
            platform: std::env::consts::OS.to_string(),
            stage_note: Some("NepodporovanĂˇ platforma.".to_string()),
        })
    }
}

pub fn npm_executable() -> Result<&'static str, AppError> {
    #[cfg(target_os = "windows")]
    {
        Ok("npm.cmd")
    }

    #[cfg(target_os = "macos")]
    {
        // Fail before the build starts: apps opened from Finder do not inherit the shell PATH.
        if macos::find_in_path(&macos::tool_search_path(), "npm").is_none() {
            return Err(AppError::not_found(
                "Node.js nebyl nalezen. Nainstalujte Node.js 20 nebo novÄ›jĹˇĂ­ z nodejs.org a zkuste to znovu.",
                "npm not found in PATH, Homebrew, nvm, fnm, Volta, asdf or mise directories",
            ));
        }
        Ok("npm")
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "SpuĹˇtÄ›nĂ­ npm buildu nenĂ­ na tĂ©to platformÄ› podporovĂˇno.",
            std::env::consts::OS,
        ))
    }
}

pub fn kill_process_tree(pid: u32) -> Result<(), AppError> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("taskkill.exe");
        cmd.args(["/PID", &pid.to_string(), "/T", "/F"]);
        configure_hidden_std_command(&mut cmd);
        let output = cmd.output().map_err(|err| {
            AppError::io("NepodaĹ™ilo se ukonÄŤit strom procesĹŻ buildu.", err)
        })?;
        if output.status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        // Process may already have exited right before taskkill ran.
        // Exit code 128 on Windows taskkill indicates the target PID no longer exists (locale-independent).
        if output.status.code() == Some(128)
            || stderr.contains("not found")
            || stderr.contains("nebyl nalezen")
        {
            return Ok(());
        }
        Err(AppError::new(
            "PROCESS_KILL_FAILED",
            "NepodaĹ™ilo se ukonÄŤit bÄ›ĹľĂ­cĂ­ proces buildu.",
            if stderr.is_empty() {
                format!("taskkill exited with status {}", output.status)
            } else {
                stderr
            },
        ))
    }

    #[cfg(unix)]
    {
        kill_unix_process_group(pid)
    }
}

/// SIGTERM for the whole group, then SIGKILL for whatever is still alive after two seconds.
#[cfg(unix)]
fn kill_unix_process_group(pid: u32) -> Result<(), AppError> {
    const GRACE_STEPS: u32 = 40;
    const GRACE_STEP: std::time::Duration = std::time::Duration::from_millis(50);

    // `killpg(0 | 1)` would hit the launcher's own group or launchd.
    let Some(group) = i32::try_from(pid).ok().filter(|p| *p > 1) else {
        return Err(AppError::invalid_input(
            "NeplatnĂ© ÄŤĂ­slo procesu buildu.",
            format!("pid={pid}"),
        ));
    };

    // SAFETY: plain signal syscalls with a validated positive id.
    if unsafe { libc::killpg(group, libc::SIGTERM) } != 0 {
        let err = std::io::Error::last_os_error();
        return match err.raw_os_error() {
            // macOS reports EPERM for a group that only contains zombies.
            Some(libc::EPERM) => Ok(()),
            Some(libc::ESRCH) => {
                // Not a group leader (or already gone): signal the single process.
                request_process_quit(pid);
                Ok(())
            }
            _ => Err(AppError::new(
                "PROCESS_KILL_FAILED",
                "NepodaĹ™ilo se ukonÄŤit bÄ›ĹľĂ­cĂ­ proces buildu.",
                err.to_string(),
            )),
        };
    }

    for _ in 0..GRACE_STEPS {
        std::thread::sleep(GRACE_STEP);
        if unsafe { libc::killpg(group, 0) } != 0 {
            return Ok(());
        }
    }
    unsafe {
        libc::killpg(group, libc::SIGKILL);
    }
    Ok(())
}

/// Politely asks one process to quit. Windows keeps the v0.5.2 behavior and leaves the browser open.
pub fn request_process_quit(pid: u32) {
    #[cfg(unix)]
    if let Some(raw) = i32::try_from(pid).ok().filter(|p| *p > 1) {
        // SAFETY: plain signal syscall with a validated positive pid.
        unsafe {
            libc::kill(raw, libc::SIGTERM);
        }
    }
    #[cfg(not(unix))]
    let _ = pid;
}

/// Name of the npm command shown in logs.
pub const NPM_DISPLAY_NAME: &str = if cfg!(target_os = "windows") { "npm.cmd" } else { "npm" };

pub const GIT_MISSING_MESSAGE: &str = if cfg!(target_os = "macos") {
    "Git nenĂ­ v systĂ©mu nainstalovĂˇn. Pro prĂˇci s vÄ›tvemi spusĹĄte v TerminĂˇlu `xcode-select --install`, nebo pouĹľĂ­vejte lokĂˇlnĂ­ .zip buildy a GitHub Releases."
} else {
    "Git nenĂ­ v systĂ©mu nainstalovĂˇn. Pro prĂˇci s vÄ›tvemi nainstalujte Git pro Windows, nebo pouĹľĂ­vejte lokĂˇlnĂ­ .zip buildy a GitHub Releases."
};

/// On macOS `/usr/bin/git` is only a stub that opens an installer dialog until the
/// Command Line Tools exist, so it must not be started from a background check.
pub fn git_ready() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos::git_ready()
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[cfg(any(target_os = "macos", all(test, unix)))]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub mod macos;

#[cfg(all(test, unix))]
mod unix_tests {
    use super::*;

    #[test]
    fn kill_process_tree_stops_children_and_grandchildren() {
        let dir = tempfile::tempdir().expect("tempdir");
        let pid_file = dir.path().join("grandchild.pid");
        let mut cmd = Command::new("/bin/sh");
        // The parent ignores SIGTERM, which also exercises the SIGKILL fallback.
        cmd.args(["-c", "trap '' TERM; sleep 60 & echo $! > \"$OUT\"; while :; do wait; sleep 0.1; done"])
            .env("OUT", &pid_file)
            .stdout(Stdio::null());
        configure_hidden_std_command(&mut cmd);
        let mut child = spawn_guarded(&mut cmd).expect("spawn");

        let grandchild = (0..100)
            .find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(20));
                std::fs::read_to_string(&pid_file).ok()?.trim().parse::<i32>().ok()
            })
            .expect("grandchild pid");

        kill_process_tree(child.id()).expect("kill");
        assert!(!child.wait().expect("wait").success());
        let gone = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            let alive = unsafe { libc::kill(grandchild, 0) } == 0;
            let zombie = std::fs::read_to_string(format!("/proc/{grandchild}/stat"))
                .is_ok_and(|s| s.contains(") Z "));
            !alive || zombie
        });
        assert!(gone, "grandchild {grandchild} survived");
    }

    #[test]
    fn kill_process_tree_rejects_reserved_pids() {
        for pid in [0, 1, u32::MAX] {
            assert!(kill_process_tree(pid).is_err());
        }
    }

    #[test]
    fn disk_space_is_reported_even_for_a_missing_folder() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (free, total) = disk_space_info(&dir.path().join("a").join("b"));
        assert!(total.expect("total") >= free.expect("free"));
    }
}

```

### T:\Tideland-Launcher\src-tauri\src\server.rs
```
use crate::error::AppError;
use axum::body::Body;
use axum::extract::State;
use axum::http::{header, HeaderValue, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use chrono::Local;
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_util::io::ReaderStream;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub running: bool,
    pub port: Option<u16>,
    pub url: Option<String>,
    pub source_id: Option<String>,
    pub source_label: Option<String>,
    pub root_dir: Option<String>,
    pub started_at: Option<String>,
    #[serde(default)]
    pub browser_running: bool,
}

pub struct ServerHandle {
    pub port: u16,
    pub source_id: String,
    pub source_label: String,
    pub root_dir: PathBuf,
    pub started_at: String,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join_handle: Option<JoinHandle<()>>,
}

impl ServerHandle {
    pub fn status(&self) -> ServerStatus {
        ServerStatus {
            running: true,
            port: Some(self.port),
            url: Some(format!("http://127.0.0.1:{}/", self.port)),
            source_id: Some(self.source_id.clone()),
            source_label: Some(self.source_label.clone()),
            root_dir: Some(self.root_dir.to_string_lossy().to_string()),
            started_at: Some(self.started_at.clone()),
            browser_running: false,
        }
    }

    pub async fn stop(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.join_handle.take() {
            let mut handle = handle;
            if tokio::time::timeout(std::time::Duration::from_millis(500), &mut handle)
                .await
                .is_err()
            {
                handle.abort();
                let _ = handle.await;
            }
        }
    }
}

const PORT_BIND_ATTEMPTS: u32 = 5;
const PORT_BIND_PAUSE: std::time::Duration = std::time::Duration::from_millis(20);
const PORT_PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(200);

#[derive(Clone)]
struct ServerState {
    canonical_root: Arc<PathBuf>,
    port: u16,
    source_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathValidation {
    File(PathBuf),
    SpaFallback,
    NotFound,
    Forbidden,
    BadRequest,
}

/// Binds the game port. SO_REUSEADDR lets a loopback bind succeed on macOS even when another
/// program listens on 0.0.0.0, so a port that answers is treated as occupied first.
async fn try_bind_local_listener(addr: SocketAddr) -> std::io::Result<TcpListener> {
    let probe = tokio::time::timeout(PORT_PROBE_TIMEOUT, tokio::net::TcpStream::connect(addr)).await;
    if matches!(probe, Ok(Ok(_))) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AddrInUse,
            "another program is listening on this port",
        ));
    }
    let listener = crate::platform::bind_listener_guarded(addr)?;
    listener.set_nonblocking(true)?;
    TcpListener::from_std(listener)
}

/// A process that is just starting can hold a copy of the previous listener for a moment, until
/// the system closes it during exec. The short wait covers only that; another program keeps the
/// port longer and is still reported as PORT_IN_USE.
async fn bind_local_listener(addr: SocketAddr) -> std::io::Result<TcpListener> {
    for _ in 1..PORT_BIND_ATTEMPTS {
        match try_bind_local_listener(addr).await {
            Err(err) if err.kind() == std::io::ErrorKind::AddrInUse => {
                tokio::time::sleep(PORT_BIND_PAUSE).await;
            }
            result => return result,
        }
    }
    try_bind_local_listener(addr).await
}

pub async fn start_server(
    root_dir: PathBuf,
    port: u16,
    source_id: String,
    source_label: String,
) -> Result<ServerHandle, AppError> {
    if port < 1024 {
        return Err(AppError::invalid_input(
            "Port serveru musĂ­ bĂ˝t alespoĹ 1024.",
            format!("port={port}"),
        ));
    }

    if !root_dir.is_dir() {
        return Err(AppError::not_found(
            "SloĹľka s buildem hry neexistuje.",
            root_dir.display().to_string(),
        ));
    }

    let canonical_root = tokio::fs::canonicalize(&root_dir).await.map_err(|err| {
        AppError::io("NepodaĹ™ilo se zkanonikalizovat sloĹľku buildu.", err)
    })?;

    let index_file = canonical_root.join("index.html");
    if !index_file.is_file() {
        return Err(AppError::not_found(
            "Ve vybranĂ©m buildu chybĂ­ index.html. Nejprve projekt sestavte nebo vyberte platnou verzi.",
            index_file.display().to_string(),
        ));
    }

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = bind_local_listener(addr).await.map_err(|err| {
        if err.kind() == std::io::ErrorKind::AddrInUse {
            AppError::new(
                "PORT_IN_USE",
                format!(
                    "Port {port} je obsazen jinĂ˝m programem. ZavĹ™ete aplikaci na tomto portu nebo nastavte jinĂ˝ port."
                ),
                err.to_string(),
            )
        } else {
            AppError::io(
                format!("NepodaĹ™ilo se spustit lokĂˇlnĂ­ server na 127.0.0.1:{port}."),
                err,
            )
        }
    })?;

    let router = build_router(canonical_root.clone(), port, source_id.clone());
    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();

    let join_handle = tokio::spawn(async move {
        let server = axum::serve(listener, router).with_graceful_shutdown(async move {
            let _ = shutdown_rx.await;
        });
        let _ = server.await;
    });

    Ok(ServerHandle {
        port,
        source_id,
        source_label,
        root_dir: canonical_root,
        started_at: Local::now().format("%H:%M:%S").to_string(),
        shutdown_tx: Some(shutdown_tx),
        join_handle: Some(join_handle),
    })
}

pub fn build_router(canonical_root: PathBuf, port: u16, source_id: String) -> Router {
    let state = ServerState {
        canonical_root: Arc::new(canonical_root),
        port,
        source_id,
    };
    Router::new().fallback(serve_asset).with_state(state)
}

fn is_allowed_local_host(host_header: Option<&HeaderValue>, expected_port: u16) -> bool {
    let Some(raw) = host_header.and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let expected_ip = format!("127.0.0.1:{expected_port}");
    let expected_localhost = format!("localhost:{expected_port}");
    let trimmed = raw.trim();
    trimmed == expected_ip || trimmed.eq_ignore_ascii_case(&expected_localhost)
}

async fn serve_asset(State(state): State<ServerState>, req: Request<Body>) -> Response {
    if !is_allowed_local_host(req.headers().get(header::HOST), state.port) {
        return (StatusCode::FORBIDDEN, "403 Forbidden").into_response();
    }

    let method = req.method().clone();
    if method != Method::GET && method != Method::HEAD {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            "Metoda nenĂ­ podporovĂˇna.",
        )
            .into_response();
    }

    let raw_path = req.uri().path();
    let resolution = resolve_safe_request(&state.canonical_root, raw_path).await;

    let file_path = match resolution {
        PathValidation::File(p) => p,
        PathValidation::SpaFallback => state.canonical_root.join("index.html"),
        PathValidation::NotFound => {
            return (StatusCode::NOT_FOUND, "404 Not Found").into_response();
        }
        PathValidation::Forbidden => {
            return (StatusCode::FORBIDDEN, "403 Forbidden").into_response();
        }
        PathValidation::BadRequest => {
            return (StatusCode::BAD_REQUEST, "400 Bad Request").into_response();
        }
    };

    let canonical_target = match tokio::fs::canonicalize(&file_path).await {
        Ok(p) => p,
        Err(_) => return (StatusCode::NOT_FOUND, "404 Not Found").into_response(),
    };
    if !canonical_target.starts_with(state.canonical_root.as_ref()) {
        return (StatusCode::FORBIDDEN, "403 Forbidden").into_response();
    }

    let file = match tokio::fs::File::open(&canonical_target).await {
        Ok(f) => f,
        Err(_) => return (StatusCode::NOT_FOUND, "404 Not Found").into_response(),
    };

    let meta = file.metadata().await.ok();
    let size = meta.as_ref().map(|m| m.len());
    let mime = mime_for_path(&canonical_target);
    let is_html = canonical_target
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
        .unwrap_or(false);

    let etag = if !is_html {
        meta.as_ref().and_then(|m| compute_etag(m, &state.source_id))
    } else {
        None
    };

    if let Some(tag) = &etag {
        let if_none_match = req
            .headers()
            .get(header::IF_NONE_MATCH)
            .and_then(|v| v.to_str().ok());
        if let Some(header_val) = if_none_match {
            if etag_matches(header_val, tag) {
                let mut not_mod = Response::builder()
                    .status(StatusCode::NOT_MODIFIED)
                    .header(
                        header::CACHE_CONTROL,
                        HeaderValue::from_static("no-cache"),
                    )
                    .header(
                        header::X_CONTENT_TYPE_OPTIONS,
                        HeaderValue::from_static("nosniff"),
                    );
                if let Ok(etag_val) = HeaderValue::from_str(tag) {
                    not_mod = not_mod.header(header::ETAG, etag_val);
                }
                return not_mod
                    .body(Body::empty())
                    .unwrap_or_else(|_| StatusCode::NOT_MODIFIED.into_response());
            }
        }
    }

    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
        .header(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        );

    if is_html {
        builder = builder.header(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache, no-store, must-revalidate"),
        );
    } else {
        builder = builder.header(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        if let Some(tag) = &etag {
            if let Ok(etag_val) = HeaderValue::from_str(tag) {
                builder = builder.header(header::ETAG, etag_val);
            }
        }
    }

    if let Some(len) = size {
        builder = builder.header(header::CONTENT_LENGTH, len);
    }

    let body = if method == Method::HEAD {
        Body::empty()
    } else {
        let stream = ReaderStream::new(file);
        Body::from_stream(stream)
    };

    builder
        .body(body)
        .unwrap_or_else(|_| (StatusCode::INTERNAL_SERVER_ERROR, "500 Error").into_response())
}

pub async fn resolve_safe_request(canonical_root: &Path, raw_uri_path: &str) -> PathValidation {
    let lower_raw = raw_uri_path.to_ascii_lowercase();
    if raw_uri_path.contains('\\')
        || raw_uri_path.contains('\0')
        || lower_raw.contains("%5c")
        || lower_raw.contains("%00")
    {
        return PathValidation::Forbidden;
    }

    let decoded = match percent_decode_str(raw_uri_path).decode_utf8() {
        Ok(s) => s,
        Err(_) => return PathValidation::BadRequest,
    };

    if decoded.contains('\\') || decoded.contains('\0') {
        return PathValidation::Forbidden;
    }

    let trimmed = decoded.trim_start_matches('/');
    let mut segments: Vec<&str> = Vec::new();
    for seg in trimmed.split('/') {
        if seg.is_empty() {
            continue;
        }
        if seg == ".." || seg == "." || seg.contains(':') {
            return PathValidation::Forbidden;
        }
        segments.push(seg);
    }

    if segments.is_empty() {
        let root_index = canonical_root.join("index.html");
        return match tokio::fs::canonicalize(&root_index).await {
            Ok(p) if p.starts_with(canonical_root) && p.is_file() => PathValidation::File(p),
            _ => PathValidation::NotFound,
        };
    }

    let mut candidate = canonical_root.to_path_buf();
    for seg in &segments {
        candidate.push(seg);
    }

    if let Ok(meta) = tokio::fs::metadata(&candidate).await {
        if let Ok(canonical_target) = tokio::fs::canonicalize(&candidate).await {
            if !canonical_target.starts_with(canonical_root) {
                return PathValidation::Forbidden;
            }
            if meta.is_file() {
                return PathValidation::File(canonical_target);
            }
            if meta.is_dir() {
                let dir_index = canonical_target.join("index.html");
                if let Ok(canonical_idx) = tokio::fs::canonicalize(&dir_index).await {
                    if canonical_idx.starts_with(canonical_root) && canonical_idx.is_file() {
                        return PathValidation::File(canonical_idx);
                    }
                }
            }
        }
    }

    let last_segment = segments.last().copied().unwrap_or("");
    if has_file_extension(last_segment) {
        PathValidation::NotFound
    } else {
        PathValidation::SpaFallback
    }
}

fn has_file_extension(segment: &str) -> bool {
    segment.contains('.')
}

fn fnv1a_64(input: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in input {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn compute_etag(meta: &std::fs::Metadata, source_id: &str) -> Option<String> {
    let len = meta.len();
    let nanos = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let source_hash = fnv1a_64(source_id.as_bytes());
    Some(format!("\"{len:x}-{nanos:x}-{source_hash:x}\""))
}

fn etag_matches(header_val: &str, expected: &str) -> bool {
    let trimmed = header_val.trim();
    if trimmed == "*" {
        return true;
    }
    trimmed.split(',').any(|part| {
        let candidate = part.trim();
        let stripped = candidate.strip_prefix("W/").unwrap_or(candidate).trim();
        stripped == expected
    })
}

pub fn mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());

    match ext.as_deref() {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("glb") => "model/gltf-binary",
        Some("gltf") => "model/gltf+json",
        Some("ktx2") => "image/ktx2",
        Some("webp") => "image/webp",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ogg") => "audio/ogg",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;
    use tokio::net::TcpListener;

    /// Ports below the ephemeral ranges of Linux (32768+) and macOS (49152+), so that the
    /// system never hands them to a parallel test between a release and the next bind.
    fn find_free_port() -> u16 {
        use std::sync::atomic::{AtomicU16, Ordering};
        static NEXT: AtomicU16 = AtomicU16::new(0);
        let base = 21_000 + (std::process::id() % 100) as u16 * 100;
        (0..100)
            .map(|_| base + NEXT.fetch_add(1, Ordering::Relaxed) % 100)
            .find(|port| {
                crate::platform::bind_listener_guarded(SocketAddr::from(([127, 0, 0, 1], *port)))
                    .is_ok()
            })
            .expect("free port")
    }

    #[test]
    fn mime_table_matches_required_types() {
        assert_eq!(mime_for_path(Path::new("index.html")), "text/html; charset=utf-8");
        assert_eq!(
            mime_for_path(Path::new("main.mjs")),
            "application/javascript; charset=utf-8"
        );
        assert_eq!(mime_for_path(Path::new("app.js")), "application/javascript; charset=utf-8");
        assert_eq!(mime_for_path(Path::new("rapier.wasm")), "application/wasm");
        assert_eq!(mime_for_path(Path::new("tree.glb")), "model/gltf-binary");
        assert_eq!(mime_for_path(Path::new("coast.webp")), "image/webp");
        assert_eq!(
            mime_for_path(Path::new("manifest.json")),
            "application/json; charset=utf-8"
        );
    }

    #[tokio::test]
    async fn blocks_path_traversal_and_backslashes() {
        let dir = tempdir().expect("tempdir");
        let dist = dir.path().join("dist");
        fs::create_dir_all(&dist).expect("mkdir");
        fs::write(dist.join("index.html"), "<html>ok</html>").expect("write");
        fs::write(dir.path().join("secret.txt"), "secret").expect("write");

        let canonical_root = fs::canonicalize(&dist).expect("canon");

        assert_eq!(
            resolve_safe_request(&canonical_root, "/../secret.txt").await,
            PathValidation::Forbidden
        );
        assert_eq!(
            resolve_safe_request(&canonical_root, "/%2e%2e/secret.txt").await,
            PathValidation::Forbidden
        );
        assert_eq!(
            resolve_safe_request(&canonical_root, "/assets/%2e%2e%2f%2e%2e/secret.txt").await,
            PathValidation::Forbidden
        );
        assert_eq!(
            resolve_safe_request(&canonical_root, "/assets\\evil.txt").await,
            PathValidation::Forbidden
        );
        assert_eq!(
            resolve_safe_request(&canonical_root, "/assets%5cevil.txt").await,
            PathValidation::Forbidden
        );
    }

    #[tokio::test]
    async fn returns_404_for_missing_extension_and_spa_fallback_for_routes() {
        let dir = tempdir().expect("tempdir");
        let dist = dir.path().join("dist");
        fs::create_dir_all(dist.join("assets")).expect("mkdir");
        fs::write(dist.join("index.html"), "<html>spa</html>").expect("write");
        fs::write(dist.join("assets").join("tree.glb"), b"glTF").expect("write");

        let port = find_free_port();
        let handle = start_server(
            dist.clone(),
            port,
            "test".to_string(),
            "Test Build".to_string(),
        )
        .await
        .expect("start_server");

        let client = reqwest::Client::new();
        let base = format!("http://127.0.0.1:{port}");

        let glb_resp = client
            .get(format!("{base}/assets/tree.glb"))
            .send()
            .await
            .expect("glb");
        assert_eq!(glb_resp.status(), 200);
        assert_eq!(
            glb_resp
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("model/gltf-binary")
        );
        assert_eq!(
            glb_resp
                .headers()
                .get(reqwest::header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-cache")
        );
        let glb_etag = glb_resp
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|v| v.to_str().ok())
            .expect("ETag header on non-HTML asset")
            .to_string();

        let not_modified_resp = client
            .get(format!("{base}/assets/tree.glb"))
            .header(reqwest::header::IF_NONE_MATCH, &glb_etag)
            .send()
            .await
            .expect("304 check");
        assert_eq!(not_modified_resp.status(), 304);
        assert!(not_modified_resp.bytes().await.expect("bytes").is_empty());

        let stale_etag_resp = client
            .get(format!("{base}/assets/tree.glb"))
            .header(reqwest::header::IF_NONE_MATCH, "\"stale-version-etag\"")
            .send()
            .await
            .expect("stale etag");
        assert_eq!(stale_etag_resp.status(), 200);

        let missing_resp = client
            .get(format!("{base}/assets/missing.glb"))
            .send()
            .await
            .expect("missing");
        assert_eq!(missing_resp.status(), 404);

        // Use a raw TCP HTTP request so client URL normalization does not strip `/%2e%2e/`.
        {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .expect("raw connect");
            stream
                .write_all(
                    format!("GET /%2e%2e/secret.txt HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .await
                .expect("raw write");
            let mut raw_resp = String::new();
            stream.read_to_string(&mut raw_resp).await.expect("raw read");
            assert!(
                raw_resp.starts_with("HTTP/1.1 403"),
                "Expected 403 Forbidden for raw traversal, got: {raw_resp}"
            );
        }

        // Parallel asset fetching check (concurrent requests on tokio runtime)
        let mut set = tokio::task::JoinSet::new();
        for _ in 0..16 {
            let c = client.clone();
            let u = format!("{base}/assets/tree.glb");
            set.spawn(async move { c.get(u).send().await.expect("parallel get").status() });
        }
        while let Some(res) = set.join_next().await {
            assert_eq!(res.expect("join"), 200);
        }

        let spa_resp = client
            .get(format!("{base}/world/12"))
            .send()
            .await
            .expect("spa");
        assert_eq!(spa_resp.status(), 200);
        assert_eq!(
            spa_resp
                .headers()
                .get(reqwest::header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-cache, no-store, must-revalidate")
        );
        assert_eq!(spa_resp.text().await.expect("text"), "<html>spa</html>");

        handle.stop().await;

        // Binds like a real restart, which tolerates at most 80 ms.
        let rebound = bind_local_listener(SocketAddr::from(([127, 0, 0, 1], port))).await;
        assert!(rebound.is_ok(), "Port must be released after server stop: {rebound:?}");
    }

    #[tokio::test]
    async fn enforces_host_header_and_mixes_source_id_into_etag() {
        let dir = tempdir().expect("tempdir");
        let dist = dir.path().join("dist");
        fs::create_dir_all(dist.join("assets")).expect("mkdir");
        fs::write(dist.join("index.html"), "<html>v</html>").expect("write");
        let asset = dist.join("assets").join("ship.glb");
        fs::write(&asset, b"glb-bytes").expect("write asset");
        let meta = fs::metadata(&asset).expect("meta");

        let etag_a = compute_etag(&meta, "version:main-1").expect("etag a");
        let etag_b = compute_etag(&meta, "version:dev-2").expect("etag b");
        assert_ne!(etag_a, etag_b);

        let port = find_free_port();
        let handle = start_server(
            dist,
            port,
            "version:main-1".to_string(),
            "Main".to_string(),
        )
        .await
        .expect("start_server");

        {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .expect("connect");
            stream
                .write_all(
                    b"GET /assets/ship.glb HTTP/1.1\r\nHost: evil.example:4173\r\nConnection: close\r\n\r\n",
                )
                .await
                .expect("write");
            let mut raw = String::new();
            stream.read_to_string(&mut raw).await.expect("read");
            assert!(
                raw.starts_with("HTTP/1.1 403"),
                "Expected 403 Forbidden for non-localhost Host header, got: {raw}"
            );

            let mut local_stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .expect("connect localhost");
            local_stream
                .write_all(
                    format!("GET /assets/ship.glb HTTP/1.1\r\nHost: localhost:{port}\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .await
                .expect("write localhost");
            let mut ok_raw = String::new();
            local_stream.read_to_string(&mut ok_raw).await.expect("read localhost");
            assert!(
                ok_raw.starts_with("HTTP/1.1 200"),
                "Expected 200 OK for localhost:<port>, got: {ok_raw}"
            );
        }

        handle.stop().await;
    }

    #[tokio::test]
    async fn occupied_port_reports_port_in_use() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("index.html"), "ok").expect("write");
        let blocker = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = blocker.local_addr().expect("addr").port();
        let res = start_server(dir.path().to_path_buf(), port, "dev".into(), "Dev".into()).await;
        assert_eq!(res.err().map(|e| e.code).as_deref(), Some("PORT_IN_USE"));
    }

    #[tokio::test]
    async fn program_on_all_interfaces_reports_port_in_use() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("index.html"), "ok").expect("write");
        let blocker = TcpListener::bind("0.0.0.0:0").await.expect("bind");
        let port = blocker.local_addr().expect("addr").port();
        let res = start_server(dir.path().to_path_buf(), port, "dev".into(), "Dev".into()).await;
        assert_eq!(res.err().map(|e| e.code).as_deref(), Some("PORT_IN_USE"));
    }

    #[cfg(unix)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Restart {
        /// No protection, as before v0.6.0.
        Plain,
        /// Spawning and binding exclude each other.
        Lock,
        /// What the launcher does.
        Launcher,
    }

    /// Restarts a listener while other threads spawn processes. Returns (restarts, busy ports).
    #[cfg(unix)]
    fn restart_listener_while_spawning(mode: Restart, port: u16) -> (u32, u32) {
        use std::process::{Command, Stdio};
        use std::sync::atomic::{AtomicBool, Ordering};
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let bind = || match mode {
            Restart::Plain => std::net::TcpListener::bind(addr).is_ok(),
            Restart::Lock => crate::platform::bind_listener_guarded(addr).is_ok(),
            Restart::Launcher => runtime.block_on(async { bind_local_listener(addr).await.is_ok() }),
        };
        let stop = AtomicBool::new(false);
        let stop = &stop;
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(move || {
                    while !stop.load(Ordering::Relaxed) {
                        let mut cmd = Command::new("/bin/sleep");
                        cmd.arg("0.2").stdin(Stdio::null());
                        let mut children: Vec<_> = (0..8)
                            .filter_map(|_| match mode {
                                Restart::Plain => cmd.spawn().ok(),
                                _ => crate::platform::spawn_guarded(&mut cmd).ok(),
                            })
                            .collect();
                        for child in &mut children {
                            let _ = child.wait();
                        }
                    }
                });
            }
            let (mut restarts, mut busy) = (0, 0);
            let started = std::time::Instant::now();
            while started.elapsed() < std::time::Duration::from_secs(4) {
                restarts += 1;
                if !bind() {
                    busy += 1;
                }
            }
            stop.store(true, Ordering::Relaxed);
            (restarts, busy)
        })
    }

    #[cfg(unix)]
    #[test]
    fn spawned_processes_never_keep_the_port() {
        let (restarts, busy) =
            restart_listener_while_spawning(Restart::Launcher, find_free_port());
        assert!(restarts > 100, "only {restarts} restarts");
        assert_eq!(busy, 0, "{busy} of {restarts} restarts found the port busy");
    }

    /// Evidence, not a gate: shows what each protection contributes.
    #[cfg(unix)]
    #[test]
    #[ignore = "run with --ignored --nocapture"]
    fn measure_port_leaks_with_and_without_the_lock() {
        for mode in [Restart::Plain, Restart::Lock, Restart::Launcher] {
            let (restarts, busy) = restart_listener_while_spawning(mode, find_free_port());
            println!("PORT-LEAK {mode:?} restarts={restarts} busy={busy}");
        }
    }
}

```

### T:\Tideland-Launcher\src-tauri\src\versions.rs
```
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it transakÄŤnĂ­ soubor aktualizace.", err))?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|err| AppError::io("NepodaĹ™ilo se uloĹľit transakÄŤnĂ­ soubor aktualizace.", err))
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
                    AppError::io("NepodaĹ™ilo se vrĂˇtit pĹŻvodnĂ­ distribuci.", err)
                })?;
            }
            fs::rename(&old_dist, &target_dist)
                .map_err(|err| AppError::io("NepodaĹ™ilo se obnovit pĹŻvodnĂ­ distribuci.", err))?;
            let meta_backup = version_dir.join(REPLACE_META_BACKUP);
            if meta_backup.is_file() {
                fs::copy(&meta_backup, version_dir.join("meta.json")).map_err(|err| {
                    AppError::io("NepodaĹ™ilo se obnovit metadata pĹŻvodnĂ­ verze.", err)
                })?;
            }
            let manifest_backup = version_dir.join(REPLACE_MANIFEST_BACKUP);
            if manifest_backup.is_file() {
                fs::copy(&manifest_backup, version_dir.join("manifest.json")).map_err(|err| {
                    AppError::io("NepodaĹ™ilo se obnovit manifest pĹŻvodnĂ­ verze.", err)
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
        .map_err(|err| AppError::invalid_input("NeplatnĂ˝ odkaz nĂˇhledu.", err.to_string()))?;
    if !is_trusted_diff_preview_url(&url) {
        return Err(AppError::invalid_input(
            "NĂˇhled lze naÄŤĂ­st pouze z oficiĂˇlnĂ­ho repozitĂˇĹ™e Tideland.",
            raw_url.to_string(),
        ));
    }
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™ipravit staĹľenĂ­ nĂˇhledu.", err))?;
    let mut response = client
        .get(url.clone())
        .header(reqwest::header::ACCEPT, "image/png,image/jpeg,image/webp")
        .send()
        .await
        .map_err(|err| AppError::io("NĂˇhled zmÄ›n se nepodaĹ™ilo stĂˇhnout.", err))?;
    if response.status().is_redirection() {
        let location = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::invalid_input("PĹ™esmÄ›rovĂˇnĂ­ nĂˇhledu je neplatnĂ©.", "missing Location"))?;
        let target = url.join(location)
            .map_err(|err| AppError::invalid_input("PĹ™esmÄ›rovĂˇnĂ­ nĂˇhledu je neplatnĂ©.", err.to_string()))?;
        if !is_allowed_diff_preview_redirect(&target) {
            return Err(AppError::invalid_input(
                "PĹ™esmÄ›rovĂˇnĂ­ nĂˇhledu mĂ­Ĺ™Ă­ mimo dĹŻvÄ›ryhodnĂ© CDN GitHubu.",
                target.host_str().unwrap_or("unknown host").to_string(),
            ));
        }
        response = client
            .get(target)
            .header(reqwest::header::ACCEPT, "image/png,image/jpeg,image/webp")
            .send()
            .await
            .map_err(|err| AppError::io("NĂˇhled zmÄ›n se nepodaĹ™ilo stĂˇhnout.", err))?;
    }
    if !response.status().is_success()
        || response
            .content_length()
            .is_some_and(|size| size > MAX_DIFF_PREVIEW_BYTES as u64)
    {
        return Err(AppError::invalid_input(
            "NĂˇhled mĂˇ nepodporovanĂ˝ stav nebo pĹ™ekraÄŤuje limit 2 MB.",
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
            "NĂˇhled nenĂ­ PNG, JPEG ani WebP obrĂˇzek.",
            mime,
        ));
    }
    let mut stream = response.bytes_stream();
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|err| AppError::io("NĂˇhled zmÄ›n se nepodaĹ™ilo pĹ™eÄŤĂ­st.", err))?;
        if bytes.len().saturating_add(chunk.len()) > MAX_DIFF_PREVIEW_BYTES {
            return Err(AppError::invalid_input(
                "NĂˇhled pĹ™ekraÄŤuje limit 2 MB.",
                format!("more than {MAX_DIFF_PREVIEW_BYTES} bytes"),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Err(AppError::invalid_input("NĂˇhled je prĂˇzdnĂ˝.", "0 bytes".to_string()));
    }
    let valid_signature = match mime.as_str() {
        "image/png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/jpeg" => bytes.starts_with(&[0xff, 0xd8, 0xff]),
        "image/webp" => bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        _ => false,
    };
    if !valid_signature {
        return Err(AppError::invalid_input(
            "Obsah nĂˇhledu neodpovĂ­dĂˇ deklarovanĂ©mu typu obrĂˇzku.",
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

fn parse_sha256_digest(raw: Option<&str>) -> Option<String> {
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
            "Knihovna verzĂ­ je doÄŤasnÄ› nedostupnĂˇ.",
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se naÄŤĂ­st knihovnu verzĂ­.", err))?;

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
            "Knihovna verzĂ­ je doÄŤasnÄ› nedostupnĂˇ.",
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
            "VybranĂ˝ .zip archiv neexistuje.",
            zip_path.display().to_string(),
        ));
    }

    let archive_meta = fs::metadata(zip_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st velikost .zip archivu.", err))?;
    if archive_meta.len() > MAX_ZIP_TOTAL_BYTES {
        return Err(AppError::invalid_input(
            "Archiv .zip pĹ™ekraÄŤuje povolenĂ˝ limit 1 GB.",
            format!("zip_size={}", archive_meta.len()),
        ));
    }
    check_free_disk_space_for_build(versions_root)?;
    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it sloĹľku verzĂ­.", err))?;

    let staging_dir = versions_root.join(format!(".tmp-extract-staging-{}", next_unique_tag()));
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }
    fs::create_dir_all(&staging_dir)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it doÄŤasnou sloĹľku pro rozbalenĂ­.", err))?;

    let extract_res = (|| -> Result<PathBuf, AppError> {
        let file = fs::File::open(zip_path)
            .map_err(|err| AppError::io("NepodaĹ™ilo se otevĹ™Ă­t .zip archiv.", err))?;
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
            "VybranĂ˝ .zip archiv neexistuje.",
            zip_path.display().to_string(),
        ));
    }

    let archive_meta = fs::metadata(zip_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st velikost .zip archivu.", err))?;
    if archive_meta.len() > MAX_ZIP_TOTAL_BYTES {
        return Err(AppError::invalid_input(
            "Archiv .zip pĹ™ekraÄŤuje povolenĂ˝ limit 1 GB.",
            format!("zip_size={}", archive_meta.len()),
        ));
    }
    check_free_disk_space_for_build(versions_root)?;

    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it sloĹľku verzĂ­.", err))?;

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
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it doÄŤasnou sloĹľku pro rozbalenĂ­.", err))?;

    let extract_result = (|| -> Result<InstalledVersion, AppError> {
        let file = fs::File::open(zip_path)
            .map_err(|err| AppError::io("NepodaĹ™ilo se otevĹ™Ă­t .zip archiv.", err))?;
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

pub fn install_dist_dir_as_version(
    source_dist: &Path,
    versions_root: &Path,
    preferred_id_hint: &str,
    opts: VersionInstallOptions,
) -> Result<InstalledVersion, AppError> {
    if !source_dist.join("index.html").is_file() {
        return Err(AppError::invalid_input(
            "SestavenĂ˝ build neobsahuje soubor index.html.",
            source_dist.display().to_string(),
        ));
    }
    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it sloĹľku verzĂ­.", err))?;

    let safe_id = allocate_unique_version_id(versions_root, preferred_id_hint);
    let staging_dir = versions_root.join(format!(".tmp-copy-{}-{}", safe_id, next_unique_tag()));
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }
    fs::create_dir_all(&staging_dir)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it doÄŤasnou sloĹľku pro kopii buildu.", err))?;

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
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it cĂ­lovou sloĹľku verze.", err))?;

    if move_source {
        if let Err(err) = fs::rename(source_dist, &target_dist) {
            let _ = fs::remove_dir_all(&target_dir);
            return Err(AppError::io(
                "NepodaĹ™ilo se pĹ™esunout build do knihovny verzĂ­.",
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

fn sha256_file_hex(path: &Path) -> Result<String, AppError> {
    let mut file = fs::File::open(path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se otevĹ™Ă­t soubor pro vĂ˝poÄŤet SHA-256.", err))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ souboru pro SHA-256.", err))?;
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
            "SloĹľka dist/ ve verzi neexistuje.",
            dist_dir.display().to_string(),
        ));
    }

    let mut files: Vec<ManifestFileEntry> = Vec::new();
    let mut stack = vec![dist_dir.clone()];
    let mut total_bytes: u64 = 0;

    while let Some(current) = stack.pop() {
        let entries = fs::read_dir(&current)
            .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st sloĹľku dist/.", err))?;
        for entry_res in entries {
            let entry =
                entry_res.map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ poloĹľky dist/.", err))?;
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
                    .map_err(|err| AppError::io("Chyba relativnĂ­ cesty manifestu.", err))?;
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se serializovat manifest.json.", err))?;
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
        AppError::io("NepodaĹ™ilo se uloĹľit manifest.json.", err)
    })?;

    Ok((file_count, total_bytes))
}

pub fn verify_version_integrity(
    versions_root: &Path,
    id: &str,
) -> Result<IntegrityReport, AppError> {
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "NeplatnĂ˝ identifikĂˇtor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    let dist_dir = version_dir.join("dist");
    if !dist_dir.is_dir() {
        return Err(AppError::not_found(
            "VybranĂˇ verze v knihovnÄ› neexistuje.",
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st manifest.json.", err))?;
    let manifest: VersionManifest = serde_json::from_str(raw.trim_start_matches('\u{FEFF}'))
        .map_err(|err| AppError::invalid_input("PoĹˇkozenĂ˝ soubor manifest.json.", err.to_string()))?;

    let mut missing_files = Vec::new();
    let mut corrupted_files = Vec::new();
    let mut checked_count = 0usize;
    let mut has_index_html = false;
    let canon_dist = fs::canonicalize(&dist_dir)
        .map_err(|err| AppError::io("NepodaĹ™ilo se ovÄ›Ĺ™it sloĹľku dist/.", err))?;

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
            "NeplatnĂ˝ identifikĂˇtor verze.",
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
            "Aktualizace instalace je doÄŤasnÄ› nedostupnĂˇ.",
            "Version replacement lock is poisoned",
        )
    })?;
    if !is_safe_identifier(id) {
        return Err(AppError::invalid_input(
            "NeplatnĂ˝ identifikĂˇtor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    recover_interrupted_version_directory(&version_dir)?;
    let meta_path = version_dir.join("meta.json");
    if !meta_path.is_file() {
        return Err(AppError::not_found(
            "CĂ­lovĂˇ verze pro nahrazenĂ­ neexistuje.",
            version_dir.display().to_string(),
        ));
    }

    let raw = fs::read_to_string(&meta_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("PoĹˇkozenĂ˝ meta.json verze.", err.to_string())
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
            "Soubory z pĹ™edchozĂ­ aktualizace jeĹˇtÄ› nejde smazat. Zkus to za chvĂ­li znovu.",
            old_dist.display().to_string(),
        ));
    }
    if tmp_dist.exists() {
        fs::remove_dir_all(&tmp_dist)
            .map_err(|err| AppError::io("NepodaĹ™ilo se vyÄŤistit pĹ™edchozĂ­ doÄŤasnĂ˝ build.", err))?;
    }
    if move_source {
        fs::rename(source_dist, &tmp_dist)
            .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™esunout novĂ˝ dist/.", err))?;
    } else {
        copy_dir_recursive(source_dist, &tmp_dist)?;
    }

    let target_dist = version_dir.join("dist");
    let original_meta = fs::read(&meta_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™ipravit zĂˇlohu metadat.", err))?;
    write_synced_file(&meta_backup, &original_meta)?;
    let manifest_path = version_dir.join("manifest.json");
    if manifest_path.is_file() {
        let original_manifest = fs::read(&manifest_path)
            .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™ipravit zĂˇlohu manifestu.", err))?;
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
                AppError::io("NepodaĹ™ilo se pĹ™ipravit vĂ˝mÄ›nu sloĹľky dist/.", err)
            })?;
    }

    if let Err(err) = fs::rename(&tmp_dist, &target_dist) {
        let _ = recover_interrupted_version_directory(&version_dir);
        return Err(AppError::io("NepodaĹ™ilo se aktivovat novĂ˝ dist/.", err));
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
                    "Na disku nenĂ­ dost mĂ­sta. Je potĹ™eba alespoĹ {:.2} GB, volnĂ˝ch je {:.1} MB. UvolnÄ›te mĂ­sto pĹ™ed staĹľenĂ­m.",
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se serializovat meta.json verze.", err))?;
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
            AppError::io("NepodaĹ™ilo se uloĹľit meta.json verze.", err)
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
            "NeplatnĂ˝ identifikĂˇtor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    let meta_path = version_dir.join("meta.json");
    if !meta_path.is_file() {
        return Err(AppError::not_found(
            "VybranĂˇ verze v knihovnÄ› neexistuje.",
            version_dir.display().to_string(),
        ));
    }
    let raw = fs::read_to_string(&meta_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("PoĹˇkozenĂ˝ soubor meta.json verze.", err.to_string())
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("PoĹˇkozenĂ˝ soubor meta.json verze.", err.to_string())
        })?;
    meta.last_played_at = Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    meta.play_count = meta.play_count.saturating_add(1);
    write_version_meta_atomic(&version_dir, &meta)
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("PoĹˇkozenĂ˝ soubor meta.json verze.", err.to_string())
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
            "NeplatnĂ˝ identifikĂˇtor verze.",
            id.to_string(),
        ));
    }
    let version_dir = versions_root.join(id);
    let meta_path = version_dir.join("meta.json");
    if !meta_path.is_file() {
        return Err(AppError::not_found(
            "VybranĂˇ verze v knihovnÄ› neexistuje.",
            version_dir.display().to_string(),
        ));
    }
    let raw = fs::read_to_string(&meta_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st meta.json verze.", err))?;
    let mut meta: VersionMetadataFile =
        serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
            AppError::invalid_input("PoĹˇkozenĂ˝ soubor meta.json verze.", err.to_string())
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it cĂ­lovou sloĹľku kopie.", err))?;
    let entries = fs::read_dir(src)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st zdrojovou sloĹľku buildu.", err))?;
    for entry_res in entries {
        let entry = entry_res
            .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ poloĹľky buildu.", err))?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|err| AppError::io("Chyba pĹ™i zjiĹˇtÄ›nĂ­ typu poloĹľky.", err))?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else if file_type.is_file() {
            fs::copy(&src_path, &dst_path)
                .map_err(|err| AppError::io("NepodaĹ™ilo se zkopĂ­rovat soubor buildu.", err))?;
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
            "Soubor nenĂ­ platnĂ˝ .zip archiv nebo je poĹˇkozenĂ˝.",
            err.to_string(),
        )
    })?;

    if archive.len() > MAX_ZIP_FILE_COUNT {
        return Err(AppError::invalid_input(
            format!("Archiv obsahuje pĹ™Ă­liĹˇ mnoho poloĹľek (limit je {MAX_ZIP_FILE_COUNT})."),
            format!("entries={}", archive.len()),
        ));
    }

    let canonical_dest = fs::canonicalize(dest_dir)
        .map_err(|err| AppError::io("NepodaĹ™ilo se zkanonikalizovat doÄŤasnou sloĹľku.", err))?;

    let mut total_unpacked: u64 = 0;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx).map_err(|err| {
            AppError::invalid_input("NepodaĹ™ilo se pĹ™eÄŤĂ­st poloĹľku v .zip archivu.", err.to_string())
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
                .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it podsloĹľku pĹ™i rozbalovĂˇnĂ­.", err))?;
            continue;
        }

        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).map_err(|err| {
                AppError::io("NepodaĹ™ilo se vytvoĹ™it nadĹ™azenou sloĹľku pĹ™i rozbalovĂˇnĂ­.", err)
            })?;
            let canon_parent = fs::canonicalize(parent).map_err(|err| {
                AppError::io("NepodaĹ™ilo se ovÄ›Ĺ™it cĂ­lovou podsloĹľku rozbalenĂ­.", err)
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
            .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat rozbalenĂ˝ soubor.", err))?;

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
            .map_err(|err| AppError::io("Chyba pĹ™i dekompresi dat z .zip archivu.", err))?;
        if n == 0 {
            break;
        }
        written = written.saturating_add(n as u64);
        if written > max_bytes {
            return Err(AppError::invalid_input(
                "RozbalenĂ˝ obsah archivu pĹ™ekroÄŤil povolenĂ˝ bezpeÄŤnostnĂ­ limit velikosti.",
                format!("written={written}, max_bytes={max_bytes}"),
            ));
        }
        writer
            .write_all(&buf[..n])
            .map_err(|err| AppError::io("Chyba pĹ™i zĂˇpisu rozbalenĂ©ho souboru.", err))?;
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
        "Archiv neobsahuje soubor index.html ani v koĹ™eni, v podsloĹľce dist/, ani v jednĂ© obalovĂ© sloĹľce.",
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
            "NeplatnĂ˝ identifikĂˇtor verze ke smazĂˇnĂ­.",
            id.to_string(),
        ));
    }

    let version_dir = versions_root.join(id);
    if !version_dir.is_dir() {
        return Err(AppError::not_found(
            "VybranĂˇ verze v knihovnÄ› neexistuje.",
            version_dir.display().to_string(),
        ));
    }

    if let Some(active_root) = active_server_root {
        let canon_version = fs::canonicalize(&version_dir)
            .map_err(|err| AppError::io("NepodaĹ™ilo se ovÄ›Ĺ™it cestu mazanĂ© verze.", err))?;
        let canon_server = fs::canonicalize(active_root).unwrap_or_else(|_| active_root.to_path_buf());
        if canon_server.starts_with(&canon_version) {
            return Err(AppError::conflict(
                "Tuto verzi nelze smazat, protoĹľe ji prĂˇvÄ› pouĹľĂ­vĂˇ bÄ›ĹľĂ­cĂ­ server. Nejprve server zastavte.",
                format!("server_root={}", canon_server.display()),
            ));
        }
    }

    fs::remove_dir_all(&version_dir)
        .map_err(|err| AppError::io("NepodaĹ™ilo se smazat sloĹľku verze.", err))
}

pub fn validate_github_download_url(raw_url: &str) -> Result<Url, AppError> {
    let parsed = Url::parse(raw_url).map_err(|err| {
        AppError::invalid_input("NeplatnĂˇ URL adresa pro staĹľenĂ­ buildu.", err.to_string())
    })?;

    if parsed.scheme() != "https" {
        return Err(AppError::invalid_input(
            "StahovĂˇnĂ­ je povoleno vĂ˝hradnÄ› pĹ™es zabezpeÄŤenĂ© HTTPS spojenĂ­.",
            raw_url.to_string(),
        ));
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::invalid_input(
            "URL adresa pro staĹľenĂ­ nesmĂ­ obsahovat pĹ™ihlaĹˇovacĂ­ Ăşdaje.",
            "URL contains credentials",
        ));
    }

    let path = parsed.path();
    let allowed_path = match parsed.host_str().unwrap_or("") {
        "github.com" => path.starts_with("/rsvora-bit/Tideland/"),
        "api.github.com" => path.starts_with("/repos/rsvora-bit/Tideland/"),
        other => {
            return Err(AppError::invalid_input(
                "StahovĂˇnĂ­ buildu je povoleno pouze z domĂ©ny github.com nebo api.github.com.",
                format!("Rejected host: {other}"),
            ));
        }
    };

    if !allowed_path {
        return Err(AppError::invalid_input(
            "StahovĂˇnĂ­ buildu je povoleno vĂ˝hradnÄ› z repozitĂˇĹ™e rsvora-bit/Tideland.",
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
                "NepodaĹ™ilo se pĹ™ipojit k GitHub Releases (zkontrolujte internetovĂ© pĹ™ipojenĂ­).",
                err.to_string(),
            )
        })?;

    if !resp.status().is_success() {
        let status = resp.status();
        let detail = resp.text().await.unwrap_or_default();
        return Err(AppError::network(
            format!("GitHub API vrĂˇtilo chybu HTTP {}.", status.as_u16()),
            detail.chars().take(300).collect::<String>(),
        ));
    }

    let releases: Vec<ApiGithubRelease> = resp.json().await.map_err(|err| {
        AppError::network(
            "OdpovÄ›ÄŹ z GitHub API mĂˇ neÄŤekanĂ˝ formĂˇt.",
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
                    sha256: parse_sha256_digest(a.digest.as_deref()),
                });

            let status_note = if let Some(asset) = &preferred_zip {
                format!("PĹ™ipraveno ke staĹľenĂ­ ({})", asset.name)
            } else {
                "ZatĂ­m bez pĹ™ipravenĂ©ho dist.zip balĂ­ku".to_string()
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
    expected_sha256: Option<&str>,
    expected_size_bytes: Option<u64>,
) -> Result<InstalledVersion, AppError> {
    let validated_url = validate_github_download_url(download_url)?;
    check_free_disk_space_for_download(versions_root, expected_size_bytes.unwrap_or(0))?;

    fs::create_dir_all(versions_root)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™ipravit sloĹľku pro staĹľenĂ­ buildu.", err))?;

    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() > 5 {
            return attempt.error("PĹ™Ă­liĹˇ mnoho pĹ™esmÄ›rovĂˇnĂ­ pĹ™i stahovĂˇnĂ­ z GitHubu.");
        }
        let url = attempt.url();
        let host = url.host_str().unwrap_or("");
        if url.scheme() == "https" && is_allowed_github_redirect_host(host) {
            attempt.follow()
        } else {
            attempt.error("PĹ™esmÄ›rovĂˇnĂ­ smÄ›Ĺ™uje mimo povolenĂ© domĂ©ny GitHubu.")
        }
    });

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .redirect(policy)
        .user_agent(LAUNCHER_USER_AGENT)
        .build()
        .map_err(|err| AppError::network("NepodaĹ™ilo se vytvoĹ™it HTTP klienta pro stahovĂˇnĂ­.", err.to_string()))?;

    let resp = client.get(validated_url).send().await.map_err(|err| {
        AppError::network(
            "NepodaĹ™ilo se stĂˇhnout build z GitHub Releases.",
            err.to_string(),
        )
    })?;

    if !resp.status().is_success() {
        return Err(AppError::network(
            format!("StahovĂˇnĂ­ z GitHubu selhalo (HTTP {}).", resp.status().as_u16()),
            asset_name.to_string(),
        ));
    }

    let total_bytes = resp.content_length();
    let tmp_zip = versions_root.join(format!(".tmp-dl-{}.zip", next_unique_tag()));
    let _ = tokio::fs::remove_file(&tmp_zip).await;

    let download_res: Result<(u64, String), AppError> = async {
        let mut out = tokio::fs::File::create(&tmp_zip)
            .await
            .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it doÄŤasnĂ˝ soubor pro staĹľenĂ­.", err))?;
        let mut downloaded: u64 = 0;
        let mut hasher = Sha256::new();
        let mut stream = resp.bytes_stream();
        let mut last_emit = Instant::now() - Duration::from_millis(200);
    let mut last_downloaded: u64 = 0;
    let mut ema_speed: Option<f64> = None;
        let mut last_percent: Option<u8> = None;

        loop {
            let next_chunk = next_chunk_with_idle_timeout(&mut stream, Duration::from_secs(90)).await?;
            let Some(chunk_res) = next_chunk else { break; };
            let chunk = chunk_res.map_err(|err| {
                AppError::network("PĹ™eruĹˇeno stahovĂˇnĂ­ archivu z GitHubu.", err.to_string())
            })?;
            downloaded = downloaded.saturating_add(chunk.len() as u64);
            if downloaded > MAX_ZIP_TOTAL_BYTES {
                return Err(AppError::invalid_input(
                    "StahovanĂ˝ archiv pĹ™ekraÄŤuje povolenĂ˝ limit 1 GB.",
                    format!("downloaded={downloaded}"),
                ));
            }
            hasher.update(&chunk);
            out.write_all(&chunk)
                .await
                .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat staĹľenĂˇ data na disk.", err))?;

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
                let _ = app.emit(
                    "download-progress",
                    DownloadProgressEvent {
                        tag_name: tag_name.to_string(),
                        asset_name: asset_name.to_string(),
                        downloaded_bytes: downloaded,
                        total_bytes,
                        percent,
                        speed_bytes_per_sec: speed,
                        phase: "downloading".to_string(),
                    },
                );
            }
        }

        out.flush()
            .await
            .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat doÄŤasnĂ˝ .zip soubor.", err))?;
        out.sync_all()
            .await
            .map_err(|err| AppError::io("NepodaĹ™ilo se uloĹľit staĹľenĂ˝ .zip soubor.", err))?;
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
            let _ = tokio::fs::remove_file(&tmp_zip).await;
            return Err(err);
        }
    };

    if let Some(expected) = expected_sha256.and_then(|s| parse_sha256_digest(Some(s))) {
        if actual_sha256 != expected {
            let _ = tokio::fs::remove_file(&tmp_zip).await;
            return Err(AppError::new(
                "CHECKSUM_MISMATCH",
                "StaĹľenĂ˝ archiv neproĹˇel kontrolou SHA-256 (soubor je poĹˇkozenĂ˝ nebo zmÄ›nÄ›nĂ˝).",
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
    .map_err(|err| AppError::io("Selhalo rozbalenĂ­ staĹľenĂ©ho buildu na vlĂˇknÄ›.", err))?;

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
            "StahovĂˇnĂ­ bylo pĹ™Ă­liĹˇ dlouho neaktivnĂ­. Zkontrolujte pĹ™ipojenĂ­ a zkuste to znovu.",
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
            .map_err(|err| AppError::io("NepodaĹ™ilo se spoÄŤĂ­tat velikost buildu.", err))?;
        for entry_res in entries {
            let entry = entry_res
                .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ sloĹľky buildu.", err))?;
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
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st sloĹľku pro export balĂ­ÄŤku.", err))?;
    for entry in entries {
        let entry = entry.map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ poloĹľky balĂ­ÄŤku.", err))?;
        let path = entry.path();
        let ft = entry
            .file_type()
            .map_err(|err| AppError::io("Chyba pĹ™i ÄŤtenĂ­ typu poloĹľky.", err))?;
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            add_dir_to_zip(zip, base_dir, &path, prefix)?;
        } else if ft.is_file() {
            let rel = path
                .strip_prefix(base_dir)
                .map_err(|err| AppError::io("Chyba relativnĂ­ cesty v balĂ­ÄŤku.", err.to_string()))?;
            let zip_name = format!("{}/{}", prefix, rel.to_string_lossy().replace('\\', "/"));
            zip.start_file(zip_name, options)
                .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™idat soubor do .zip balĂ­ÄŤku.", err))?;
            let mut f = fs::File::open(&path)
                .map_err(|err| AppError::io("NepodaĹ™ilo se otevĹ™Ă­t soubor pro export.", err))?;
            std::io::copy(&mut f, zip)
                .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat soubor do .zip balĂ­ÄŤku.", err))?;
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
            "NeplatnĂ˝ identifikĂˇtor verze pro export.",
            version_id.to_string(),
        ));
    }
    let version_dir = versions_root.join(version_id);
    let dist_dir = version_dir.join("dist");
    if !dist_dir.join("index.html").is_file() {
        return Err(AppError::not_found(
            "VybranĂˇ verze neobsahuje platnĂ˝ build (dist/index.html).",
            dist_dir.display().to_string(),
        ));
    }

    let parent = dest_zip_path.parent().ok_or_else(|| {
        AppError::invalid_input("NeplatnĂˇ cĂ­lovĂˇ cesta pro export balĂ­ÄŤku.", dest_zip_path.display().to_string())
    })?;
    fs::create_dir_all(parent)
        .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it cĂ­lovou sloĹľku pro export.", err))?;

    let tmp_zip = parent.join(format!(".bundle-{}.zip.tmp", next_unique_tag()));
    let write_res = (|| -> Result<(), AppError> {
        let file = fs::File::create(&tmp_zip)
            .map_err(|err| AppError::io("NepodaĹ™ilo se vytvoĹ™it doÄŤasnĂ˝ .zip balĂ­ÄŤek.", err))?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        for sidecar in ["meta.json", "manifest.json"] {
            let p = version_dir.join(sidecar);
            if p.is_file() {
                zip.start_file(sidecar, options)
                    .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™idat metadata do balĂ­ÄŤku.", err))?;
                let mut f = fs::File::open(&p)
                    .map_err(|err| AppError::io("NepodaĹ™ilo se otevĹ™Ă­t metadata pro export.", err))?;
                std::io::copy(&mut f, &mut zip)
                    .map_err(|err| AppError::io("NepodaĹ™ilo se zapsat metadata do balĂ­ÄŤku.", err))?;
            }
        }

        add_dir_to_zip(&mut zip, &dist_dir, &dist_dir, "dist")?;
        zip.finish()
            .map_err(|err| AppError::io("NepodaĹ™ilo se dokonÄŤit .zip balĂ­ÄŤek.", err))?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_zip);
        return Err(err);
    }

    fs::rename(&tmp_zip, dest_zip_path).map_err(|err| {
        let _ = fs::remove_file(&tmp_zip);
        AppError::io("NepodaĹ™ilo se uloĹľit exportovanĂ˝ .zip balĂ­ÄŤek.", err)
    })?;

    let size_bytes = fs::metadata(dest_zip_path)
        .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st velikost balĂ­ÄŤku.", err))?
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
            .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st meta.json z balĂ­ÄŤku.", err))?;
        let meta: VersionMetadataFile =
            serde_json::from_str(raw.trim_start_matches('\u{FEFF}')).map_err(|err| {
                AppError::invalid_input("PoĹˇkozenĂ˝ meta.json v balĂ­ÄŤku.", err.to_string())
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
            .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st manifest.json.", err))?;
        return serde_json::from_str::<VersionManifest>(raw.trim_start_matches('\u{FEFF}'))
            .map_err(|err| AppError::invalid_input("PoĹˇkozenĂ˝ manifest.json.", err.to_string()));
    }
    Err(AppError::not_found(
        "Pro porovnĂˇnĂ­ musĂ­ mĂ­t oba buildy vytvoĹ™enĂ˝ manifest.json (spusĹĄte OvÄ›Ĺ™it soubory).",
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
            "NeplatnĂ˝ identifikĂˇtor verze pro porovnĂˇnĂ­.",
            format!("{id_a} vs {id_b}"),
        ));
    }
    let dir_a = versions_root.join(id_a);
    let dir_b = versions_root.join(id_b);

    let read_meta = |d: &Path| -> Result<VersionMetadataFile, AppError> {
        let raw = fs::read_to_string(d.join("meta.json"))
            .map_err(|err| AppError::io("NepodaĹ™ilo se pĹ™eÄŤĂ­st meta.json verze.", err))?;
        serde_json::from_str::<VersionMetadataFile>(raw.trim_start_matches('\u{FEFF}'))
            .map_err(|err| AppError::invalid_input("PoĹˇkozenĂ˝ meta.json verze.", err.to_string()))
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

```

### T:\Tideland-Launcher\src-tauri\src\platform\macos.rs
```
//! macOS side of the platform layer. Everything that takes explicit paths is also
//! compiled for tests on other Unix systems.

use super::BrowserDetection;
use crate::error::AppError;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const OPEN_BIN: &str = "/usr/bin/open";
const SYSTEM_GIT: &str = "/usr/bin/git";

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub fn app_data_root_in(home: &Path) -> PathBuf {
    home.join("Library")
        .join("Application Support")
        .join("TidelandLauncher")
}

pub fn run_open(args: &[&OsStr], context_msg: &str) -> Result<(), AppError> {
    let output = super::output_guarded(Command::new(OPEN_BIN).args(args).stdin(Stdio::null()))
        .map_err(|err| AppError::io(context_msg, err))?;
    if output.status.success() {
        return Ok(());
    }
    Err(AppError::io(
        context_msg,
        String::from_utf8_lossy(&output.stderr).trim(),
    ))
}

// â”€â”€ Browsers â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn application_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/Applications")];
    if let Some(home) = home_dir() {
        dirs.push(home.join("Applications"));
    }
    // Safari lives on the sealed system volume in current macOS releases.
    dirs.push(PathBuf::from("/System/Applications"));
    dirs.push(PathBuf::from("/System/Cryptexes/App/System/Applications"));
    dirs
}

/// Chromium browsers resolve to their inner binary (needed for `--app` and
/// `--user-data-dir`), Arc and Safari to the bundle that is passed to `open -a`.
pub fn detect_browsers_in(app_dirs: &[PathBuf]) -> BrowserDetection {
    let bundle = |name: &str| {
        app_dirs
            .iter()
            .map(|dir| dir.join(name))
            .find(|path| path.is_dir())
    };
    let binary = |name: &str| {
        app_dirs
            .iter()
            .find_map(|dir| bundle_executable(&dir.join(name)))
            .map(|p| p.to_string_lossy().to_string())
    };
    let bundle_str = |name: &str| bundle(name).map(|p| p.to_string_lossy().to_string());

    BrowserDetection {
        chrome_path: binary("Google Chrome.app"),
        edge_path: binary("Microsoft Edge.app"),
        brave_path: binary("Brave Browser.app"),
        arc_path: bundle_str("Arc.app"),
        safari_path: bundle_str("Safari.app"),
        platform: "macos".to_string(),
        stage_note: None,
    }
}

pub fn is_app_bundle(path: &Path) -> bool {
    path.is_dir()
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
}

/// Main binary of an `.app`: the one named after the bundle, otherwise the only one present.
pub fn bundle_executable(bundle: &Path) -> Option<PathBuf> {
    let bin_dir = bundle.join("Contents").join("MacOS");
    let named = bin_dir.join(bundle.file_stem()?);
    if named.is_file() {
        return Some(named);
    }
    let mut files = fs::read_dir(&bin_dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_executable_file(path));
    let first = files.next()?;
    files.next().is_none().then_some(first)
}

// â”€â”€ Command-line tools â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

fn is_executable_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

pub fn find_in_path(search_path: &OsStr, program: &str) -> Option<PathBuf> {
    std::env::split_paths(search_path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(program))
        .find(|candidate| is_executable_file(candidate))
}

pub fn tool_search_path() -> OsString {
    let current = std::env::var_os("PATH").unwrap_or_default();
    build_tool_search_path(
        &current,
        home_dir().as_deref(),
        &["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"].map(PathBuf::from),
    )
}

/// Apps started from Finder only get `/usr/bin:/bin:/usr/sbin:/sbin`. Adds the package
/// manager directories, and Node version managers when no npm is reachable without them.
pub fn build_tool_search_path(
    current: &OsStr,
    home: Option<&Path>,
    package_dirs: &[PathBuf],
) -> OsString {
    let existing: Vec<PathBuf> = std::env::split_paths(current)
        .filter(|p| !p.as_os_str().is_empty())
        .collect();
    let mut dirs: Vec<PathBuf> = package_dirs
        .iter()
        .filter(|p| p.is_dir() && !existing.contains(p))
        .cloned()
        .collect();
    dirs.extend(existing);

    let has_npm = dirs.iter().any(|dir| is_executable_file(&dir.join("npm")));
    if let (false, Some(home)) = (has_npm, home) {
        if let Some(node_dir) = find_managed_node_dir(home) {
            dirs.insert(0, node_dir);
        }
    }
    std::env::join_paths(dirs).unwrap_or_else(|_| current.to_os_string())
}

fn find_managed_node_dir(home: &Path) -> Option<PathBuf> {
    let versioned = [
        (home.join(".nvm/versions/node"), "bin"),
        (home.join(".local/share/fnm/node-versions"), "installation/bin"),
        (
            home.join("Library/Application Support/fnm/node-versions"),
            "installation/bin",
        ),
    ];
    let fixed = [".volta/bin", ".asdf/shims", ".local/share/mise/shims"];

    versioned
        .iter()
        .find_map(|(root, suffix)| newest_node_dir(root, suffix))
        .or_else(|| {
            fixed
                .iter()
                .map(|dir| home.join(dir))
                .find(|dir| is_executable_file(&dir.join("npm")))
        })
}

fn newest_node_dir(root: &Path, suffix: &str) -> Option<PathBuf> {
    fs::read_dir(root)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let version: Vec<u32> = name
                .trim_start_matches('v')
                .split('.')
                .map(|part| part.parse().ok())
                .collect::<Option<_>>()?;
            let dir = entry.path().join(suffix);
            is_executable_file(&dir.join("npm")).then_some((version, dir))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, dir)| dir)
}

pub fn git_ready() -> bool {
    static READY: OnceLock<()> = OnceLock::new();
    if READY.get().is_some() {
        return true;
    }
    let ready = match find_in_path(&tool_search_path(), "git") {
        None => false,
        Some(git) if git == Path::new(SYSTEM_GIT) => super::output_guarded(
            Command::new("/usr/bin/xcode-select").arg("-p").stdin(Stdio::null()),
        )
        .is_ok_and(|out| out.status.success()),
        Some(_) => true,
    };
    if ready {
        // Only success is cached, so a later Git installation is picked up without a restart.
        let _ = READY.set(());
    }
    ready
}

// â”€â”€ Desktop shortcut â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn create_desktop_command(version_id: &str, display_name: &str) -> Result<String, AppError> {
    let exe = std::env::current_exe().map_err(|err| {
        AppError::io("NepodaĹ™ilo se zjistit cestu ke spustitelnĂ©mu souboru launcheru.", err)
    })?;
    let home = home_dir().ok_or_else(|| {
        AppError::not_found("NepodaĹ™ilo se urÄŤit sloĹľku Plocha.", "HOME is not set")
    })?;
    write_desktop_command(&home.join("Desktop"), &exe, version_id, display_name)
}

pub fn write_desktop_command(
    desktop: &Path,
    exe: &Path,
    version_id: &str,
    display_name: &str,
) -> Result<String, AppError> {
    // Neither location survives: a disk image gets ejected, a translocated path is random.
    if exe.starts_with("/Volumes") || exe.components().any(|c| c.as_os_str() == "AppTranslocation") {
        return Err(AppError::invalid_input(
            "Nejprve pĹ™esuĹte Tideland Launcher do sloĹľky Aplikace, spusĹĄte ho odtud a zĂˇstupce vytvoĹ™te znovu.",
            exe.display().to_string(),
        ));
    }
    if !desktop.is_dir() {
        return Err(AppError::not_found(
            "SloĹľka Plocha nebyla nalezena.",
            desktop.display().to_string(),
        ));
    }

    let safe_name: String = display_name
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') { c } else { '_' })
        .take(80)
        .collect();
    let target = desktop.join(format!("Tideland - {}.command", safe_name.trim()));

    fs::write(&target, shortcut_script(exe, version_id))
        .and_then(|_| fs::set_permissions(&target, fs::Permissions::from_mode(0o755)))
        .map_err(|err| AppError::io("VytvoĹ™enĂ­ zĂˇstupce na ploĹˇe selhalo.", err))?;
    Ok(target.to_string_lossy().to_string())
}

fn shortcut_script(exe: &Path, version_id: &str) -> String {
    let launch_arg = shell_quote(&format!("--launch=version:{version_id}"));
    let bundle = exe
        .ancestors()
        .find(|p| p.extension().is_some_and(|ext| ext == "app"));
    // `-n` starts a second process, whose arguments the single-instance plugin forwards.
    let command = match bundle {
        Some(app) => format!(
            "exec {OPEN_BIN} -n -a {} --args {launch_arg}",
            shell_quote(&app.to_string_lossy())
        ),
        None => format!(
            "nohup {} {launch_arg} >/dev/null 2>&1 &",
            shell_quote(&exe.to_string_lossy())
        ),
    };
    format!("#!/bin/sh\n# Tideland Launcher\n{command}\n")
}

fn shell_quote(raw: &str) -> String {
    format!("'{}'", raw.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn make_executable(path: &Path) {
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, "#!/bin/sh\n").expect("write");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod");
    }

    #[test]
    fn data_root_is_in_application_support() {
        assert_eq!(
            app_data_root_in(Path::new("/Users/roman")),
            PathBuf::from("/Users/roman/Library/Application Support/TidelandLauncher")
        );
    }

    #[test]
    fn detects_chromium_binaries_and_open_only_bundles() {
        let dir = tempdir().expect("tempdir");
        let system = dir.path().join("Applications");
        let user = dir.path().join("home").join("Applications");
        let chrome = user.join("Google Chrome.app/Contents/MacOS/Google Chrome");
        let brave = system.join("Brave Browser.app/Contents/MacOS/Brave Browser");
        make_executable(&chrome);
        make_executable(&brave);
        make_executable(&system.join("Arc.app/Contents/MacOS/Arc"));

        let found = detect_browsers_in(&[system.clone(), user]);
        assert_eq!(found.chrome_path.as_deref(), chrome.to_str());
        assert_eq!(found.brave_path.as_deref(), brave.to_str());
        assert_eq!(found.arc_path.as_deref(), system.join("Arc.app").to_str());
        assert!(found.edge_path.is_none() && found.safari_path.is_none());
        assert_eq!(found.platform, "macos");
    }

    #[test]
    fn bundle_executable_falls_back_to_the_only_binary() {
        let dir = tempdir().expect("tempdir");
        let bundle = dir.path().join("My Browser.app");
        let bin = bundle.join("Contents/MacOS/other-name");
        make_executable(&bin);
        assert!(is_app_bundle(&bundle));
        assert_eq!(bundle_executable(&bundle), Some(bin));
        make_executable(&bundle.join("Contents/MacOS/second"));
        assert_eq!(bundle_executable(&bundle), None);
    }

    #[test]
    fn search_path_adds_newest_managed_node_only_when_npm_is_missing() {
        let dir = tempdir().expect("tempdir");
        let home = dir.path().join("home");
        let old = home.join(".nvm/versions/node/v9.11.0/bin");
        let new = home.join(".nvm/versions/node/v22.4.1/bin");
        make_executable(&old.join("npm"));
        make_executable(&new.join("npm"));
        let brew = dir.path().join("brew");
        fs::create_dir_all(&brew).expect("mkdir");
        let base = dir.path().join("base");
        let current = base.as_os_str();

        let path = build_tool_search_path(current, Some(&home), std::slice::from_ref(&brew));
        let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
        assert_eq!(dirs, vec![new.clone(), brew.clone(), base.clone()]);
        assert_eq!(find_in_path(&path, "npm"), Some(new.join("npm")));

        make_executable(&brew.join("npm"));
        let path = build_tool_search_path(current, Some(&home), std::slice::from_ref(&brew));
        assert_eq!(find_in_path(&path, "npm"), Some(brew.join("npm")));
        assert_eq!(std::env::split_paths(&path).count(), 2);
    }

    #[test]
    fn desktop_command_is_executable_and_quotes_paths() {
        let dir = tempdir().expect("tempdir");
        let exe = Path::new("/Users/o'neil/Apps/Tideland Launcher.app/Contents/MacOS/tideland-launcher");
        let created = write_desktop_command(dir.path(), exe, "main-abc1234", "VÄ›tev/main").expect("create");
        assert!(created.ends_with("Tideland - VÄ›tev_main.command"));
        let mode = fs::metadata(&created).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
        let script = fs::read_to_string(&created).expect("read");
        assert!(script.starts_with("#!/bin/sh\n"));
        assert!(script.contains(
            r"open -n -a '/Users/o'\''neil/Apps/Tideland Launcher.app' --args '--launch=version:main-abc1234'"
        ));
    }

    #[test]
    fn desktop_command_rejects_temporary_app_locations() {
        let dir = tempdir().expect("tempdir");
        for exe in [
            "/Volumes/Tideland Launcher/Tideland Launcher.app/Contents/MacOS/tideland-launcher",
            "/private/var/folders/x/T/AppTranslocation/1/d/Tideland Launcher.app/Contents/MacOS/tideland-launcher",
        ] {
            assert!(write_desktop_command(dir.path(), Path::new(exe), "a", "A").is_err());
        }
    }
}

```

### T:\Tideland-Launcher\src-tauri\capabilities\default.json
```
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Minimalni opravneni pro Tideland Launcher",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "dialog:allow-open",
    "dialog:allow-save",
    "notification:default"
  ]
}

```

### T:\Tideland-Launcher\scripts\make-updater-manifest.mjs
```
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

// Collect signatures from Windows x64 and a universal macOS build.
export async function makeManifest(dir, tag, repository, notes = '', pubDate = new Date().toISOString()) {
  if (!/^v\d+\.\d+\.\d+$/.test(tag)) throw new Error('Expected stable vX.Y.Z tag');
  if (repository !== 'rsvora-bit/Tideland-Launcher') throw new Error('Unexpected repository');
  const files = await readdir(dir);
  const version = tag.slice(1);
  const windows = files.filter(f => f === `Tideland.Launcher_${version}_x64-setup.exe.sig`);
  const mac = files.filter(f => f === 'Tideland.Launcher.app.tar.gz.sig');
  if (windows.length !== 1 || mac.length !== 1) throw new Error('Expected one Windows x64 and one universal macOS signature');
  const platform = async sig => {
    const file = sig.slice(0, -4);
    if (!files.includes(file)) throw new Error('Missing update bundle: ' + file);
    const signature = (await readFile(join(dir, sig), 'utf8')).trim();
    const decoded = Buffer.from(signature, 'base64').toString('utf8');
    const minisignText = signature.startsWith('untrusted comment:') ? signature : decoded;
    const lines = minisignText.split(/\r?\n/);
    if (lines.length < 4 || !lines[0].startsWith('untrusted comment:') || !/^[A-Za-z0-9+/]+={0,2}$/.test(lines[1] ?? '') || !lines[2].startsWith('trusted comment:') || !/^[A-Za-z0-9+/]+={0,2}$/.test(lines[3] ?? '')) {
      throw new Error('Malformed minisign signature: ' + sig);
    }
    return { signature, url: 'https://github.com/' + repository + '/releases/download/' + tag + '/' + encodeURIComponent(file) };
  };
  const win = await platform(windows[0]);
  const apple = await platform(mac[0]);
  if (!Number.isFinite(Date.parse(pubDate))) throw new Error('Invalid publication date');
  return { version, notes, pub_date: new Date(pubDate).toISOString(), platforms: {
    'windows-x86_64': win, 'darwin-aarch64': apple, 'darwin-x86_64': apple
  } };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [dir, tag, repository, output, notesFile] = process.argv.slice(2);
  if (!dir || !tag || !repository || !output) throw new Error('Usage: make-updater-manifest.mjs DIR TAG OWNER/REPO OUTPUT [NOTES_FILE]');
  const notes = notesFile ? await readFile(notesFile, 'utf8') : '';
  await writeFile(output, JSON.stringify(await makeManifest(dir, tag, repository, notes), null, 2) + '\n');
}

```

### T:\Tideland-Launcher\scripts\make-updater-manifest.test.mjs
```
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, writeFile, copyFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { makeManifest } from './make-updater-manifest.mjs';

test('manifest maps signed Windows and universal macOS bundles to stable updater platforms', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'tideland-updater-'));
  try {
    const fixtures = fileURLToPath(new URL('./fixtures/', import.meta.url));
    for (const file of ['Tideland.Launcher_0.6.0_x64-setup.exe', 'Tideland.Launcher_0.6.0_x64-setup.exe.sig', 'Tideland.Launcher.app.tar.gz', 'Tideland.Launcher.app.tar.gz.sig']) {
      await copyFile(join(fixtures, file.endsWith('.sig') ? 'tauri-cli-bundle.sig' : 'tauri-cli-bundle.txt'), join(dir, file));
    }
    const manifest = await makeManifest(dir, 'v0.6.0', 'rsvora-bit/Tideland-Launcher', 'Release notes', '2026-01-02T03:04:05Z');
    assert.equal(manifest.version, '0.6.0');
    assert.equal(manifest.notes, 'Release notes');
    assert.equal(manifest.pub_date, '2026-01-02T03:04:05.000Z');
    assert.match(Buffer.from(manifest.platforms['windows-x86_64'].signature, 'base64').toString(), /^untrusted comment: signature from tauri secret key/);
    assert.equal(manifest.platforms['darwin-aarch64'].url, manifest.platforms['darwin-x86_64'].url);
    assert.match(manifest.platforms['windows-x86_64'].url, /^https:\/\/github\.com\/rsvora-bit\/Tideland-Launcher\/releases\/download\/v0\.6\.0\/Tideland\.Launcher_0\.6\.0_x64-setup\.exe$/);
  } finally { await rm(dir, { recursive: true, force: true }); }
});

test('manifest rejects prereleases, unexpected repositories, and missing signed bundle files', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'tideland-updater-'));
  try {
    await assert.rejects(makeManifest(dir, 'v0.6.0-rc.1', 'rsvora-bit/Tideland-Launcher'));
    await assert.rejects(makeManifest(dir, 'v0.6.0', 'other/repo'));
    await assert.rejects(makeManifest(dir, 'v0.6.0', 'rsvora-bit/Tideland-Launcher'));
  } finally { await rm(dir, { recursive: true, force: true }); }
});

test('manifest rejects malformed signature content instead of treating arbitrary text as signed', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'tideland-updater-'));
  try {
    await writeFile(join(dir, 'Tideland.Launcher_0.6.0_x64-setup.exe'), 'bundle');
    await writeFile(join(dir, 'Tideland.Launcher_0.6.0_x64-setup.exe.sig'), 'garbage');
    await writeFile(join(dir, 'Tideland.Launcher.app.tar.gz'), 'bundle');
    await writeFile(join(dir, 'Tideland.Launcher.app.tar.gz.sig'), 'garbage');
    await assert.rejects(makeManifest(dir, 'v0.6.0', 'rsvora-bit/Tideland-Launcher'), /Malformed minisign/);
  } finally { await rm(dir, { recursive: true, force: true }); }
});

```

