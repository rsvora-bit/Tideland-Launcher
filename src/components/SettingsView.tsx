import { useEffect, useState } from 'react';
import type {
  BenchmarkWindowSize,
  BrowserChoice,
  BrowserDetection,
  DevRepoStatus,
  LauncherConfig,
  ProfileMode,
} from '../types';

interface SettingsViewProps {
  config: LauncherConfig;
  effectivePort: number;
  browsers: BrowserDetection;
  devStatus: DevRepoStatus;
  firstInstalledVersionId: string | null;
  buildRunning: boolean;
  dataDir: string;
  isolatedProfileDir: string;
  onSaveConfig: (next: LauncherConfig) => Promise<void>;
  onPickDevRepo: () => void;
  onPickCustomBrowser: () => void;
  onRefreshDevStatus: () => void;
  onBuildDev: () => void;
  onCancelBuild: () => void;
  onExportDiagnostics: () => void;
  onExportConfig: () => void;
  onImportConfig: () => void;
  onOpenFolder: (
    target: 'data' | 'backups' | 'versions' | 'gitCache' | 'isolatedProfile' | 'devRepo'
  ) => void;
}

const WINDOW_SIZE_OPTIONS: Array<[BenchmarkWindowSize, string]> = [
  ['default', 'Výchozí'],
  ['1280x720', '1280×720'],
  ['1600x900', '1600×900'],
  ['1920x1080', '1920×1080'],
  ['maximized', 'Maximalizované'],
];

export function SettingsView({
  config,
  effectivePort,
  browsers,
  devStatus,
  firstInstalledVersionId,
  buildRunning,
  dataDir,
  isolatedProfileDir,
  onSaveConfig,
  onPickDevRepo,
  onPickCustomBrowser,
  onRefreshDevStatus,
  onBuildDev,
  onCancelBuild,
  onExportDiagnostics,
  onExportConfig,
  onImportConfig,
  onOpenFolder,
}: SettingsViewProps) {
  const [portInput, setPortInput] = useState(String(config.port));
  const [portError, setPortError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [newProfileName, setNewProfileName] = useState('');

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
    const maxAllowed = config.perChannelPort ? 65534 : 65535;
    if (!Number.isInteger(num) || num < 1024 || num > maxAllowed) {
      setPortError(`Port musí být celé číslo od 1024 do ${maxAllowed}.`);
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
            Konfigurace serveru, prohlížeče, benchmark voleb, sledování větví a diagnostiky.
          </p>
        </div>
        <div className="inline-group" style={{ flexWrap: 'wrap' }}>
          <button type="button" className="btn" onClick={onExportConfig}>
            Exportovat nastavení
          </button>
          <button type="button" className="btn" onClick={onImportConfig}>
            Importovat nastavení
          </button>
          <button type="button" className="btn btn-sea" onClick={onExportDiagnostics}>
            Export diagnostiky
          </button>
          <button type="button" className="btn" onClick={() => onOpenFolder('data')}>
            Otevřít datovou složku launcheru
          </button>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">Režim použití</h2>
        </div>

        <div className="toggle-row" style={{ marginBottom: '12px' }}>
          <div>
            <div className="field-label">Režim vývojáře (zobrazit pokročilé info)</div>
            <div className="field-hint">
              Zobrazí logy, commit hashe, CI stav, správu git-cache, lokální dev složku,
              porty/profily pro jednotlivé sloty a záložku Benchmarky.
            </div>
          </div>
          <input
            type="checkbox"
            aria-label="Režim vývojáře"
            className="toggle-checkbox"
            checked={config.developerMode ?? false}
            onChange={(e) => commitConfig({ developerMode: e.target.checked })}
          />
        </div>

        <div className="toggle-row">
          <div>
            <div className="field-label">Režim pro kamaráda (zjednodušené rozhraní)</div>
            <div className="field-hint">
              Skryje vývojářské nástroje (lokální dev repozitář, benchmark přepínače a dev/*
              větve) a ponechá přehledné spouštění stabilní verze, aktualizace a zálohy savů.
            </div>
          </div>
          <input
            type="checkbox"
            aria-label="Režim pro kamaráda"
            className="toggle-checkbox"
            checked={config.friendMode}
            onChange={(e) => {
              const checked = e.target.checked;
              const patch: Partial<LauncherConfig> = { friendMode: checked };
              if (checked && config.activeSource === 'dev' && firstInstalledVersionId) {
                patch.activeSource = `version:${firstInstalledVersionId}`;
              }
              void commitConfig(patch);
            }}
          />
        </div>
      </section>

      <div className="two-col-grid">
        <section className="glass-card">
          <div className="card-header-row">
            <h2 className="card-title">Lokální HTTP server</h2>
          </div>

          <div className="field-row">
            <label className="field-label" htmlFor="port-input">
              Základní port na 127.0.0.1 (výchozí 4173, aktivní nyní :{effectivePort})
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

          {!config.friendMode && (config.developerMode ?? false) && (
            <div className="toggle-row" style={{ marginTop: '12px' }}>
              <div>
                <div className="field-label">
                  Oddělený port kanálů (<code>main</code> na :{config.port}, <code>dev</code> na :
                  {Math.min(65535, config.port + 1)})
                </div>
                <div className="field-hint">
                  Zabraňuje nechtěnému sdílení nekompatibilních savů mezi stabilním a vývojovým
                  kanálem.
                </div>
              </div>
              <input
                type="checkbox"
                aria-label="Oddělený port kanálů"
                className="toggle-checkbox"
                checked={config.perChannelPort}
                onChange={(e) => commitConfig({ perChannelPort: e.target.checked })}
              />
            </div>
          )}

          <p className="field-hint" style={{ marginTop: '12px', marginBottom: 0 }}>
            Lokální HTTP server běží přímo uvnitř procesu launcheru — po zavření okna se port na{' '}
            <code>127.0.0.1</code> vždy automaticky uvolní.
          </p>

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">Automaticky aktivovat nově sestavenou verzi</div>
              <div className="field-hint">
                Po dokončení buildu větve automaticky přepne aktivní kanál na novou verzi.
              </div>
            </div>
            <input
              type="checkbox"
              aria-label="Automaticky aktivovat nově sestavenou verzi"
              className="toggle-checkbox"
              checked={config.autoActivateUpdatedBuild ?? true}
              onChange={(e) => commitConfig({ autoActivateUpdatedBuild: e.target.checked })}
            />
          </div>

          {(config.developerMode ?? false) && (
            <div className="toggle-row" style={{ marginTop: '12px' }}>
              <div>
                <div className="field-label">Nahrazovat nepřipnutý slot stejného commitu</div>
                <div className="field-hint">
                  Při přestavění stejné větve a commitu atomicky nahradí stávající nepřipnutý slot
                  místo vytváření kopií (-2).
                </div>
              </div>
              <input
                type="checkbox"
                aria-label="Nahrazovat nepřipnutý slot stejného commitu"
                className="toggle-checkbox"
                checked={config.replaceSameCommitSlot ?? true}
                onChange={(e) => commitConfig({ replaceSameCommitSlot: e.target.checked })}
              />
            </div>
          )}

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">Minimalizovat do oznamovací oblasti (System Tray) při zavření</div>
              <div className="field-hint">
                Při zavření okna zůstane launcher běžet v trayi; ukončit ho lze z kontextového menu.
              </div>
            </div>
            <input
              type="checkbox"
              aria-label="Minimalizovat do oznamovací oblasti při zavření"
              className="toggle-checkbox"
              checked={config.minimizeToTrayOnClose ?? false}
              onChange={(e) => commitConfig({ minimizeToTrayOnClose: e.target.checked })}
            />
          </div>

          <div className="toggle-row" style={{ marginTop: '12px' }}>
            <div>
              <div className="field-label">Systémová notifikace po dokončení buildu</div>
              <div className="field-hint">
                Zobrazí upozornění Windows, pokud okno launcheru zrovna není aktivní.
              </div>
            </div>
            <input
              type="checkbox"
              aria-label="Systémová notifikace po dokončení buildu"
              className="toggle-checkbox"
              checked={config.notifyOnBuildComplete ?? true}
              onChange={(e) => commitConfig({ notifyOnBuildComplete: e.target.checked })}
            />
          </div>

          {!config.friendMode && (
            <p className="field-hint" style={{ marginTop: '12px', marginBottom: 0 }}>
              Klávesové zkratky: <code>Ctrl+L</code> Logy · <code>F5</code> Zkontrolovat aktualizace ·{' '}
              <code>Ctrl+Enter</code> HRÁT
            </p>
          )}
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

          <div className="field-row" style={{ marginTop: '14px' }}>
            <span className="field-label">Pojmenované profily prohlížeče</span>
            <div className="item-list">
              {(config.browserProfiles ?? []).map((prof) => {
                const isDefault = (config.defaultProfileId ?? config.profileMode) === prof.id;
                const isBuiltin = prof.id === 'system' || prof.id === 'isolated';
                return (
                  <div key={prof.id} className="list-row" style={{ padding: '8px 10px' }}>
                    <div className="list-row-main">
                      <div className="list-row-title">
                        <span>{prof.name}</span>
                        <span className="badge">{prof.mode === 'system' ? 'Systémový' : 'Izolovaný'}</span>
                        {isDefault && <span className="badge badge-sea">Výchozí</span>}
                      </div>
                    </div>
                    <div className="list-row-actions">
                      {!isDefault && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          onClick={() =>
                            commitConfig({
                              defaultProfileId: prof.id,
                              profileMode: prof.mode,
                            })
                          }
                        >
                          Nastavit výchozí
                        </button>
                      )}
                      {!isBuiltin && (
                        <button
                          type="button"
                          className="btn btn-danger"
                          onClick={() => {
                            const nextProfiles = (config.browserProfiles ?? []).filter(
                              (p) => p.id !== prof.id
                            );
                            const nextDefault =
                              isDefault ? 'system' : config.defaultProfileId;
                            commitConfig({
                              browserProfiles: nextProfiles,
                              defaultProfileId: nextDefault,
                              profileMode: isDefault ? 'system' : config.profileMode,
                            });
                          }}
                        >
                          Smazat
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
            <div className="inline-group" style={{ marginTop: '8px' }}>
              <input
                type="text"
                className="input"
                placeholder="Název nového izolovaného profilu (např. Testování)…"
                value={newProfileName}
                onChange={(e) => setNewProfileName(e.target.value)}
              />
              <button
                type="button"
                className="btn btn-sea"
                disabled={!newProfileName.trim() || saving}
                onClick={() => {
                  const trimmed = newProfileName.trim();
                  const safeId =
                    'prof-' +
                    trimmed
                      .toLowerCase()
                      .replace(/[^a-z0-9]+/g, '-')
                      .replace(/^-+|-+$/g, '')
                      .slice(0, 24) +
                    '-' +
                    Date.now().toString(36).slice(-4);
                  const next = [
                    ...(config.browserProfiles ?? []),
                    { id: safeId, name: trimmed, mode: 'isolated' as const },
                  ];
                  setNewProfileName('');
                  void commitConfig({ browserProfiles: next });
                }}
              >
                + Přidat profil
              </button>
            </div>
          </div>
        </section>
      </div>

      {!config.friendMode && (config.developerMode ?? false) && (
        <>
          <section className="glass-card">
            <div className="card-header-row">
              <h2 className="card-title">Benchmark &amp; výkonnostní testy</h2>
              <span className="badge badge-warn">Testovací volby</span>
            </div>

            <div className="item-list">
              <div className="toggle-row">
                <div>
                  <div className="field-label">
                    Bez limitu FPS pro benchmark (<code>--disable-frame-rate-limit</code>)
                  </div>
                  <div className="field-hint">
                    Pozor: pokud už běží jiná instance Chromu bez odděleného profilu, Chrome může
                    tento přepínač ignorovat.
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

              <div className="toggle-row">
                <div>
                  <div className="field-label">
                    Vypnout GPU VSync (<code>--disable-gpu-vsync</code>)
                  </div>
                  <div className="field-hint">
                    Samostatný testovací přepínač pro měření bez synchronizace snímků (stejné
                    omezení jedné instance Chromu bez odděleného profilu).
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Vypnout GPU VSync"
                  className="toggle-checkbox"
                  checked={config.benchmarkDisableVsync}
                  onChange={(e) => commitConfig({ benchmarkDisableVsync: e.target.checked })}
                />
              </div>

              <div className="field-row">
                <span className="field-label">Velikost okna pro benchmark</span>
                <div className="segmented" role="group" aria-label="Velikost okna benchmarku">
                  {WINDOW_SIZE_OPTIONS.map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      className={config.benchmarkWindowSize === val ? 'active' : ''}
                      onClick={() => commitConfig({ benchmarkWindowSize: val })}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </div>
          </section>

          <section className="glass-card">
            <div className="card-header-row">
              <h2 className="card-title">Sledování větví &amp; Dev repozitář Tideland</h2>
              <div className="inline-group">
                <button type="button" className="btn" onClick={onRefreshDevStatus}>
                  Obnovit stav
                </button>
                <button type="button" className="btn" onClick={() => onOpenFolder('gitCache')}>
                  Otevřít git-cache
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

            <div className="toggle-row" style={{ marginBottom: '12px' }}>
              <div>
                <div className="field-label">Automaticky sledovat nejnovější větev dev/*</div>
                <div className="field-hint">
                  Aktuálně sledované větve:{' '}
                  <code>{config.trackedBranches.join(', ') || 'main'}</code>
                </div>
              </div>
              <input
                type="checkbox"
                aria-label="Automaticky sledovat nejnovější dev větev"
                className="toggle-checkbox"
                checked={config.autoTrackLatestDev}
                onChange={(e) => commitConfig({ autoTrackLatestDev: e.target.checked })}
              />
            </div>

            <div className="field-row">
              <label className="field-label" htmlFor="dev-repo-path-input">
                Cesta k lokální složce s repozitářem Tideland (pouze ke čtení + explicitní{' '}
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
              <span
                className="field-hint"
                style={{ fontFamily: 'var(--font-mono)', fontSize: '11px' }}
              >
                Data: {dataDir} · Profil: {isolatedProfileDir}
              </span>
            </div>
          </section>
        </>
      )}
    </>
  );
}
