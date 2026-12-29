import { useEffect, useState } from 'react';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import { formatBytes, launcherApi } from '../api/launcher';
import {
  CURRENT_TERMS_VERSION,
  type BrowserDetection,
  type LauncherConfig,
  type ProfileMode,
} from '../types';
import { detectedBrowserName, isMac, opensPlainWindow } from '../utils/platform';

interface FirstRunWizardProps {
  open: boolean;
  config: LauncherConfig;
  dataDir: string;
  browsers: BrowserDetection;
  onComplete: (patch: Partial<LauncherConfig>) => Promise<void>;
  onOpenDocs: (url: string) => void;
}

export function FirstRunWizard({
  open,
  config,
  dataDir,
  browsers,
  onComplete,
  onOpenDocs,
}: FirstRunWizardProps) {
  const [step, setStep] = useState<1 | 2 | 3 | 4>(1);
  const [termsAccepted, setTermsAccepted] = useState(
    config.termsAcceptedVersion === CURRENT_TERMS_VERSION
  );
  const [customDataDir, setCustomDataDir] = useState<string>(config.customDataDir ?? dataDir);
  const [dirCheck, setDirCheck] = useState<{
    valid: boolean;
    freeBytes: number | null;
    error: string | null;
  } | null>(null);
  const [modeChoice, setModeChoice] = useState<'player' | 'developer'>(
    config.developerMode ? 'developer' : 'player'
  );
  const [profileMode, setProfileMode] = useState<ProfileMode>(config.profileMode);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!open) return;
    const target = customDataDir || dataDir;
    if (!target) return;
    void launcherApi
      .validateDataDir(target)
      .then((res) => setDirCheck({ valid: res.valid, freeBytes: res.freeBytes, error: res.error }))
      .catch(() => setDirCheck(null));
  }, [open, customDataDir, dataDir]);

  if (!open) return null;

  const detectedBrowser = detectedBrowserName(browsers) ?? 'Nenalezen (vyberte v Nastavení)';

  const handlePickDir = async () => {
    const selected = await openDialog({
      directory: true,
      multiple: false,
      title: 'Vybrat složku pro data a savy launcheru',
    });
    if (selected && typeof selected === 'string') {
      setCustomDataDir(selected);
    }
  };

  const handleFinish = async () => {
    setSaving(true);
    try {
      const normalizedCustom =
        customDataDir.trim() && customDataDir.trim() !== dataDir ? customDataDir.trim() : null;
      await onComplete({
        firstRunCompleted: true,
        termsAcceptedVersion: CURRENT_TERMS_VERSION,
        customDataDir: normalizedCustom,
        developerMode: modeChoice === 'developer',
        friendMode: modeChoice === 'player',
        profileMode,
        defaultProfileId: profileMode === 'isolated' ? 'isolated' : 'system',
      });
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="wizard-title">
      <div className="modal-card" style={{ maxWidth: '620px', width: '100%' }}>
        <div className="card-header-row" style={{ marginBottom: '8px' }}>
          <h2 id="wizard-title" className="modal-title">
            Průvodce prvním spuštěním ({step}/4)
          </h2>
          <span className="badge badge-sea">Tideland Launcher</span>
        </div>

        {step === 1 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
            <h3 className="card-title" style={{ margin: 0 }}>1. Podmínky použití</h3>
            <p className="modal-desc" style={{ margin: 0 }}>
              Launcher spouští hru lokálně výhradně na <code>127.0.0.1</code> v prohlížeči
              {isMac(browsers) ? ' Chrome, Edge nebo Brave (případně Arc či Safari).' : ' Chrome/Edge.'}{' '}
              Vývojové větve (<code>dev/*</code>) mohou mít nekompatibilní formát savů oproti stabilní
              verzi <code>main</code> — před přepnutím doporučujeme zálohovat savy.
            </p>
            <button
              type="button"
              className="btn"
              style={{ alignSelf: 'flex-start' }}
              onClick={() => onOpenDocs('https://github.com/rsvora-bit/Tideland-Launcher/blob/main/TERMS.md')}
            >
              Zobrazit celé podmínky použití (TERMS.md)
            </button>
            <label className="inline-group" style={{ cursor: 'pointer', marginTop: '6px' }}>
              <input
                type="checkbox"
                checked={termsAccepted}
                onChange={(e) => setTermsAccepted(e.target.checked)}
              />
              <span>Souhlasím s podmínkami použití (verze {CURRENT_TERMS_VERSION})</span>
            </label>
          </div>
        )}

        {step === 2 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
            <h3 className="card-title" style={{ margin: 0 }}>2. Složka pro data a savy</h3>
            <p className="modal-desc" style={{ margin: 0 }}>
              Zvolte složku pro uložení stažených verzí, záloh savů a profilů prohlížeče.
            </p>
            <div className="inline-group">
              <input
                type="text"
                readOnly
                className="input input-mono"
                value={customDataDir || dataDir}
              />
              <button type="button" className="btn btn-sea" onClick={() => void handlePickDir()}>
                Vybrat složku…
              </button>
            </div>
            {dirCheck && (
              <span className={`field-hint ${dirCheck.valid ? '' : 'field-error'}`}>
                {dirCheck.valid
                  ? `Složka je zapisovatelná · Volné místo: ${
                      dirCheck.freeBytes != null ? formatBytes(dirCheck.freeBytes) : 'neznámé'
                    }`
                  : dirCheck.error ?? 'Neplatná složka'}
              </span>
            )}
          </div>
        )}

        {step === 3 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
            <h3 className="card-title" style={{ margin: 0 }}>3. Režim a prohlížeč</h3>
            <div className="segmented" role="group" aria-label="Režim launcheru">
              <button
                type="button"
                className={`segmented-btn ${modeChoice === 'player' ? 'is-active' : ''}`}
                onClick={() => setModeChoice('player')}
              >
                Hráč / Kamarád
              </button>
              <button
                type="button"
                className={`segmented-btn ${modeChoice === 'developer' ? 'is-active' : ''}`}
                onClick={() => setModeChoice('developer')}
              >
                Vývojář
              </button>
            </div>
            <span className="field-hint">
              Detekovaný prohlížeč: <strong>{detectedBrowser}</strong>
            </span>
            {opensPlainWindow(config.browserChoice, browsers) && (
              <span className="field-hint">
                {detectedBrowser} neumí oddělený profil. Pro vlastní okno hry a oddělené savy
                nainstalujte Chrome, Edge nebo Brave.
              </span>
            )}
            <div className="segmented" role="group" aria-label="Výchozí profil">
              <button
                type="button"
                className={`segmented-btn ${profileMode === 'isolated' ? 'is-active' : ''}`}
                onClick={() => setProfileMode('isolated')}
              >
                Oddělený profil (čisté savy)
              </button>
              <button
                type="button"
                className={`segmented-btn ${profileMode === 'system' ? 'is-active' : ''}`}
                onClick={() => setProfileMode('system')}
              >
                Systémový profil
              </button>
            </div>
          </div>
        )}

        {step === 4 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            <h3 className="card-title" style={{ margin: 0 }}>4. Shrnutí a dokončení</h3>
            <div className="list-row">
              <div className="list-row-main">
                <div className="list-row-sub">
                  <span>Režim: {modeChoice === 'developer' ? 'Vývojář' : 'Hráč / Kamarád'}</span>
                  <span>Profil: {profileMode === 'isolated' ? 'Oddělený' : 'Systémový'}</span>
                  <span>Složka: {customDataDir || dataDir}</span>
                </div>
              </div>
            </div>
            <span className="field-hint">
              Po dokončení se otevře hlavní obrazovka. Hra se nestáhne automaticky, dokud sami
              nekliknete na Nainstalovat.
            </span>
          </div>
        )}

        <div className="modal-actions" style={{ marginTop: '16px', justifyContent: 'space-between' }}>
          <button
            type="button"
            className="btn"
            disabled={step === 1 || saving}
            onClick={() => setStep((s) => (s > 1 ? ((s - 1) as 1 | 2 | 3 | 4) : s))}
          >
            Zpět
          </button>
          {step < 4 ? (
            <button
              type="button"
              className="btn btn-primary"
              disabled={(step === 1 && !termsAccepted) || (step === 2 && dirCheck !== null && !dirCheck.valid)}
              onClick={() => setStep((s) => (s < 4 ? ((s + 1) as 1 | 2 | 3 | 4) : s))}
            >
              Další
            </button>
          ) : (
            <button
              type="button"
              className="btn btn-primary"
              disabled={saving}
              onClick={() => void handleFinish()}
            >
              {saving ? 'Ukládám…' : 'Dokončit'}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
