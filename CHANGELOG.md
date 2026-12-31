# Changelog

## Unreleased

### Infrastructure

- Vydávací workflow umí podepsat program a instalátory pro Windows (Authenticode) a podpis ověří. Bez certifikátu označí sestavení jako nepodepsané a koncept vydání nevytvoří. Viz [docs/windows-signing.md](docs/windows-signing.md).

### Fixes

- Stahování větví a tagů přes Git už na pomalém internetu neskončí po 60 nebo 120 sekundách. Ukončí se, až když 3 minuty nepřijdou žádná data, a další pokus po něm funguje.

## v0.8.0

### Features

- **Hra už v počítači:** launcher najde rozbalenou hru i archivy .zip ve Stažených souborech, na Ploše, v Dokumentech a ve složkách, které přidáš. Rozbalenou hru jde hrát přímo tam, kde je, nebo ji importovat do knihovny.
- Hlavní obrazovka ukazuje, kde vybraná hra leží. Cestu jde zkopírovat a složku otevřít.
- **Historie stahování** s důvodem chyby a tlačítkem Zkusit znovu. Přerušené stahování vydání naváže tam, kde skončilo.
- **Co je nového od posledního hraní:** vydání nebo změny větve, které přibyly.
- **Zkontrolovat prohlížeč** ověří v prohlížeči hry WebGL 2, grafickou kartu a místo na savy.
- **Ověřit SHA-256** nově počítá součet přímo v launcheru. Stačí vybrat stažený instalátor.
- **Spustit k měření** otevře hru bez limitu FPS a VSync ve vlastním profilu, takže savy zůstanou stranou.

### Improvements

- V dolní liště jde vybrat kterýkoli pojmenovaný profil prohlížeče. Když ho prohlížeč neumí, launcher to napíše.
- U každé větve se volí, jestli ji nesledovat, jen upozornit, nebo stahovat automaticky.
- Připomínka zálohy savů řekne, proč je přechod mezi hrami rizikový, a ukáže poslední zálohu. Nově se ozve i mezi stabilní a vývojovou hrou a před aktualizací větve hrané od poslední zálohy.
- Graf benchmarků má osy, data a popisek po najetí myší. Porovnání buildů bez obrázků vypíše změněné složky.

### Fixed

- Přepínač profilu prohlížeče nic neměnil: hra se dál spouštěla s původním profilem.
- V nejužším okně nebyl v dolní liště vidět průběh a rychlost stahování.
- Pruh úložiště nepočítal vždy všechny položky a malé podíly zkresloval.
- Chyba portu se ukazovala u jiné verze, než které patřila.
- Pomalá starší odpověď při obnovení už nepřepíše novější stav.

## v0.7.0

### Features

- Vedle tlačítka HRÁT je napsáno, co se spustí: název verze, nebo lokální složka s větví a datem buildu.
- Tlačítko **Ověřit SHA-256** zkopíruje příkaz, který porovná stažený instalátor s kontrolním součtem vydání.
- Když aktualizace launcheru selže, zpráva poradí, co s tím: antivirus, podpis, připojení nebo místo na disku.

### Improvements

- Větve se **stahují**: tlačítka se jmenují Stáhnout větev, Stáhnout aktualizaci a Znovu stáhnout. Nápověda říká, že k tomu je potřeba Git a Node.js.
- Launcher se po návratu do okna znovu podívá, jestli vybraná hra pořád existuje.
- Vydání se nevytvoří, když chybí instalátor nebo jeho kontrolní součet.

### Fixed

- HRÁT, stav Připraveno i `Ctrl+Enter` řídí jedno pravidlo: vybraná hra musí opravdu existovat. Po smazání vybrané verze launcher potichu nevybere jinou.
- Instalátor Windows měl v češtině prázdné volby na stránce pro už nainstalovaný launcher. Obrázek v záhlaví byl otočený na špatnou stranu.
- Zrušený import zálohy už nepřepne verzi hry. Volba „Již nezobrazovat“ se uloží.
- Chybu aktualizace jde zavřít a **Později** ji schová spolu s oznámením.
- Předběžná vydání (například `-beta.2`) se řadí podle semver před hotovou verzi.
- Když hru nejde spustit z ikony v liště nebo příkazem, launcher se otevře a důvod zapíše do logu.

## v0.6.2

### Features

- Stahování ukazuje skutečně naměřenou rychlost za poslední tři sekundy v MB/s, stažený objem, procenta a zbývající čas. Platí pro vydání hry i pro podepsanou aktualizaci launcheru. Přenos vývojové větve zobrazuje průběh přímo z Gitu.
- Instalátory pro Windows (EXE i MSI) mají vlastní vzhled s ostrovem za soumraku. EXE mluví česky nebo anglicky podle jazyka Windows.

### Improvements

- Bez nainstalované hry je tlačítko **HRÁT** viditelné, ale neaktivní. Vedle něj je **Vybrat / stáhnout hru**.
- Lokální vývojový build jde spustit jen v režimu pro vývojáře, a to z tlačítka, klávesovou zkratkou i příkazem.
- Pull request nově kontroluje i pravidla výběru hry a výpočet rychlosti.

### Fixed

- Když data přestanou chodit, launcher napíše „čekám na data“. Dřív zůstala viset poslední rychlost.

## v0.6.1

- Opraveno zastavení nově spuštěného serveru při selhání otevření prohlížeče.
- Stahování odmítne neplatný formát SHA-256 a vybírá herní archiv `dist.zip`.
- Hlavní tlačítko bez připravené hry otevře knihovnu verzí. První stažené vydání se automaticky vybere, pokud není zvolena připravená verze.
- Průběh stahování zobrazuje odhad zbývajícího času. Opravena správa profilů při odinstalaci a opakování kontroly aktualizací po chybě.

## v0.6.0

- První vydání pro macOS: univerzální DMG pro Apple Silicon i Intel, macOS 11 a novější.
- Stabilní vydání na domovské obrazovce zobrazí přímé stažení, pokud Tideland release obsahuje ZIP asset.
- Aktualizace nepřipnuté vývojové instalace používá stejný slot pouze při stejné revizi nebo při zapnuté volbě ponechat nejnovější build větve. Zachovává ID a uživatelská metadata a obnoví zobrazenou verzi i datum commitu.
- Při zapnuté volbě ponechat nejnovější build větve se po úspěšné aktualizaci uklidí starší nepřipnuté buildy. Připnuté, běžící a aktuálně vybrané instalace zůstanou zachované. Před prvním úklidem launcher ukáže seznam a velikost buildů a počká na potvrzení. Do té doby starší buildy nemaže a novou verzi instaluje vedle nich.
- Výměna distribuce je serializovaná a při chybě během aktivace obnoví předchozí soubory.
- Slot Diff načítá náhledy bezpečně přes Rust při zachování přísné CSP.
- Tauri 2 updater kontroluje podepsaná vydání v Rustu, ověřuje podpis balíčku, zobrazuje poznámky a průběh a bezpečně restartuje macOS aplikaci.
- Windows NSIS a universal macOS aktualizace vytvářejí podepsané updater artefakty. MSI instalace zůstává dostupná přes ruční stažení, aby nedošlo k souběžné druhé instalaci.
- Vydávací workflow vyžaduje existující stabilní tag, kontroluje verze a podpisy napříč oběma platformami a vytváří pouze draft. Existující vydání nikdy nepřepisuje.
- Velké herní ZIPy používají timeout nečinnosti místo pevného limitu celého přenosu a kontrola místa zohledňuje velikost archivu i rozbalených dat.
- Domovská obrazovka upozorní na novější stabilní herní vydání i při již nainstalované verzi.
- Kontrola herních větví a vydání hry probíhá při každém spuštění. Kontrola vydání launcheru je omezena na jednu za 12 hodin a oznámení dostupné aktualizace se zachová mezi spuštěními. Ruční kontrola zůstává dostupná přes F5 a Knihovnu verzí.
- Odstraněny duplicitní mounty průvodce prvním spuštěním.
- CI obsahuje workflow pro Windows x64 a povoluje macOS build také na vývojových větvích.

## v0.5.2

- Windows vydání v0.5.2 a připravovaná macOS edice v1.0.
- Průvodce prvním spuštěním, podmínky použití, knihovna verzí, úložiště, zálohy, benchmarky a nástroje pro vývojáře.
