import { useEffect, useMemo, useState } from 'react';
import { formatBytes, launcherApi } from '../api/launcher';
import type {
  BranchUpdateInfo,
  BuildStatusEvent,
  DevRepoStatus,
  InstalledVersion,
  LauncherConfig,
  ServerStatus,
  StructuredChangelog,
  UpdateCheckResult,
} from '../types';
import { ChangelogPanel } from './ChangelogPanel';

interface HomeViewProps {
  loading: boolean;
  error: string | null;
  config: LauncherConfig;
  effectivePort: number;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  versions: InstalledVersion[];
  changelog: StructuredChangelog | null;
  lastUpdates: UpdateCheckResult | null;
  checkingUpdates: boolean;
  buildRunning: boolean;
  buildStatus: BuildStatusEvent | null;
  onSelectSource: (source: string) => void;
  onPickDevRepo: () => void;
  onBuildDev: () => void;
  onCancelBuild: () => void;
  onCheckUpdates: () => void;
  onBuildBranch: (branch: string) => void;
  onStartServerOnly: () => void;
  onStopServer: () => void;
  onGoToVersions: () => void;
  onGoToSettings: () => void;
  onOpenReleaseUrl: (url: string) => void;
  onRetry: () => void;
}

function parseMajorMinor(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const match = raw.trim().replace(/^v/i, '').match(/^(\d+)\.(\d+)/);
  return match ? `${match[1]}.${match[2]}` : null;
}

export function HomeView({
  loading,
  error,
  config,
  effectivePort,
  server,
  devStatus,
  versions,
  changelog,
  lastUpdates,
  checkingUpdates,
  buildRunning,
  buildStatus,
  onSelectSource,
  onPickDevRepo,
  onBuildDev,
  onCancelBuild,
  onCheckUpdates,
  onBuildBranch,
  onStartServerOnly,
  onStopServer,
  onGoToVersions,
  onGoToSettings,
  onOpenReleaseUrl,
  onRetry,
}: HomeViewProps) {
  const [expandedChangelogOpen, setExpandedChangelogOpen] = useState(false);
  const [parsedReleaseNotes, setParsedReleaseNotes] = useState<StructuredChangelog | null>(null);

  useEffect(() => {
    if (!expandedChangelogOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setExpandedChangelogOpen(false);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [expandedChangelogOpen]);

  const isDev = config.activeSource === 'dev';
  const activeVersion = !isDev
    ? versions.find((v) => `version:${v.id}` === config.activeSource) ?? null
    : null;

  // Parse release notes for active GitHub version or latest release from update check.
  const activeReleaseBody = useMemo(() => {
    if (activeVersion?.releaseNotes && activeVersion.releaseNotes.trim().length > 0) {
      return { tag: activeVersion.releaseTag ?? activeVersion.version, body: activeVersion.releaseNotes };
    }
    const firstRel = lastUpdates?.releases?.[0];
    if (firstRel && firstRel.body.trim().length > 0) {
      return { tag: firstRel.tagName, body: firstRel.body };
    }
    return null;
  }, [activeVersion, lastUpdates]);

  useEffect(() => {
    let cancelled = false;
    if (!activeReleaseBody) {
      setParsedReleaseNotes(null);
      return;
    }
    void launcherApi
      .parseReleaseNotes(activeReleaseBody.tag, activeReleaseBody.body)
      .then((res) => {
        if (!cancelled) setParsedReleaseNotes(res);
      })
      .catch(() => {
        if (!cancelled) setParsedReleaseNotes(null);
      });
    return () => {
      cancelled = true;
    };
  }, [activeReleaseBody]);

  // Quick slot pills (Lokální dev, latest Main, latest Dev branch, plus pinned slots)
  const quickSlots = useMemo(() => {
    const list: Array<{ source: string; label: string; tag?: string }> = [];
    if (!config.friendMode && devStatus.configured) {
      list.push({ source: 'dev', label: 'Lokální dev', tag: devStatus.gitCommit ?? undefined });
    }

    const latestMain = versions.find(
      (v) => v.source === 'branch' && v.branch === 'main'
    );
    if (latestMain) {
      list.push({
        source: `version:${latestMain.id}`,
        label: 'Main',
        tag: latestMain.commitSha?.slice(0, 7) ?? latestMain.version,
      });
    }

    const latestDevBranch = versions.find(
      (v) => v.source === 'branch' && v.branch?.startsWith('dev/')
    );
    if (latestDevBranch) {
      list.push({
        source: `version:${latestDevBranch.id}`,
        label: 'Dev větev',
        tag: latestDevBranch.commitSha?.slice(0, 7) ?? latestDevBranch.version,
      });
    }

    for (const ver of versions) {
      const src = `version:${ver.id}`;
      if (ver.pinned && !list.some((item) => item.source === src)) {
        list.push({
          source: src,
          label: ver.name,
          tag: ver.commitSha?.slice(0, 7) ?? ver.version,
        });
      }
    }

    if (list.length === 0 && versions[0]) {
      list.push({
        source: `version:${versions[0].id}`,
        label: versions[0].name,
        tag: versions[0].version,
      });
    }
    return list;
  }, [config.friendMode, devStatus.configured, devStatus.gitCommit, versions]);

  // Find relevant branch update info
  const activeBranchUpdate: BranchUpdateInfo | null = useMemo(() => {
    if (!lastUpdates) return null;
    if (activeVersion?.branch) {
      return (
        lastUpdates.branchUpdates.find((b) => b.branch === activeVersion.branch) ?? null
      );
    }
    return (
      lastUpdates.branchUpdates.find((b) => b.updateAvailable) ??
      lastUpdates.branchUpdates[0] ??
      null
    );
  }, [lastUpdates, activeVersion]);

  const totalPendingBranchUpdates = useMemo(
    () => (lastUpdates?.branchUpdates ?? []).filter((b) => b.updateAvailable).length,
    [lastUpdates]
  );

  // Detect mixed main/release + dev channel or multiple major.minor versions sharing one port & system profile
  const hasMixedSaveRisk = useMemo(() => {
    if (config.perChannelPort || config.profileMode === 'isolated') return false;
    const hasMainOrRelease = versions.some(
      (v) => v.branch === 'main' || v.source === 'github'
    );
    const hasDevChannel =
      (config.activeSource === 'dev' && devStatus.valid) ||
      versions.some((v) => v.branch?.startsWith('dev/'));

    const distinctMinorVersions = new Set<string>();
    for (const ver of versions) {
      const mm = parseMajorMinor(ver.version) ?? parseMajorMinor(ver.releaseTag);
      if (mm) distinctMinorVersions.add(mm);
    }
    if (!config.friendMode && devStatus.valid) {
      const devMm = parseMajorMinor(devStatus.packageVersion);
      if (devMm) distinctMinorVersions.add(devMm);
    }

    return (hasMainOrRelease && hasDevChannel) || distinctMinorVersions.size > 1;
  }, [
    config.perChannelPort,
    config.profileMode,
    config.activeSource,
    config.friendMode,
    devStatus.valid,
    devStatus.packageVersion,
    versions,
  ]);

  if (loading) {
    return (
      <div className="loading-state">
        <strong>Načítám přehled launcheru…</strong>
        <span>Ověřuji konfiguraci, lokální repozitář a nainstalované verze.</span>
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

  let statusBadge: { label: string; cls: string };
  if (server.running) {
    statusBadge = { label: 'Server běží', cls: 'badge-success' };
  } else if (buildRunning) {
    statusBadge = { label: 'Sestavuje se', cls: 'badge-warn' };
  } else if (isDev) {
    if (!devStatus.configured) {
      statusBadge = { label: 'Chybí zdroj', cls: 'badge-warn' };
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
    ? config.friendMode
      ? 'Vyberte verzi ke spuštění'
      : devStatus.packageVersion
        ? `Dev build · v${devStatus.packageVersion}`
        : 'Dev build (lokální repozitář)'
    : activeVersion
      ? activeVersion.name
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
              {isDev && !config.friendMode && devStatus.valid && devStatus.gitBranch && (
                <span className="badge">
                  Větev: <strong style={{ color: 'var(--text-main)' }}>{devStatus.gitBranch}</strong>
                </span>
              )}
              {isDev && !config.friendMode && devStatus.hasUncommittedChanges && (
                <span className="badge badge-warn">
                  Neuložené změny ({devStatus.changedFilesCount})
                </span>
              )}
              {!isDev && activeVersion && (
                <span className="badge">
                  Zdroj:{' '}
                  {activeVersion.source === 'branch'
                    ? `Větev ${activeVersion.branch ?? ''}`
                    : activeVersion.source === 'github'
                      ? 'GitHub Release'
                      : 'Lokální ZIP'}
                </span>
              )}
              {activeBranchUpdate?.updateAvailable && (
                <span className="badge badge-warn">
                  Dostupná aktualizace{' '}
                  {activeBranchUpdate.commitsAhead !== null
                    ? `(+${activeBranchUpdate.commitsAhead})`
                    : `(${activeBranchUpdate.remoteShortSha})`}
                </span>
              )}
            </div>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: '260px' }}>
            <div className="field-row">
              <label className="field-label" htmlFor="channel-select">
                Rychlé přepnutí kanálu
              </label>
              <select
                id="channel-select"
                className="select"
                value={config.activeSource}
                onChange={(e) => onSelectSource(e.target.value)}
              >
                {!config.friendMode && (
                  <option value="dev">Dev build (lokální repozitář)</option>
                )}
                {config.friendMode && versions.length === 0 && (
                  <option value="dev" disabled>
                    Žádná verze není nainstalovaná
                  </option>
                )}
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

            <div className="inline-group" style={{ justifyContent: 'flex-end' }}>
              <button
                type="button"
                className={`btn ${totalPendingBranchUpdates > 0 ? 'btn-sea' : ''}`}
                disabled={checkingUpdates}
                onClick={onCheckUpdates}
              >
                {checkingUpdates
                  ? 'Kontroluji…'
                  : totalPendingBranchUpdates > 0
                    ? `Zkontrolovat aktualizace (${totalPendingBranchUpdates})`
                    : 'Zkontrolovat aktualizace'}
              </button>
              {activeBranchUpdate?.updateAvailable && !buildRunning && (
                <button
                  type="button"
                  className="btn btn-sea"
                  onClick={() => onBuildBranch(activeBranchUpdate.branch)}
                >
                  {activeBranchUpdate.notInstalledYet
                    ? `Stáhnout a sestavit (${activeBranchUpdate.remoteShortSha})`
                    : `Aktualizovat a sestavit (${activeBranchUpdate.remoteShortSha})`}
                </button>
              )}
            </div>
            {isDev && !config.friendMode && (
              <span className="field-hint" style={{ textAlign: 'right' }}>
                Kontrola se týká větví v interní <code>git-cache</code> (nikoli lokální složky).{' '}
                <button type="button" className="inline-link" onClick={onGoToVersions}>
                  Knihovna verzí
                </button>
              </span>
            )}
          </div>
        </div>

        {checkingUpdates && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '6px' }}>
            <div className="progress-track" style={{ width: '100%' }}>
              <div className="progress-fill progress-indeterminate" />
            </div>
            <span className="field-hint">Ověřuji větve a GitHub Releases…</span>
          </div>
        )}

        {buildRunning && buildStatus && (
          <div className="banner banner-warn" style={{ flexDirection: 'column', alignItems: 'stretch', gap: '8px' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px' }}>
              <strong>{buildStatus.message}</strong>
              {buildStatus.estimatedTotalSec && buildStatus.startedAtMs && (
                <span className="field-hint" style={{ fontFamily: 'var(--font-mono)' }}>
                  Odhad ~{buildStatus.estimatedTotalSec} s
                </span>
              )}
            </div>
            <div className="progress-track" style={{ width: '100%' }}>
              <div
                className={`progress-fill ${buildStatus.step && buildStatus.totalSteps ? '' : 'progress-indeterminate'}`}
                style={
                  buildStatus.step && buildStatus.totalSteps
                    ? { width: `${Math.round((buildStatus.step / buildStatus.totalSteps) * 100)}%` }
                    : undefined
                }
              />
            </div>
          </div>
        )}

        {quickSlots.length > 0 && (
          <div className="slot-pills" aria-label="Rychlé přepnutí slotů">
            {quickSlots.map((slot) => (
              <button
                key={slot.source}
                type="button"
                className={`slot-pill ${config.activeSource === slot.source ? 'is-active' : ''}`}
                onClick={() => onSelectSource(slot.source)}
              >
                <span>{slot.label}</span>
                {slot.tag && <code className="inline-code-chip">{slot.tag}</code>}
              </button>
            ))}
          </div>
        )}

        <div className="hero-meta-grid">
          <div className="meta-tile">
            <div className="meta-tile-label">{isDev ? 'Commit / stav' : 'Verze / commit'}</div>
            <div
              className="meta-tile-value"
              title={
                isDev
                  ? devStatus.gitCommit ?? ''
                  : activeVersion?.commitMessage ?? activeVersion?.id ?? ''
              }
            >
              {isDev
                ? config.friendMode
                  ? 'Zvolte verzi v Knihovně verzí'
                  : devStatus.gitCommit
                    ? `${devStatus.gitCommit}${devStatus.hasUncommittedChanges ? ' (upraveno)' : ''}`
                    : 'Nenalezen git commit'
                : activeVersion
                  ? `${activeVersion.version}${
                      activeVersion.commitSha ? ` · ${activeVersion.commitSha.slice(0, 7)}` : ''
                    }`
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
              {server.running
                ? `Běží na 127.0.0.1:${server.port}`
                : `Připraven na :${effectivePort}`}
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

        {hasMixedSaveRisk && (
          <div className="banner banner-warn">
            <span>
              Máte kombinaci stabilního a vývojového kanálu (nebo více různých verzí hry) na
              stejném portu <code>:{effectivePort}</code> se systémovým profilem — savy si mohou
              vzájemně kolidovat. Doporučujeme zapnout oddělený port kanálů nebo oddělený profil.
            </span>
            <button type="button" className="btn" onClick={onGoToSettings}>
              Nastavení
            </button>
          </div>
        )}

        {isDev && !config.friendMode && !devStatus.configured && (
          <div className="banner banner-warn">
            <span>
              Vyber lokální složku repozitáře <strong>Tideland</strong>, sestav větev v{' '}
              <strong>Knihovně verzí</strong> nebo naimportuj <code>.zip</code> build.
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

        {isDev && config.friendMode && versions.length === 0 && (
          <div className="banner banner-warn">
            <span>
              Zatím nemáš staženou ani sestavenou žádnou verzi hry. Otevři Knihovnu verzí a sestav
              větev <strong>main</strong> nebo naimportuj <code>.zip</code>.
            </span>
            <button type="button" className="btn btn-sea" onClick={onGoToVersions}>
              Otevřít Knihovnu verzí
            </button>
          </div>
        )}

        {isDev && !config.friendMode && devStatus.configured && !devStatus.valid && (
          <div className="banner banner-error">
            <span>{devStatus.validationError ?? 'Vybraná složka není platným repozitářem Tideland.'}</span>
            <button type="button" className="btn" onClick={onPickDevRepo}>
              Změnit složku…
            </button>
          </div>
        )}

        <div className="inline-group" style={{ flexWrap: 'wrap' }}>
          {isDev && !config.friendMode && (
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
              disabled={isDev ? config.friendMode || !devStatus.distReady : !activeVersion}
              onClick={onStartServerOnly}
            >
              Spustit jen HTTP server
            </button>
          )}
        </div>
      </section>

      <section className="glass-card">
        <div className="card-header-row" style={{ marginBottom: '10px' }}>
          <div>
            <h2 className="card-title">Novinky &amp; Changelog 2.0</h2>
            <span className="field-hint">
              Strukturovaný přehled změn, poznámek k vydání a nových commitů.
            </span>
          </div>
        </div>

        <ChangelogPanel
          changelog={changelog}
          releaseNotes={parsedReleaseNotes}
          newCommits={activeBranchUpdate?.newCommits ?? []}
          branchLabel={activeBranchUpdate?.branch ?? null}
          compact
          onOpenReleaseUrl={onOpenReleaseUrl}
          onOpenExpanded={() => setExpandedChangelogOpen(true)}
        />
      </section>

      {expandedChangelogOpen && (
        <div
          className="modal-backdrop"
          role="dialog"
          aria-modal="true"
          aria-labelledby="expanded-changelog-title"
          onClick={() => setExpandedChangelogOpen(false)}
        >
          <div className="modal-panel modal-panel-wide" onClick={(e) => e.stopPropagation()}>
            <div className="card-header-row" style={{ marginBottom: 0 }}>
              <h2 id="expanded-changelog-title" className="modal-title" style={{ margin: 0 }}>
                Kompletní přehled změn
              </h2>
              <button
                type="button"
                className="btn"
                onClick={() => setExpandedChangelogOpen(false)}
              >
                Zavřít
              </button>
            </div>
            <div className="modal-scroll-body">
              <ChangelogPanel
                changelog={changelog}
                releaseNotes={parsedReleaseNotes}
                newCommits={activeBranchUpdate?.newCommits ?? []}
                branchLabel={activeBranchUpdate?.branch ?? null}
                compact={false}
                onOpenReleaseUrl={onOpenReleaseUrl}
              />
            </div>
          </div>
        </div>
      )}
    </>
  );
}
