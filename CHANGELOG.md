# Changelog

## v0.6.0 — připravováno

- Stabilní vydání na domovské obrazovce zobrazí přímé stažení, pokud Tideland release obsahuje ZIP asset.
- Aktualizace nepřipnuté vývojové instalace na nový commit používá stejný slot a zachovává ID a uživatelská metadata.
- Výměna distribuce je serializovaná a při chybě během aktivace obnoví předchozí soubory.
- Slot Diff načítá náhledy bezpečně přes Rust při zachování přísné CSP.
- Kontrola launcheru vybírá správný instalační asset pro Windows x64 nebo univerzální macOS.
- Kontrola launcheru při spuštění je omezena na jednu kontrolu za 12 hodin. Ruční kontrola zůstává dostupná přes F5 a Knihovnu verzí.
- Odstraněny duplicitní mounty průvodce prvním spuštěním.
- CI obsahuje workflow pro Windows x64 a povoluje macOS build také na vývojových větvích.

## v0.5.2

- Windows vydání v0.5.2 a připravovaná macOS edice v1.0.
- Průvodce prvním spuštěním, podmínky použití, knihovna verzí, úložiště, zálohy, benchmarky a nástroje pro vývojáře.
