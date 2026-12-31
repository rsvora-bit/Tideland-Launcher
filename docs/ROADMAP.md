# Plán vývoje Tideland Launcheru

| Edice | Stav |
| --- | --- |
| Windows `v0.7.0` (`.exe`, `.msi`) | [Vydání](https://github.com/rsvora-bit/Tideland-Launcher/releases/tag/v0.7.0) |
| macOS `v0.7.0` (`.dmg`, `.app`) | [Vydání](https://github.com/rsvora-bit/Tideland-Launcher/releases/tag/v0.7.0) |

## v0.8.0 — hra v počítači

- Hledání prochází nejvýš čtyři úrovně složek a má limit počtu. Přeskakuje odkazy, skryté složky, `node_modules` a soubory, které jsou jen v cloudu. Na macOS začne až po kliknutí, protože systém žádá o přístup ke složkám.
- Navázání stahování funguje jen u vydání se známým SHA-256. Bez něj nejde poznat, že obě části patří k sobě.
- Launcher neumí přečíst savy z prohlížeče, proto je sám nezálohuje. Jen připomene ruční export ze hry.
- Rozběhnuté stahování vydání nejde zrušit. Stažení větve ano.

## v0.7.0 — sjednocení

- HRÁT závisí na jediném pravidle společném pro tlačítko, domovskou obrazovku i klávesovou zkratku. Smazaná verze se nenahrazuje jinou.
- Větve se „stahují“, ne „sestavují“. Příprava pořád probíhá v počítači a potřebuje Git a Node.js.
- Instalátor má vlastní české texty (`src-tauri/nsis/Czech.nsh`), protože je Tauri nedodává. Při aktualizaci Tauri je potřeba zkontrolovat, zda nepřibyly další.
- Vydání se nevytvoří, když chybí instalátor nebo kontrolní součet.

## Hotovo v edici pro macOS

- Data v `~/Library/Application Support/TidelandLauncher`, vlastní složka s kontrolou systémových cest.
- Chrome, Edge a Brave v režimu `--app` s oddělenými profily, Arc, Safari a výchozí prohlížeč v běžném okně.
- Hledání Node.js a Gitu i při spuštění z Finderu, které nepředává `PATH` z Terminálu.
- Ukončení celého stromu procesů buildu přes skupinu procesů (`SIGTERM`, po dvou sekundách `SIGKILL`).
- Otevírání složek ve Finderu, zástupce `.command` na ploše, ikona v řádku nabídek.
- Univerzální balíček pro Apple Silicon a Intel s ad-hoc podpisem.

## Historický plán před vydáním macOS v0.6.0

- Ruční test na skutečném Macu: první spuštění přes Gatekeeper, hra v Chromu, sestavení větve, zavření okna, ikona v řádku nabídek a zástupce na ploše.
- Jedno společné vydání `v0.6.0` s balíčky pro oba systémy a jejich `.sha256`. Kdyby macOS vycházelo samostatně, **neoznačovat ho jako „Latest“**: Windows `v0.5.2` hledá aktualizace v `releases/latest` a nabídla by balíček pro macOS.

## Možná později

- Podpis a notarizace přes Apple Developer ID, podpis instalátorů pro Windows (workflow je připravené, chybí certifikát, viz [windows-signing.md](windows-signing.md)).
- Ověření benchmark přepínačů na displejích ProMotion.

## v0.6.0 — launcher overhaul

- [Tideland v0.21.0](https://github.com/rsvora-bit/Tideland/releases/tag/v0.21.0) publikuje `dist.zip` a `dist.zip.sha256`. Starší vydání nemusejí mít ZIP assety; přímé stažení je dostupné jen tam, kde je vydání poskytuje.
- Aktualizace stejné větve zachovává ID nepřipnutého slotu při stejné revizi, nebo když je zapnuté ponechání jen nejnovějšího buildu. Při vypnuté volbě se starší commit nepřepisuje. Připnuté, běžící a aktuálně vybrané verze zůstávají zachované. Po úspěchu se podle této volby uklidí starší nepřipnuté duplicity. Výměna připraví novou distribuci stranou a při selhání obnoví původní adresář.
- Slot Diff načítá náhledy přes Rust pouze z cest oficiálního repozitáře, s HTTPS, limitem 2 MB, allowlistem MIME a kontrolou signatury PNG/JPEG/WebP. CSP zůstává omezená na lokální, `data:` a `blob:` obrázky.
- Domovská obrazovka nabízí stažení nejnovějšího stabilního ZIP assetu, pokud ho release poskytuje. Vývojový build zůstává v režimu pro vývojáře.
- Kontrola vydání launcheru vybírá instalační asset pro aktuální OS a architekturu. Její výsledek se uloží mezi spuštěními a její četnost je oddělená od pravidelné kontroly aktualizací herních větví a vydání. Podepsaný Tauri Updater ověřuje podpis podle veřejného klíče v konfiguraci. Vydání vzniká jako draft ve schvalovaném prostředí `launcher-release`; postup popisuje [signed-updater.md](signed-updater.md).
- Plné Windows a macOS balíčky se sestavují ručně přes `workflow_dispatch`. Rychlé kontroly PR běží samostatně na obou platformách.
- Savy hry jsou uloženy v browser `localStorage` pod pěti klíči `tideland:save:v1:slot:1` až `:5`; nastavení hry používá `tideland:settings:v1`. Launcher tyto klíče neupravuje. Jejich zachování závisí na zachování browser profilu a původu `http://127.0.0.1:<port>`.

### Seznam k ověření před vydáním

Platí pro každé vydání. Vlastník vyzkoušel na Macu 31. 12. 2026 verzi `v0.6.2` a fungovala. Pro `v0.7.0` a `v0.8.0` zatím zápis z Macu není.

- [ ] Podepsané balíčky obou platforem, jejich `.sha256` a manifest `latest.json` v draftu.
- [ ] Windows: aktualizace z předchozí verze, HRÁT, zavření okna a uvolnění portu.
- [ ] macOS: aktualizace z předchozí verze, Gatekeeper, HRÁT s vybraným profilem a ukončení serveru.
- [ ] macOS: Najít hru v počítači, včetně odmítnutého přístupu ke složce.
- Vydané Windows v0.5.2 se aktualizuje ruční instalací; starší verze nemají nový updater. Viz [signed-updater.md](signed-updater.md).
