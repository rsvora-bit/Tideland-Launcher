const DOWNLOADS = 'https://github.com/rsvora-bit/Tideland-Launcher/releases/download';

/** Command that compares a downloaded installer with the checksum of the release. Only a plain version may enter it. */
export function checksumCommand(tag: string, mac: boolean): string | null {
  const version = tag.trim().replace(/^v/i, '');
  if (!/^\d+\.\d+\.\d+$/.test(version)) return null;
  const file = mac ? `Tideland.Launcher_${version}_universal.dmg` : `Tideland.Launcher_${version}_x64-setup.exe`;
  const sum = `${DOWNLOADS}/v${version}/${file}.sha256`;
  return mac
    ? `cd ~/Downloads && curl -fsSL "${sum}" | shasum -a 256 -c -`
    : `$s = curl.exe -fsSL "${sum}"; if (!$s) { 'SOUCET NELZE STAHNOUT' } elseif ((Get-FileHash "$HOME\\Downloads\\${file}" -Algorithm SHA256).Hash -eq ($s -split '\\s+')[0]) { 'OK' } else { 'NESOUHLASI' }`;
}

/** Turns an error of the updater into advice. The original text stays at the end for a bug report. */
export function explainUpdaterError(error: unknown, mac: boolean): string {
  const raw = (error instanceof Error ? error.message : String(error)).trim();
  // Czech messages come from the launcher itself and are clear already.
  if (/[ěščřžýáíéúůťďň]/i.test(raw)) return raw;
  let advice = 'Zkus to znovu, nebo stáhni instalátor ze stránky vydání.';
  if (/signature|minisign|base64/i.test(raw)) {
    advice = 'Podpis balíčku nesouhlasí, proto se nic nenainstalovalo. Stáhni instalátor jen z oficiální stránky vydání.';
  } else if (/os error (5|32|225|226|1223)\b|access is denied|permission denied|virus/i.test(raw)) {
    advice = mac
      ? 'Systém nedovolil přepsat aplikaci. Přesuň ji do složky Aplikace a spusť ji odtud.'
      : 'Systém nebo antivirus zablokoval instalátor. Podívej se do karantény antiviru, ověř SHA-256 a spusť instalátor ručně.';
  } else if (/dns|connect|network|timed? ?out|error sending request|tls|certificate/i.test(raw)) {
    advice = 'Nepodařilo se spojit s GitHubem. Zkontroluj připojení k internetu a firewall.';
  } else if (/no space|os error (28|112)\b/i.test(raw)) {
    advice = 'Na disku není dost místa.';
  } else if (/\b(403|404|429|5\d\d)\b|not found|valid release json/i.test(raw)) {
    advice = 'GitHub teď vydání neposkytl. Zkus to za chvíli.';
  }
  return raw ? `${advice} (${raw})` : advice;
}
