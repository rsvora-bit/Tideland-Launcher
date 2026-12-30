# Changelog

## Nevydáno (větev `dev/launcher-install-and-play`)

Verze v souborech zůstává 0.6.1, dokud nevznikne vydání.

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
