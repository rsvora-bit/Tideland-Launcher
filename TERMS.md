# PODMÍNKY POUŽITÍ SOFTWARU „TIDELAND LAUNCHER“ (Verze 1.0)

Poslední aktualizace: 31. prosince 2026 (doplněno vysvětlení varování systému v části 5)

Používáním aplikace Tideland Launcher (dále jen „Launcher“) potvrzujete, že jste si tyto podmínky přečetli a souhlasíte s nimi. Pokud s nimi nesouhlasíte, aplikaci nepoužívejte a odinstalujte ji.

## 1. POVAHA PROJEKTU A LICENCE
- Launcher je bezplatný nástroj určený pro osobní, nekomerční správu, spouštění a testování hry Tideland.
- Získáváte nevýhradní, nepřenosnou a odvolatelnou licenci k používání Launcheru na svých zařízeních v souladu s těmito podmínkami.
- Bez výslovného souhlasu autora nesmíte Launcher vydávat za vlastní dílo, prodávat jej ani z něj odstraňovat informace o autorství.

## 2. POSKYTOVÁNÍ „TAK, JAK JE“ (AS-IS) A BEZ ZÁRUKY
- Launcher i stažené či sestavené verze hry (zejména vývojové větve `dev/*`) jsou poskytovány „tak, jak jsou“ a „tak, jak jsou dostupné“, bez jakýchkoli výslovných či předpokládaných záruk funkčnosti, stability, bezpečnosti nebo vhodnosti pro konkrétní účel.
- Používání vývojových verzí a testovacích nástrojů je výhradně na vaše vlastní riziko.

## 3. OMEZENÍ ODPOVĚDNOSTI
- V maximálním rozsahu povoleném příslušnými právními předpisy nenese autor odpovědnost za žádné přímé ani nepřímé škody vzniklé v souvislosti s používáním nebo nemožností používat Launcher či hru Tideland.
- To se týká zejména ztráty nebo poškození uložených pozic (savů v `localStorage` či JSON zálohách), ztráty jiných dat na disku, přerušení práce, kolizí na síťových portech (např. `127.0.0.1`) nebo problémů způsobených nekompatibilitou hardwaru, ovladačů či prohlížeče.
- Uživatel je sám zodpovědný za pravidelné zálohování svých savů a důležitých souborů před aktualizací nebo přepínáním verzí.

## 4. LOKÁLNÍ PROVOZ, SOUBORY A EXTERNÍ NÁSTROJE
- Launcher vytváří lokální HTTP server na adrese `127.0.0.1` a ukládá data (verze hry, cache, profily prohlížeče, zálohy a logy) do vámi zvolené složky v počítači. Výchozí složka je `%LOCALAPPDATA%\TidelandLauncher` na Windows a `~/Library/Application Support/TidelandLauncher` na macOS.
- Některé funkce mohou vyžadovat nebo spouštět externí nástroje nainstalované ve vašem systému (např. prohlížeč Chrome, Edge, Brave, Arc nebo Safari, Git, Node.js/npm) a stahovat soubory z GitHub Releases (`rsvora-bit/Tideland`). Autor nenese odpovědnost za dostupnost, obsah ani změny služeb třetích stran.
- Aplikace neodesílá vaše osobní savy ani obsah disků autorovi. Pokud dobrovolně exportujete a sdílíte diagnostiku nebo logy, doporučujeme si jejich obsah před odesláním zkontrolovat.

## 5. SOFTWAROVÉ BALÍČKY A OCHRANA PŘED ZÁSAHY
- Oficiální verze a aktualizace stahujte výhradně z důvěryhodných zdrojů uvedených autorem. Při importu neoficiálních `.zip` balíčků nebo úpravách souborů nesete plnou odpovědnost za případná bezpečnostní rizika.
- **Windows SmartScreen:** instalátory pro Windows nemají placený certifikát vydavatele. SmartScreen proto může před spuštěním varovat. Varování neznamená nález škodlivého kódu, ale ani potvrzení, že je soubor v pořádku.
- **Avast a další antiviry:** nový nepodepsaný program mohou zablokovat, spustit izolovaně nebo přesunout do karantény. Může jít o falešný poplach. Autor nemůže zaručit, jak se zachová antivirus třetí strany.
- **macOS Gatekeeper:** aplikace má jen ad-hoc podpis a není notarizovaná u Applu. První spuštění je nutné povolit v Nastavení systému → Soukromí a zabezpečení.
- Před povolením doporučujeme ověřit kontrolní součet SHA-256 podle [README](README.md). Kvůli Launcheru nevypínejte antivirus, SmartScreen ani Gatekeeper.

## 6. OCHRANNÉ ZNÁMKY A INSPIRACE TŘETÍCH STRAN
- Tideland i Tideland Launcher jsou nezávislé projekty a nejsou nijak spojeny se žádnými komerčními společnostmi ani vydavateli jiných her, nejsou jimi podporovány ani schváleny.

## 7. ZMĚNY PODMÍNEK A UKONČENÍ
- Autor může tyto podmínky kdykoli aktualizovat (změna čísla verze). Při zásadní změně si může Launcher vyžádat nový souhlas při dalším spuštění.
- Souhlas můžete kdykoli odvolat ukončením používání a smazáním aplikace i jejích dat.
