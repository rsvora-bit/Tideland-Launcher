import { useEffect, useState } from 'react';
import type {
  BrowserChoice,
  BrowserDetection,
  DevRepoStatus,
  LauncherConfig,
  ProfileMode,
} from '../types';

interface SettingsViewProps {
  config: LauncherConfig;
  browsers: BrowserDetection;
  devStatus: DevRepoStatus;
  buildRunning: boolean;
  dataDir: string;
  isolatedProfileDir: string;
  onSaveConfig: (next: LauncherConfig) => Promise<void>;
  onPickDevRepo: () => void;
  onPickCustomBrowser: () => void;
  onRefreshDevStatus: () => void;
  onBuildDev: () => void;
  onCancelBuild: () => void;
  onOpenFolder: (
    target: 'data' | 'backups' | 'versions' | 'isolatedProfile' | 'devRepo'
  ) => void;
}

export function SettingsView({
  config,
  browsers,
  devStatus,
  buildRunning,
  dataDir,
  isolatedProfileDir,
  onSaveConfig,
  onPickDevRepo,
  onPickCustomBrowser,
  onRefreshDevStatus,
  onBuildDev,
  onCancelBuild,
  onOpenFolder,
}: SettingsViewProps) {
  const [portInput, setPortInput] = useState(String(config.port));
  const [portError, setPortError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setPortInput(String(config.port));
  }, [config.port]);

  const commitConfig = async (patch: Partial<LauncherConfig>) => {
    setPortError(null);
    setSaving(true);
    try {
      await onSaveConfig({ ...config, ...patch });
    } finally {
      setSaving(false);
    }
  };

  const handleApplyPort = async () => {
    const num = Number(portInput.trim());
    if (!Number.isInteger(num) || num < 1024 || num > 65535) {
      setPortError('Port musí být celé číslo od 1024 do 65535.');
      return;
    }
    setPortError(null);
    await commitConfig({ port: num });
  };

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Nastavení</h1>
          <p className="view-subtitle">
            Konfigurace HTTP serveru, systémového prohlížeče, profilů a lokálního dev repozitáře.
          </p>
        </div>
        <div className="inline-group">
          <button type="button" className="btn" onClick={() => onOpenFolder('data')}>
            Otevřít datovou složku launcheru
          </button>
        </div>
      </div>

      <div className="two-col-grid">
        <section className="glass-card">
          <div className="card-header-row">
            <h2 className="card-title">Lokální HTTP server</h2>
          </div>

          <div className="field-row">
            <label className="field-label" htmlFor="port-input">
              Port serveru na 127.0.0.1 (výchozí 4173)
            </label>
            <div className="inline-group">
              <input
                id="port-input"
                type="number"
                min={1024}
                max={65535}
                className="input input-mono"
                value={portInput}
                onChange={(e) => setPortInput(e.target.value)}
              />
              <button
                type="button"
                className="btn btn-sea"
                disabled={saving}
                onClick={handleApplyPort}
              >
                Uložit port
              </button>
            </div>
            {portError && (
              <span style={{ color: 'var(--error)', fontSize: '12px' }}>{portError}</span>
            )}
            <span className="field-hint">
              Savy v prohlížeči (<code>localStorage</code>) jsou vázané na přesný port. Pokud je
              port obsazený, launcher zobrazí chybu a nikdy ho tiše nezmění.
            </span>
          </div>

          <div className="toggle-row" style={{ marginTop: '14px' }}>
            <div>
              <div className="field-label">Ukončit server při zavření launcheru</div>
              <div className="field-hint">
                Po zavření okna korektně uvolní port na 127.0.0.1, aby nezůstával viset proces.
              </div>
            </div>
            <input
              type="checkbox"
              aria-label="Ukončit server při zavření launcheru"
              className="toggle-checkbox"
              checked={config.autoStopServerOnExit}
              onChange={(e) => commitConfig({ autoStopServerOnExit: e.target.checked })}
            />
          </div>
        </section>

        <section className="glass-card">
          <div className="card-header-row">
            <h2 className="card-title">Prohlížeč &amp; profil</h2>
          </div>

          <div className="field-row">
            <span className="field-label">Prohlížeč pro režim --app</span>
            <div className="segmented" role="group" aria-label="Výběr prohlížeče">
              {(
                [
                  ['auto', 'Auto'],
                  ['chrome', 'Chrome'],
                  ['edge', 'Edge'],
                  ['custom', 'Vlastní'],
                ] as Array<[BrowserChoice, string]>
              ).map(([choice, label]) => (
                <button
                  key={choice}
                  type="button"
                  className={config.browserChoice === choice ? 'active' : ''}
                  onClick={() => commitConfig({ browserChoice: choice })}
                >
                  {label}
                </button>
              ))}
            </div>
            <div className="field-hint">
              Chrome: {browsers.chromePath ?? 'nenalezen'} · Edge:{' '}
              {browsers.edgePath ?? 'nenalezen'}
            </div>
          </div>

          {config.browserChoice === 'custom' && (
            <div className="field-row" style={{ marginTop: '10px' }}>
              <label className="field-label" htmlFor="custom-browser-input">
                Cesta k vlastnímu prohlížeči (.exe)
              </label>
              <div className="inline-group">
                <input
                  id="custom-browser-input"
                  type="text"
                  readOnly
                  className="input input-mono"
                  value={config.customBrowserPath ?? ''}
                  placeholder="Vyberte spustitelný soubor .exe…"
                />
                <button type="button" className="btn" onClick={onPickCustomBrowser}>
                  Vybrat…
                </button>
                <button
                  type="button"
                  className="btn"
                  disabled={!config.customBrowserPath || saving}
                  onClick={() => commitConfig({ customBrowserPath: null })}
                >
                  Vymazat cestu
                </button>
              </div>
            </div>
          )}

          <div className="field-row" style={{ marginTop: '14px' }}>
            <span className="field-label">Režim profilu prohlížeče</span>
            <div className="segmented" role="group" aria-label="Režim profilu">
              {(
                [
                  ['system', 'Systémový Chrome'],
                  ['isolated', 'Oddělený profil'],
                ] as Array<[ProfileMode, string]>
              ).map(([mode, label]) => (
                <button
                  key={mode}
                  type="button"
                  className={config.profileMode === mode ? 'active' : ''}
                  onClick={() => commitConfig({ profileMode: mode })}
                >
                  {label}
                </button>
              ))}
            </div>
            <span className="field-hint">
              <strong>Systémový Chrome</strong> sdílí savy se stejným portem v běžném Chromu,
              zatímco <strong>Oddělený profil</strong> má vlastní čisté savy ve složce{' '}
              <code>browser-profiles\isolated</code>.
            </span>
          </div>
        </section>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">Benchmark &amp; výkonnostní testy</h2>
          <span className="badge badge-warn">Testovací volba</span>
        </div>

        <div className="toggle-row">
          <div>
            <div className="field-label">
              Bez limitu FPS pro benchmark (<code>--disable-frame-rate-limit</code>)
            </div>
            <div className="field-hint">
              Testovací volba pro GPU benchmarky. Pozor: pokud už běží jiná instance Chromu bez
              odděleného profilu, Chrome může tento přepínač ignorovat.
            </div>
          </div>
          <input
            type="checkbox"
            aria-label="Bez limitu FPS pro benchmark"
            className="toggle-checkbox"
            checked={config.benchmarkUnboundedFps}
            onChange={(e) => commitConfig({ benchmarkUnboundedFps: e.target.checked })}
          />
        </div>
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">Dev repozitář hry Tideland</h2>
          <div className="inline-group">
            <button type="button" className="btn" onClick={onRefreshDevStatus}>
              Obnovit stav
            </button>
            <button
              type="button"
              className="btn"
              disabled={!devStatus.valid}
              onClick={() => onOpenFolder('devRepo')}
            >
              Otevřít složku repa
            </button>
          </div>
        </div>

        <div className="field-row">
          <label className="field-label" htmlFor="dev-repo-path-input">
            Cesta ke složce s repozitářem Tideland (pouze ke čtení + explicitní{' '}
            <code>npm run build</code>)
          </label>
          <div className="inline-group">
            <input
              id="dev-repo-path-input"
              type="text"
              readOnly
              className="input input-mono"
              value={config.devRepoPath ?? ''}
              placeholder="Zatím nevybrána žádná složka…"
            />
            <button type="button" className="btn btn-sea" onClick={onPickDevRepo}>
              Vybrat složku…
            </button>
            {buildRunning ? (
              <button type="button" className="btn btn-danger" onClick={onCancelBuild}>
                Zrušit build
              </button>
            ) : (
              <button
                type="button"
                className="btn"
                disabled={!devStatus.valid}
                onClick={onBuildDev}
              >
                Sestavit
              </button>
            )}
          </div>
          {devStatus.valid ? (
            <span className="field-hint">
              Větev: <code>{devStatus.gitBranch ?? '—'}</code> · Commit:{' '}
              <code>{devStatus.gitCommit ?? '—'}</code> ·{' '}
              {devStatus.distReady
                ? `dist/ připraveno (${devStatus.distModifiedAt ?? ''})`
                : 'dist/ zatím neexistuje'}
            </span>
          ) : devStatus.validationError ? (
            <span style={{ color: 'var(--error)', fontSize: '12px' }}>
              {devStatus.validationError}
            </span>
          ) : null}
        </div>

        <div className="inline-group" style={{ marginTop: '14px', flexWrap: 'wrap' }}>
          <button type="button" className="btn" onClick={() => onOpenFolder('isolatedProfile')}>
            Otevřít oddělený profil
          </button>
          <button type="button" className="btn" onClick={() => onOpenFolder('backups')}>
            Otevřít složku záloh
          </button>
          <span className="field-hint" style={{ fontFamily: 'var(--font-mono)', fontSize: '11px' }}>
            Data: {dataDir} · Profil: {isolatedProfileDir}
          </span>
        </div>
      </section>
    </>
  );
}
