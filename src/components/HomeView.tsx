import { useEffect, useMemo, useState } from 'react';
import { launcherApi } from '../api/launcher';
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
import { useElapsedSeconds } from '../utils/useElapsedSeconds';
import { SinceLastPlayed } from './SinceLastPlayed';
import { FoundGames, shortPath, type FoundGamesProps } from './FoundGames';
import { hasPlayableSelection } from '../utils/gameSelection';
import { compareVersions } from '../utils/semver';

interface HomeViewProps {
  loading: boolean;
  error: string | null;
  config: LauncherConfig;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  versions: InstalledVersion[];
  changelog: StructuredChangelog | null;
  lastUpdates: UpdateCheckResult | null;
  checkingUpdates: boolean;
  buildRunning: boolean;
  buildStatus: BuildStatusEvent | null;
  onSelectSource: (source: string) => void;
  onCheckUpdates: () => void;
  onBuildBranch: (branch: string) => void;
  onDownloadRelease: (release: import('../types').GithubReleaseInfo) => void;
  onGoToVersions: () => void;
  onOpenReleaseUrl: (url: string) => void;
  onApplyPreset: (preset: import('../types').LaunchPreset) => void;
  onRetry: () => void;
  externalReady: boolean;
  found: FoundGamesProps;
}

export function HomeView({
  loading,
  error,
  config,
  server,
  devStatus,
  versions,
  changelog,
  lastUpdates,
  checkingUpdates,
  buildRunning,
  buildStatus,
  onSelectSource,
  onCheckUpdates,
  onBuildBranch,
  onDownloadRelease,
  onGoToVersions,
  onOpenReleaseUrl,
  onApplyPreset,
  onRetry,
  externalReady,
  found,
}: HomeViewProps) {
  const [expandedChangelogOpen, setExpandedChangelogOpen] = useState(false);
  const [showChangelogCard, setShowChangelogCard] = useState(false);
  const [parsedReleaseNotes, setParsedReleaseNotes] = useState<StructuredChangelog | null>(null);
  const elapsedSec = useElapsedSeconds(buildRunning, buildStatus?.startedAtMs);

  useEffect(() => {
    if (!expandedChangelogOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setExpandedChangelogOpen(false);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [expandedChangelogOpen]);

  const devMode = config.developerMode ?? false;
  const isDev = config.activeSource === 'dev';
  const isExternal = config.activeSource === 'external';
  const activeVersion = !isDev && !isExternal
    ? versions.find((v) => `version:${v.id}` === config.activeSource) ?? null
    : null;

  const latestMainVersion = useMemo(
    () => versions.find((v) => v.source === 'branch' && v.branch === 'main') ?? null,
    [versions]
  );
  const latestDevBranchVersion = useMemo(
    () => versions.find((v) => v.source === 'branch' && v.branch?.startsWith('dev/')) ?? null,
    [versions]
  );
  const olderVersions = useMemo(
    () =>
      versions.filter(
        (v) => v.id !== latestMainVersion?.id && v.id !== latestDevBranchVersion?.id
      ),
    [versions, latestMainVersion, latestDevBranchVersion]
  );

  const remoteDevBranch = useMemo(
    () => lastUpdates?.remoteBranches.find((b) => b.name.startsWith('dev/'))?.name ?? null,
    [lastUpdates]
  );
  const latestStableRelease = useMemo(
    () => [...(lastUpdates?.releases ?? [])]
      .filter((release) => !release.prerelease && release.zipAsset)
      .sort((a, b) => compareVersions(b.tagName, a.tagName))[0] ?? null,
    [lastUpdates]
  );
  const newerStableRelease = latestStableRelease && activeVersion?.releaseTag &&
    compareVersions(latestStableRelease.tagName, activeVersion.releaseTag) > 0
    ? latestStableRelease : null;
  const downloadableStableRelease = newerStableRelease ?? latestStableRelease;
  const installedStableRelease = downloadableStableRelease
    ? versions.find((version) => version.releaseTag === downloadableStableRelease.tagName) ?? null
    : null;

  const activeBranchUpdate: BranchUpdateInfo | null = useMemo(() => {
    if (!lastUpdates || !activeVersion?.branch) return null;
    return lastUpdates.branchUpdates.find((b) => b.branch === activeVersion.branch) ?? null;
  }, [lastUpdates, activeVersion]);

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

  if (loading) {
    return (
      <div className="loading-state">
        <strong>Načítám přehled launcheru…</strong>
        <span>Ověřuji konfiguraci a nainstalované verze.</span>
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

  const isInstalledReady = hasPlayableSelection(config, devStatus, versions, externalReady);

  let statusBadge: { label: string; cls: string };
  if (server.running) {
    statusBadge = { label: 'Běží', cls: 'badge-success' };
  } else if (buildRunning) {
    statusBadge = { label: 'Připravuje se', cls: 'badge-warn' };
  } else if (!isInstalledReady) {
    statusBadge = { label: 'Nenainstalováno', cls: 'badge-warn' };
  } else if (activeBranchUpdate?.updateAvailable) {
    statusBadge = { label: 'Dostupná aktualizace', cls: 'badge-warn' };
  } else {
    statusBadge = { label: 'Připraveno', cls: 'badge-sea' };
  }

  const activeTitle = isDev
    ? devStatus.packageVersion
      ? `Dev (v${devStatus.packageVersion})`
      : 'Tideland — Lokální Dev'
    : activeVersion
      ? activeVersion.customLabel ||
        (activeVersion.branch === 'main'
          ? 'Tideland — Main'
          : activeVersion.branch?.startsWith('dev/')
            ? `Tideland — Dev (${activeVersion.version})`
            : activeVersion.name)
      : isExternal
        ? 'Tideland — Složka v počítači'
        : 'Tideland';
  const gamePath = isExternal ? (config.externalGamePath ?? null) : (activeVersion?.distPath ?? null);

  const lastUpdateDate = activeVersion
    ? activeVersion.commitDate || activeVersion.installedAt
    : isDev
      ? devStatus.distModifiedAt
      : null;

  const lastUpdateText = activeVersion
    ? activeVersion.commitMessage || activeVersion.releaseTag || activeVersion.version
    : isDev
      ? devStatus.gitBranch
        ? `Větev ${devStatus.gitBranch}`
        : null
      : null;

  const isOlderSelected =
    activeVersion !== null &&
    activeVersion.id !== latestMainVersion?.id &&
    activeVersion.id !== latestDevBranchVersion?.id;

  return (
    <>
      <section
        className="glass-card hero-card"
        style={{
          backgroundImage: 'linear-gradient(90deg, rgba(8, 18, 16, 0.94) 0%, rgba(8, 18, 16, 0.80) 52%, rgba(8, 18, 16, 0.30) 100%), url("/tideland-coast.webp")',
          backgroundSize: 'cover',
          backgroundPosition: 'center 55%',
        }}
      >
        <div className="hero-top-row">
          <div style={{ minWidth: 0, flex: 1 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }}>
              <h1 className="hero-title" style={{ margin: 0 }}>{activeTitle}</h1>
              <span className={`badge ${statusBadge.cls}`}>{statusBadge.label}</span>
            </div>

            {(lastUpdateDate || lastUpdateText) && (
              <p className="field-hint" style={{ marginTop: '8px', marginBottom: 0 }}>
                <strong>Poslední update:</strong>{' '}
                {lastUpdateDate ? `${lastUpdateDate} · ` : ''}
                {lastUpdateText ?? ''}
                {devMode && activeVersion?.commitSha && (
                  <> <code className="inline-code-chip">{activeVersion.commitSha.slice(0, 7)}</code></>
                )}
              </p>
            )}

            {gamePath && isInstalledReady && (
              <div className="inline-group" style={{ marginTop: '6px', flexWrap: 'wrap' }}>
                <span className="field-hint">Kde je:</span>
                <code className="inline-code-chip" title={gamePath}>{shortPath(gamePath)}</code>
                <button type="button" className="inline-link" onClick={() => found.onShow(gamePath)}>Otevřít složku</button>
                <button type="button" className="inline-link" onClick={() => found.onCopyPath(gamePath)}>Kopírovat cestu</button>
              </div>
            )}

            {activeBranchUpdate?.updateAvailable && (
              <p className="field-hint" style={{ marginTop: '4px', marginBottom: 0, color: 'var(--copper)' }}>
                Nový update připraven: {activeBranchUpdate.remoteShortSha}
                {activeBranchUpdate.newCommits[0]?.message
                  ? ` — ${activeBranchUpdate.newCommits[0].message}`
                  : ''}
              </p>
            )}
          </div>

          <div className="inline-group" style={{ flexShrink: 0 }}>
            <button
              type="button"
              className="btn"
              disabled={checkingUpdates}
              onClick={onCheckUpdates}
            >
              {checkingUpdates ? 'Kontroluji…' : 'Zkontrolovat aktualizace'}
            </button>
          </div>
        </div>

        {/* Clean 3-pill channel switcher */}
        <div className="slot-pills" aria-label="Výběr kanálu">
          <button
            type="button"
            className={`slot-pill ${
              latestMainVersion && config.activeSource === `version:${latestMainVersion.id}`
                ? 'is-active'
                : ''
            }`}
            onClick={() => {
              if (latestMainVersion) {
                onSelectSource(`version:${latestMainVersion.id}`);
              } else {
                onGoToVersions();
              }
            }}
          >
            <span>Main (stabilní)</span>
            {!latestMainVersion && <span className="badge">Nenainstalováno</span>}
          </button>

          {!config.friendMode && (
            <button
              type="button"
              className={`slot-pill ${
                latestDevBranchVersion &&
                config.activeSource === `version:${latestDevBranchVersion.id}`
                  ? 'is-active'
                  : ''
              }`}
              onClick={() => {
                if (latestDevBranchVersion) {
                  onSelectSource(`version:${latestDevBranchVersion.id}`);
                } else {
                  onGoToVersions();
                }
              }}
            >
              <span>Dev (nejnovější)</span>
              {!latestDevBranchVersion && <span className="badge">Nenainstalováno</span>}
            </button>
          )}

          {olderVersions.length > 0 ? (
            <select
              className={`select ${isOlderSelected ? 'is-active' : ''}`}
              aria-label="Starší verze"
              value={isOlderSelected ? config.activeSource : ''}
              onChange={(e) => {
                if (e.target.value) onSelectSource(e.target.value);
              }}
            >
              <option value="" disabled>
                Starší verze ({olderVersions.length})…
              </option>
              {olderVersions.map((ver) => (
                <option key={ver.id} value={`version:${ver.id}`}>
                  {ver.customLabel || ver.name} ({ver.version})
                </option>
              ))}
            </select>
          ) : (
            <button type="button" className="slot-pill" onClick={onGoToVersions}>
              <span>Starší verze (.zip / Release)</span>
            </button>
          )}

          {devMode && !config.friendMode && devStatus.configured && (
            <button
              type="button"
              className={`slot-pill ${isDev ? 'is-active' : ''}`}
              onClick={() => onSelectSource('dev')}
            >
              <span>Lokální složka dev</span>
            </button>
          )}

          {devMode && (config.launchPresets ?? []).length > 0 && (
            <select
              className="select"
              aria-label="Rychlý preset nastavení"
              value=""
              onChange={(e) => {
                const preset = (config.launchPresets ?? []).find((p) => p.id === e.target.value);
                if (preset) {
                  void onApplyPreset(preset);
                }
              }}
            >
              <option value="" disabled>
                Preset nastavení…
              </option>
              {(config.launchPresets ?? []).map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
          )}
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
              {buildStatus.startedAtMs && (
                <span className="field-hint" style={{ fontFamily: 'var(--font-mono)' }}>
                  {elapsedSec} s
                  {buildStatus.estimatedTotalSec
                    ? elapsedSec > buildStatus.estimatedTotalSec
                      ? ' · dokončuji…'
                      : ` / ~${buildStatus.estimatedTotalSec} s`
                    : ''}
                  {buildStatus.percent != null ? ` (${buildStatus.percent} %)` : ''}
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

        {(!isInstalledReady || newerStableRelease) && !buildRunning && (
          <div className="empty-state" style={{ marginTop: '4px' }}>
            <strong>{isInstalledReady ? `Nové stabilní vydání ${newerStableRelease?.tagName} je dostupné` : isExternal ? 'Vybraná složka se hrou už neexistuje' : 'Vybraný kanál ještě není nainstalovaný'}</strong>
            <span>{isInstalledReady ? 'Aktualizuj stávající výběr novým stabilním vydáním.' : 'Stabilní vydání stáhneš přímo tady. Vývojovou větev lze stáhnout v režimu pro vývojáře.'}</span>
            <div className="inline-group" style={{ marginTop: '10px', flexWrap: 'wrap' }}>
              {downloadableStableRelease ? (
                installedStableRelease ? (
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => onSelectSource(`version:${installedStableRelease.id}`)}
                  >
                    Vybrat nainstalované vydání {downloadableStableRelease.tagName}
                  </button>
                ) : (
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => onDownloadRelease(downloadableStableRelease)}
                >
                  {isInstalledReady ? 'Stáhnout aktualizaci' : 'Stáhnout'} {downloadableStableRelease.tagName}
                </button>
                )
              ) : (
                <span className="field-hint">
                  Pro stabilní vydání zatím není dostupný instalační ZIP. Zkus později nebo použij Knihovnu verzí.
                </span>
              )}
              {devMode && !config.friendMode && remoteDevBranch && (
                <button
                  type="button"
                  className="btn btn-sea"
                  onClick={() => onBuildBranch(remoteDevBranch)}
                >
                  Stáhnout větev Dev
                </button>
              )}
              <button type="button" className="btn" onClick={onGoToVersions}>
                Knihovna verzí
              </button>
            </div>
          </div>
        )}
      </section>

      <SinceLastPlayed
        selected={activeVersion}
        versions={versions}
        releases={lastUpdates?.releases ?? []}
        onOpenReleaseUrl={onOpenReleaseUrl}
      />

      {!isInstalledReady && (found.searching || (found.report?.games.some((game) => !found.hidden.includes(game.path)) ?? false)) && (
        <FoundGames {...found} />
      )}

      {versions.length === 0 && !isExternal && !(devMode && !config.friendMode && devStatus.distReady) && (
        <section className="glass-card">
          <div className="empty-state" style={{ textAlign: 'left', padding: '12px 4px' }}>
            <h2 className="card-title" style={{ marginBottom: '6px' }}>
              Zatím nemáš nainstalovanou žádnou verzi hry
            </h2>
            <p className="field-hint" style={{ marginBottom: '12px' }}>
              Vyber si v Knihovně verzí stabilní vydání (Main), nejnovější vývojovou větev (Dev),
              nebo naimportuj vlastní .zip balíček.
            </p>
            <button type="button" className="btn btn-primary" onClick={onGoToVersions}>
              Otevřít Knihovnu verzí
            </button>
          </div>
        </section>
      )}

      {(devMode || showChangelogCard) ? (
        <section className="glass-card">
          <div className="card-header-row" style={{ marginBottom: '10px' }}>
            <div>
              <h2 className="card-title">Novinky &amp; Changelog</h2>
            </div>
            {!devMode && (
              <button
                type="button"
                className="btn"
                onClick={() => setShowChangelogCard(false)}
              >
                Skrýt
              </button>
            )}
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
      ) : (
        <div style={{ display: 'flex', justifyContent: 'flex-end' }}>
          <button
            type="button"
            className="btn"
            onClick={() => setShowChangelogCard(true)}
          >
            Zobrazit novinky / changelog
          </button>
        </div>
      )}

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
