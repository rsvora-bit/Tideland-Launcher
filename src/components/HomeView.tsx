import { formatBytes } from '../api/launcher';
import type {
  ChangelogPreview,
  DevRepoStatus,
  InstalledVersion,
  LauncherConfig,
  ServerStatus,
} from '../types';

interface HomeViewProps {
  loading: boolean;
  error: string | null;
  config: LauncherConfig;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  versions: InstalledVersion[];
  changelog: ChangelogPreview | null;
  buildRunning: boolean;
  onSelectSource: (source: string) => void;
  onPickDevRepo: () => void;
  onBuildDev: () => void;
  onCancelBuild: () => void;
  onStartServerOnly: () => void;
  onStopServer: () => void;
  onGoToVersions: () => void;
  onRetry: () => void;
}

export function HomeView({
  loading,
  error,
  config,
  server,
  devStatus,
  versions,
  changelog,
  buildRunning,
  onSelectSource,
  onPickDevRepo,
  onBuildDev,
  onCancelBuild,
  onStartServerOnly,
  onStopServer,
  onGoToVersions,
  onRetry,
}: HomeViewProps) {
  if (loading) {
    return (
      <div className="loading-state">
        <strong>Načítám přehled launcheru…</strong>
        <span>Ověřuji konfiguraci, lokální dev repozitář a nainstalované verze.</span>
      </div>
    );
  }

  if (error) {
    return (
      <div className="banner banner-error">
        <span>{error}</span>
        <button type="button" className="btn" onClick={onRetry}>
          Zkusit znovu
        </button>
      </div>
    );
  }

  const isDev = config.activeSource === 'dev';
  const activeVersion = !isDev
    ? versions.find((v) => `version:${v.id}` === config.activeSource) ?? null
    : null;

  let statusBadge: { label: string; cls: string };
  if (server.running) {
    statusBadge = { label: 'Server běží', cls: 'badge-success' };
  } else if (buildRunning) {
    statusBadge = { label: 'Sestavuje se', cls: 'badge-warn' };
  } else if (isDev) {
    if (!devStatus.configured) {
      statusBadge = { label: 'Chybí repozitář', cls: 'badge-warn' };
    } else if (!devStatus.valid) {
      statusBadge = { label: 'Neplatná složka', cls: 'badge-error' };
    } else if (!devStatus.distReady) {
      statusBadge = { label: 'Chybí build', cls: 'badge-warn' };
    } else {
      statusBadge = { label: 'Připraveno', cls: 'badge-sea' };
    }
  } else if (activeVersion) {
    statusBadge = { label: 'Připraveno', cls: 'badge-sea' };
  } else {
    statusBadge = { label: 'Chybí build', cls: 'badge-error' };
  }

  const activeTitle = isDev
    ? devStatus.packageVersion
      ? `Dev build · v${devStatus.packageVersion}`
      : 'Dev build (lokální repozitář)'
    : activeVersion
      ? `${activeVersion.name}`
      : 'Vybraná verze nenalezena';

  return (
    <>
      <section className="glass-card hero-card">
        <div className="hero-top-row">
          <div>
            <div className="eyebrow">Aktivní kanál spuštění</div>
            <h1 className="hero-title">{activeTitle}</h1>
            <div className="inline-group" style={{ marginTop: '6px', flexWrap: 'wrap' }}>
              <span className={`badge ${statusBadge.cls}`}>{statusBadge.label}</span>
              {isDev && devStatus.valid && devStatus.gitBranch && (
                <span className="badge">
                  Větev: <strong style={{ color: 'var(--text-main)' }}>{devStatus.gitBranch}</strong>
                </span>
              )}
              {isDev && devStatus.hasUncommittedChanges && (
                <span className="badge badge-warn">
                  Neuložené změny ({devStatus.changedFilesCount})
                </span>
              )}
              {!isDev && activeVersion && (
                <span className="badge">
                  Zdroj: {activeVersion.source === 'github' ? 'GitHub Release' : 'Lokální ZIP'}
                </span>
              )}
            </div>
          </div>

          <div className="field-row" style={{ minWidth: '250px', maxWidth: '330px' }}>
            <label className="field-label" htmlFor="channel-select">
              Rychlé přepnutí kanálu
            </label>
            <select
              id="channel-select"
              className="select"
              value={config.activeSource}
              onChange={(e) => onSelectSource(e.target.value)}
            >
              <option value="dev">Dev build (lokální repozitář)</option>
              {!isDev && !activeVersion && (
                <option value={config.activeSource} disabled>
                  Chybějící verze ({config.activeSource.replace(/^version:/, '')})
                </option>
              )}
              {versions.map((ver) => (
                <option key={ver.id} value={`version:${ver.id}`}>
                  {ver.name} ({ver.version})
                </option>
              ))}
            </select>
          </div>
        </div>

        <div className="hero-meta-grid">
          <div className="meta-tile">
            <div className="meta-tile-label">{isDev ? 'Commit / stav' : 'Verze / ID'}</div>
            <div className="meta-tile-value" title={isDev ? devStatus.gitCommit ?? '' : activeVersion?.id ?? ''}>
              {isDev
                ? devStatus.gitCommit
                  ? `${devStatus.gitCommit}${devStatus.hasUncommittedChanges ? ' (upraveno)' : ''}`
                  : 'Nenalezen git commit'
                : activeVersion
                  ? `${activeVersion.version} · ${activeVersion.id}`
                  : '—'}
            </div>
          </div>

          <div className="meta-tile">
            <div className="meta-tile-label">{isDev ? 'Poslední dist/ build' : 'Nainstalováno'}</div>
            <div className="meta-tile-value">
              {isDev
                ? devStatus.distModifiedAt ?? 'Zatím nesestaveno'
                : activeVersion
                  ? `${activeVersion.installedAt} · ${formatBytes(activeVersion.sizeBytes)}`
                  : '—'}
            </div>
          </div>

          <div className="meta-tile">
            <div className="meta-tile-label">Lokální server</div>
            <div className="meta-tile-value">
              {server.running ? `Běží na 127.0.0.1:${server.port}` : `Připraven na :${config.port}`}
            </div>
          </div>

          <div className="meta-tile">
            <div className="meta-tile-label">Prohlížeč &amp; profil</div>
            <div className="meta-tile-value">
              {config.profileMode === 'system' ? 'Systémový profil' : 'Oddělený profil'} ·{' '}
              {config.browserChoice.toUpperCase()}
            </div>
          </div>
        </div>

        {isDev && !devStatus.configured && (
          <div className="banner banner-warn">
            <span>
              Vyber složku lokálního repozitáře <strong>Tideland</strong>, nebo naimportuj hotový{' '}
              <code>.zip</code> build v Knihovně verzí.
            </span>
            <div className="inline-group">
              <button type="button" className="btn btn-sea" onClick={onPickDevRepo}>
                Vybrat repozitář…
              </button>
              <button type="button" className="btn" onClick={onGoToVersions}>
                Knihovna verzí
              </button>
            </div>
          </div>
        )}

        {isDev && devStatus.configured && !devStatus.valid && (
          <div className="banner banner-error">
            <span>{devStatus.validationError ?? 'Vybraná složka není platným repozitářem Tideland.'}</span>
            <button type="button" className="btn" onClick={onPickDevRepo}>
              Změnit složku…
            </button>
          </div>
        )}

        <div className="inline-group" style={{ flexWrap: 'wrap' }}>
          {isDev && (
            <>
              <button type="button" className="btn" onClick={onPickDevRepo}>
                {devStatus.configured ? 'Změnit dev složku…' : 'Vybrat dev složku…'}
              </button>
              {buildRunning ? (
                <button type="button" className="btn btn-danger" onClick={onCancelBuild}>
                  Zrušit sestavení
                </button>
              ) : (
                <button
                  type="button"
                  className="btn btn-sea"
                  disabled={!devStatus.valid}
                  onClick={onBuildDev}
                >
                  Sestavit dev build
                </button>
              )}
            </>
          )}

          {server.running ? (
            <button type="button" className="btn btn-danger" onClick={onStopServer}>
              Zastavit HTTP server
            </button>
          ) : (
            <button
              type="button"
              className="btn"
              disabled={isDev ? !devStatus.distReady : !activeVersion}
              onClick={onStartServerOnly}
            >
              Spustit jen HTTP server
            </button>
          )}
        </div>
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">Novinky</h2>
            <span className="field-hint">
              {changelog ? changelog.sourceLabel : 'Přehled změn z aktivního buildu'}
            </span>
          </div>
          {changelog && (
            <span className="badge badge-sea">{changelog.sectionTitle}</span>
          )}
        </div>

        {!changelog ? (
          <div className="empty-state">
            <strong>Poznámky ke změnám nejsou k dispozici</strong>
            <span>
              {isDev
                ? 'Po připojení lokálního repozitáře Tideland se zde bezpečně zobrazí první sekce ze souboru CHANGELOG.md.'
                : 'U lokálně importovaného buildu nejsou přiloženy poznámky k vydání. Přehled verzí najdeš v Knihovně verzí.'}
            </span>
          </div>
        ) : changelog.entries.length === 0 ? (
          <div className="empty-state">
            <strong>Sekce novinek je prázdná</strong>
            <span>Soubor CHANGELOG.md neobsahuje žádné odrážky v nejnovější sekci.</span>
          </div>
        ) : (
          <div className="changelog-list">
            {changelog.entries.map((entry, idx) => {
              if (entry.kind === 'subheading') {
                return (
                  <div key={idx} className="changelog-sub">
                    {entry.text}
                  </div>
                );
              }
              if (entry.kind === 'bullet') {
                return (
                  <div key={idx} className="changelog-bullet">
                    {entry.text}
                  </div>
                );
              }
              return (
                <div key={idx} className="changelog-text">
                  {entry.text}
                </div>
              );
            })}
            {changelog.truncated && (
              <div className="field-hint" style={{ marginTop: '6px' }}>
                Zobrazena pouze nejnovější sekce změn.
              </div>
            )}
          </div>
        )}
      </section>
    </>
  );
}
