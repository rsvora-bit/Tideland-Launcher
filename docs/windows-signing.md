# Podpis pro Windows (Authenticode)

Podpis vydavatele říká Windows, kdo program vydal a že ho od té doby nikdo nezměnil. S podpisem pro aktualizace ([signed-updater.md](signed-updater.md)) nesouvisí. Vydání potřebuje oba a každý má vlastní klíč.

**Stav:** workflow je připravené, certifikát zatím není. Vydání v0.8.0 a starší jsou bez něj a Windows u nich píše „neznámý vydavatel“. Nové vydání workflow bez certifikátu nevytvoří.

## Co se podepisuje

Workflow **Signed launcher release draft** podepíše pět souborů na jedno vydání: program pro NSIS a pro MSI, odinstalátor, instalátor NSIS a MSI. Pomocné knihovny instalátoru se nepodepisují, protože se do počítače nenainstalují a každý podpis se platí.

1. Program se sestaví v kroku, který nemá žádné tajné údaje.
2. Tauri volá [sign-windows.mjs](../scripts/sign-windows.mjs) pro každý soubor. Nástroj CodeSignTool má pevnou verzi a kontrolní součet. Do SSL.com odchází jen otisk souboru, soukromý klíč neopustí jejich zařízení HSM.
3. Teprve z podepsaných instalátorů vzniknou podpisy `.sig` pro aktualizace.
4. [verify-authenticode.ps1](../scripts/verify-authenticode.ps1) ověří oba instalátory i programy, které z nich vyjdou: platný řetěz důvěry, SHA-256, časové razítko a jméno vydavatele.
5. Když něco nesedí, workflow skončí chybou a koncept vydání nevznikne.

Chybí-li byť jeden údaj, soubory dostanou předponu `UNSIGNED_`, neobsahují podpisy pro aktualizace a úloha `windows-signature` vydání zastaví. Ruční **Windows build (unsigned)** podpis nemá nikdy.

## Co musíš zařídit

### 1. Certifikát

Připravený je SSL.com s cloudovým podpisem eSigner, protože ho může mít i jednotlivec a funguje v GitHub Actions bez USB klíče.

1. Na [ssl.com](https://www.ssl.com/products/software-integrity/code-signing/iv/) objednej **IV Code Signing** (jednotlivec, doklad totožnosti) nebo **OV Code Signing** (firma, doklad o registraci). Uložení klíče zvol **eSigner cloud signing**.
2. Než zaplatíš, ověř u podpory SSL.com dvě věci, které jejich web neuvádí: že IV vydají osobě z Česka a že IV/OV certifikát funguje s automatickým podpisem přes CodeSignTool.
3. Ceny zjištěné 31. 12. 2026: certifikát 129 USD ročně a k tomu eSigner od 15 USD měsíčně při roční platbě (240 podpisů ročně, což je zhruba 48 vydání). Před objednávkou je zkontroluj.
4. Při aktivaci eSigneru se ukáže QR kód a pod ním **secret code**. Ulož si ho, je to údaj `ES_TOTP_SECRET`.
5. `Credential ID` najdeš u certifikátu v účtu SSL.com.

Azure Artifact Signing je levnější, ale jednotlivce přijímá jen z USA a Kanady. Pro firmu z EU by šel doplnit.

### 2. GitHub

Otevři **Settings → Environments → launcher-release**. Prostředí už vyžaduje tvoje schválení a pouští jen tagy `v*`, to nech.

V části **Environment secrets** přidej:

| Název | Hodnota |
| --- | --- |
| `ES_USERNAME` | přihlašovací jméno SSL.com |
| `ES_PASSWORD` | heslo SSL.com |
| `ES_CREDENTIAL_ID` | Credential ID certifikátu |
| `ES_TOTP_SECRET` | secret code z aktivace eSigneru |

V části **Environment variables** přidej:

| Název | Hodnota |
| --- | --- |
| `WINDOWS_SIGNING_PUBLISHER` | jméno vydavatele přesně podle certifikátu (pole CN) |

`TAURI_SIGNING_PRIVATE_KEY` a `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` zůstávají beze změny. Údaje nepatří do Repository secrets, do souborů ani do chatu. Kdo má všechny čtyři, může podepisovat tvým jménem. Při podezření na únik certifikát u SSL.com zneplatni a změň heslo.

### 3. První podepsané vydání

1. Zvyš verzi, vytvoř tag `vX.Y.Z` a spusť workflow jako obvykle.
2. V úloze `windows` zkontroluj krok **Verify the installers and what they install**. Má v něm být pět řádků `OK` s tvým jménem.
3. Stáhni instalátor z konceptu. Ve **Vlastnosti → Digitální podpisy** má být tvoje jméno a časové razítko.
4. Vyzkoušej aktualizaci z předchozí verze a koncept zveřejni.
5. Uprav texty o nepodepsaném instalátoru v [README](../README.md), [TERMS](../TERMS.md) a [ROADMAP](ROADMAP.md).

## Co podpis nezaručí

SmartScreen může u nového vydavatele varovat dál, dokud si podepsané soubory nezískají pověst. Od roku 2024 to platí i pro dražší EV certifikáty. SmartScreen ani antivirus kvůli launcheru nevypínej. Vlastnoručně vytvořený certifikát se pro veřejné vydání nepoužívá, protože mu Windows nevěří.

## Kontrola na vlastním počítači

Potřebuje Windows SDK. Čísla verzí a jméno nahraď skutečnými:

```powershell
powershell -File scripts/verify-authenticode.ps1 -Publisher 'Jméno z certifikátu' -Path "$HOME\Downloads\Tideland.Launcher_X.Y.Z_x64-setup.exe"
```

## Zdroje

- [Možnosti podpisu podle Microsoftu](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)
- [Podmínky Azure Artifact Signing](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart)
- [Podpis v Tauri](https://v2.tauri.app/distribute/sign/windows/)
- [Ceny eSigner](https://www.ssl.com/guide/esigner-pricing-for-code-signing/) a [popis CodeSignTool](https://www.ssl.com/guide/esigner-codesigntool-command-guide/)
