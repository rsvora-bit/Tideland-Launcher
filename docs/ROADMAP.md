# Plán vývoje Tideland Launcheru

| Edice | Stav |
| --- | --- |
| Windows `v0.6.0` (`.exe`, `.msi`) | vývojová větev, bez vydání |
| macOS `v1.0` (`.dmg`, `.app`) | hotovo ve zdrojovém kódu, vydání se připravuje |

## Hotovo v macOS `v1.0`

- Data v `~/Library/Application Support/TidelandLauncher`, vlastní složka s kontrolou systémových cest.
- Chrome, Edge a Brave v režimu `--app` s oddělenými profily, Arc, Safari a výchozí prohlížeč v běžném okně.
- Hledání Node.js a Gitu i při spuštění z Finderu, které nepředává `PATH` z Terminálu.
- Ukončení celého stromu procesů buildu přes skupinu procesů (`SIGTERM`, po dvou sekundách `SIGKILL`).
- Otevírání složek ve Finderu, zástupce `.command` na ploše, ikona v řádku nabídek.
- Univerzální balíček pro Apple Silicon a Intel s ad-hoc podpisem.

## Zbývá před vydáním macOS `v1.0`

- Ruční test na skutečném Macu: první spuštění přes Gatekeeper, hra v Chromu, sestavení větve, zavření okna, ikona v řádku nabídek a zástupce na ploše.
- Vydání s tagem `v1.0`, souborem `.dmg` a `.sha256`. **Neoznačovat ho jako „Latest“**, protože Windows `v0.5.2` hledá aktualizace v `releases/latest` a nabídla by uživatelům balíček pro macOS. Novější verze už vybírají jen vydání s instalátorem pro svůj systém.

## Možná později

- Podpis a notarizace přes Apple Developer ID, podpis instalátorů pro Windows.
- Ověření benchmark přepínačů na displejích ProMotion.
- Sjednocení čísla verze obou edic při příštím vydání pro Windows.

## v0.6.0 — launcher overhaul

- Stabilní a starší herní verze se stahují z release ZIP assetů, pokud jsou dostupné. K 29. 12. 2026 nemají aktuální Tideland Releases žádné assety, proto je potřeba doplnit workflow hry o archiv distribuce a SHA-256. Herní repozitář zůstává beze změn.
- Aktualizace stejné větve zachovává ID nepřipnutého slotu. Připnuté verze a aktivní server se přeskočí. Výměna připraví novou distribuci stranou a při selhání obnoví původní adresář.
- Slot Diff načítá náhledy přes Rust pouze z cest oficiálního repozitáře, s HTTPS, limitem 2 MB, allowlistem MIME a kontrolou signatury PNG/JPEG/WebP. CSP zůstává omezená na lokální, `data:` a `blob:` obrázky.
- Domovská obrazovka nabízí stažení nejnovějšího stabilního ZIP assetu, pokud ho release poskytuje. Vývojový build zůstává v režimu pro vývojáře.
- Kontrola vydání launcheru vybírá instalační asset pro aktuální OS a architekturu. Tlačítko otevře bezpečný oficiální instalační soubor. Instalace přes Tauri Updater čeká na podpisové klíče a jejich konfiguraci.
- macOS CI lze spustit i na větvi `dev/**`. Přidán odpovídající Windows x64 build a Rust test workflow.
- Savy hry jsou uloženy v browser `localStorage` pod pěti klíči `tideland:save:v1:slot:1` až `:5`; nastavení hry používá `tideland:settings:v1`. Launcher tyto klíče neupravuje. Jejich zachování závisí na zachování browser profilu a původu `http://127.0.0.1:<port>`.

### Zbývající ověření

- CI hry musí publikovat ZIP assety, než může běžný hráč instalovat stabilní release bez Git/Node.
- Automatický updater vyžaduje necommitnutý Tauri signing private key v Actions secrets a veřejný klíč v Tauri konfiguraci. Do té doby launcher pouze otevře správný oficiální instalační balíček.
- Skutečný macOS běh musí ověřit instalátor, oprávnění, profil a ukončování serveru. Linux/Windows kompilace tento test nenahrazují.
