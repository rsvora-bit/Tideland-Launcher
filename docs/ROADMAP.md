# Plán vývoje Tideland Launcheru

| Edice | Stav |
| --- | --- |
| Windows `v0.5.2` (`.exe`, `.msi`) | [vydáno](https://github.com/rsvora-bit/Tideland-Launcher/releases/tag/v0.5.2) |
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
