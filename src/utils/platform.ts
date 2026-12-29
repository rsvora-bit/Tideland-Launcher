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
  return [['auto', 'Auto'], ['chrome', 'Chrome'], ['edge', 'Edge'], ...mac, ['custom', 'Vlastní']];
}

/** Stejné pořadí jako volba Auto v browser.rs. */
export function detectedBrowserName(browsers: BrowserDetection): string | null {
  if (browsers.chromePath) return 'Google Chrome';
  if (browsers.edgePath) return 'Microsoft Edge';
  if (browsers.bravePath) return 'Brave';
  if (browsers.arcPath) return 'Arc';
  if (browsers.safariPath) return 'Safari';
  return isMac(browsers) ? 'Výchozí prohlížeč' : null;
}

/** Arc a Safari neumí režim --app ani oddělený profil. */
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
