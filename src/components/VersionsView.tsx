import { useState } from 'react';
import { formatBytes, launcherApi } from '../api/launcher';
import type {
  DownloadProgressEvent,
  GithubReleaseInfo,
  InstalledVersion,
  LauncherConfig,
  ServerStatus,
  StorageUsageStats,
  StructuredChangelog,
  UpdateCheckResult,
} from '../types';
import { ChangelogPanel } from './ChangelogPanel';

interface VersionsViewProps {
  loading: boolean;
  config: LauncherConfig;
  versions: InstalledVersion[];
  server: ServerStatus;
  storage: StorageUsageStats;
  updates: UpdateCheckResult | null;
  checkingUpdates: boolean;
  buildRunning: boolean;
  downloadProgress: DownloadProgressEvent | null;
  importingZip: boolean;
  onImportZip: () => void;
  onActivateVersion: (id: string) => void;
  onTogglePinVersion: (id: string, pinned: boolean) => void;
  onRequestDeleteVersion: (ver: InstalledVersion) => void;
  onRequestCleanupUnpinned: () => void;
  onCheckUpdates: (force: boolean) => void;
  onBuildBranch: (branch: string) => void;
  onToggleTrackBranch: (branch: string) => void;
  onDownloadRelease: (release: GithubReleaseInfo) => void;
  onOpenReleaseUrl: (url: string) => void;
  onOpenVersionsFolder: () => void;
}

export function VersionsView({
  loading,
  config,
  versions,
  server,
  storage,
  updates,
  checkingUpdates,
  buildRunning,
  downloadProgress,
  importingZip,
  onImportZip,
  onActivateVersion,
  onTogglePinVersion,
  onRequestDeleteVersion,
  onRequestCleanupUnpinned,
  onCheckUpdates,
  onBuildBranch,
  onToggleTrackBranch,
  onDownloadRelease,
  onOpenReleaseUrl,
  onOpenVersionsFolder,
}: VersionsViewProps) {
  const [openNotesTag, setOpenNotesTag] = useState<string | null>(null);
  const [parsedNotes, setParsedNotes] = useState<Record<string, StructuredChangelog>>({});

  const toggleNotes = async (rel: GithubReleaseInfo) => {
    if (openNotesTag === rel.tagName) {
      setOpenNotesTag(null);
      return;
    }
    setOpenNotesTag(rel.tagName);
    if (!parsedNotes[rel.tagName] && rel.body.trim().length > 0) {
      try {
        const preview = await launcherApi.parseReleaseNotes(rel.tagName, rel.body);
        setParsedNotes((prev) => ({ ...prev, [rel.tagName]: preview }));
      } catch {
        // Ignore parse failure gracefully.
      }
    }
  };

  const releases = updates?.releases ?? [];
  const remoteBranches = updates?.remoteBranches ?? [];
  const branchUpdates = updates?.branchUpdates ?? [];

  const visibleBranches = config.friendMode
    ? remoteBranches.filter((b) => b.isMain)
    : remoteBranches;

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Knihovna verzí &amp; větví</h1>
          <p className="view-subtitle">
            {config.friendMode
              ? 'Oficiální verze z GitHub Releases, sestavení větve main a lokální .zip buildy.'
              : 'Interní git-cache pro větve main / dev/*, import .zip buildů i GitHub Releases.'}
          </p>
        </div>
        <div className="inline-group" style={{ flexWrap: 'wrap' }}>
          <button
            type="button"
            className="btn"
            disabled={checkingUpdates}
            onClick={() => onCheckUpdates(true)}
          >
            {checkingUpdates ? 'Kontroluji…' : 'Zkontrolovat aktualizace'}
          </button>
          <button type="button" className="btn" onClick={onOpenVersionsFolder}>
            Otevřít složku verzí
          </button>
          <button
            type="button"
            className="btn btn-sea"
            disabled={importingZip}
            onClick={onImportZip}
          >
            {importingZip ? 'Rozbaluji archiv…' : '+ Importovat .zip build'}
          </button>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">
              Větve repozitáře ({visibleBranches.length})
            </h2>
            <span className="field-hint">
              Buildy probíhají izolovaně v interní složce <code>git-cache</code> — nikdy nemění
              tvůj lokální pracovní repozitář.
            </span>
          </div>
          {updates && (
            <span className="badge">Naposledy ověřeno: {updates.checkedAt}</span>
          )}
        </div>

        {checkingUpdates && !updates ? (
          <div className="loading-state">
            <strong>Načítám větve a stav aktualizací…</strong>
          </div>
        ) : updates && !updates.gitAvailable ? (
          <div className="banner banner-warn">
            <span>
              {updates.gitError ??
                'Git není v systému nainstalován. Použij import .zip nebo GitHub Releases.'}
            </span>
          </div>
        ) : updates?.gitError && visibleBranches.length === 0 ? (
          <div className="banner banner-error">
            <span>{updates.gitError}</span>
            <button type="button" className="btn" onClick={() => onCheckUpdates(true)}>
              Zkusit znovu
            </button>
          </div>
        ) : visibleBranches.length === 0 ? (
          <div className="empty-state">
            <strong>Větve ještě nebyly načteny</strong>
            <span>Klikněte na „Zkontrolovat aktualizace“ pro načtení větví z GitHubu.</span>
          </div>
        ) : (
          <div className="item-list">
            {updates?.gitError && (
              <div className="banner banner-warn">
                <span>{updates.gitError}</span>
              </div>
            )}
            {visibleBranches.map((branch) => {
              const info = branchUpdates.find((b) => b.branch === branch.name);
              const isTracked = config.trackedBranches.includes(branch.name);

              return (
                <div key={branch.name} className="list-row">
                  <div className="list-row-main">
                    <div className="list-row-title">
                      <span>{branch.name}</span>
                      <code className="inline-code-chip">{branch.shortSha}</code>
                      {branch.isMain && <span className="badge badge-sea">Stabilní</span>}
                      {info?.updateAvailable && (
                        <span className="badge badge-warn">
                          {info.notInstalledYet
                            ? 'Zatím nesestaveno'
                            : info.commitsAhead !== null
                              ? `+${info.commitsAhead} nových commitů`
                              : 'Novější commit'}
                        </span>
                      )}
                      {info && !info.updateAvailable && (
                        <span className="badge badge-success">Aktuální</span>
                      )}
                      {info?.ciStatus && (
                        <span
                          className={`badge ${
                            info.ciStatus.state === 'success'
                              ? 'badge-success'
                              : info.ciStatus.state === 'failure'
                                ? 'badge-error'
                                : 'badge-warn'
                          }`}
                        >
                          {info.ciStatus.summary}
                        </span>
                      )}
                    </div>
                    <div className="list-row-sub">
                      <span>
                        Nainstalovaný commit:{' '}
                        {info?.installedShortSha ?? 'žádný'}
                      </span>
                      {info && info.newCommits.length > 0 && (
                        <span>
                          Poslední změna: {info.newCommits[0]?.message ?? ''}
                        </span>
                      )}
                    </div>
                  </div>
                  <div className="list-row-actions">
                    {!config.friendMode && (
                      <button
                        type="button"
                        className={`btn ${isTracked ? 'btn-sea' : ''}`}
                        onClick={() => onToggleTrackBranch(branch.name)}
                      >
                        {isTracked ? 'Sledováno' : 'Sledovat'}
                      </button>
                    )}
                    <button
                      type="button"
                      className="btn btn-sea"
                      disabled={buildRunning}
                      onClick={() => onBuildBranch(branch.name)}
                    >
                      {buildRunning
                        ? 'Probíhá build…'
                        : info?.installedVersionId
                          ? info.updateAvailable
                            ? 'Sestavit aktualizaci'
                            : 'Přestavit'
                          : 'Sestavit větev'}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">Nainstalované buildy ({versions.length})</h2>
            <span className="field-hint">
              Disk: <code>versions/</code> {formatBytes(storage.versionsBytes)} ·{' '}
              <code>git-cache/</code> {formatBytes(storage.gitCacheBytes)}
            </span>
          </div>
          <button
            type="button"
            className="btn btn-danger"
            disabled={storage.unpinnedDeletableCount === 0}
            onClick={onRequestCleanupUnpinned}
          >
            Vyčistit staré nepřipnuté buildy ({storage.unpinnedDeletableCount})
          </button>
        </div>

        {loading ? (
          <div className="loading-state">
            <strong>Načítám nainstalované verze…</strong>
          </div>
        ) : versions.length === 0 ? (
          <div className="empty-state">
            <strong>Zatím nemáte nainstalovaný žádný build</strong>
            <span>
              Klikněte na „Sestavit větev“ výše nebo na „+ Importovat .zip build“.
            </span>
          </div>
        ) : (
          <div className="item-list">
            {versions.map((ver) => {
              const isActive = config.activeSource === `version:${ver.id}`;
              const isServedNow =
                server.running && server.sourceId === `version:${ver.id}`;
              return (
                <div key={ver.id} className={`list-row ${isActive ? 'is-active' : ''}`}>
                  <div className="list-row-main">
                    <div className="list-row-title">
                      <span>{ver.name}</span>
                      <span className="badge">{ver.version}</span>
                      <span className="badge">
                        {ver.source === 'branch'
                          ? `Větev: ${ver.branch ?? ''}`
                          : ver.source === 'github'
                            ? 'GitHub'
                            : 'ZIP'}
                      </span>
                      {ver.commitSha && (
                        <code className="inline-code-chip">{ver.commitSha.slice(0, 7)}</code>
                      )}
                      {ver.pinned && <span className="badge badge-warn">Připnuto</span>}
                      {isActive && <span className="badge badge-sea">Aktivní</span>}
                      {isServedNow && <span className="badge badge-success">Běží na serveru</span>}
                    </div>
                    <div className="list-row-sub">
                      <span>ID: {ver.id}</span>
                      <span>Velikost: {formatBytes(ver.sizeBytes)}</span>
                      <span>Nainstalováno: {ver.installedAt}</span>
                      {ver.commitMessage && (
                        <span title={ver.commitMessage}>Commit: {ver.commitMessage}</span>
                      )}
                    </div>
                  </div>
                  <div className="list-row-actions">
                    <button
                      type="button"
                      className={`btn ${ver.pinned ? 'btn-sea' : ''}`}
                      onClick={() => onTogglePinVersion(ver.id, !ver.pinned)}
                    >
                      {ver.pinned ? 'Odepnout' : 'Připnout'}
                    </button>
                    <button
                      type="button"
                      className={`btn ${isActive ? '' : 'btn-sea'}`}
                      disabled={isActive}
                      onClick={() => onActivateVersion(ver.id)}
                    >
                      {isActive ? 'Vybráno' : 'Použít'}
                    </button>
                    <button
                      type="button"
                      className="btn btn-danger"
                      disabled={isServedNow}
                      title={
                        isServedNow
                          ? 'Verzi právě používá běžící server. Nejprve server zastavte.'
                          : 'Smazat nainstalovanou verzi'
                      }
                      onClick={() => onRequestDeleteVersion(ver)}
                    >
                      Smazat
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">GitHub Releases — rsvora-bit/Tideland</h2>
            <span className="field-hint">
              Stahování je povoleno výhradně přes HTTPS z GitHubu (připravený asset <code>.zip</code>).
            </span>
          </div>
          <button
            type="button"
            className="btn"
            disabled={checkingUpdates}
            onClick={() => onCheckUpdates(true)}
          >
            {checkingUpdates ? 'Načítám…' : 'Obnovit seznam'}
          </button>
        </div>

        {checkingUpdates && releases.length === 0 ? (
          <div className="loading-state">
            <strong>Načítám vydání z GitHub Releases…</strong>
          </div>
        ) : updates?.releasesError && releases.length === 0 ? (
          <div className="banner banner-error">
            <span>{updates.releasesError}</span>
            <button type="button" className="btn" onClick={() => onCheckUpdates(true)}>
              Zkusit znovu
            </button>
          </div>
        ) : releases.length === 0 ? (
          <div className="empty-state">
            <strong>Na GitHubu zatím nejsou žádná vydání</strong>
            <span>Klikněte na „Obnovit seznam“ pro stažení vydání z GitHubu.</span>
          </div>
        ) : (
          <div className="item-list">
            {releases.map((rel) => {
              const isDownloading =
                downloadProgress !== null &&
                downloadProgress.tagName === rel.tagName &&
                downloadProgress.phase !== 'done';
              const isInstalledActive =
                rel.installedVersionId !== null &&
                config.activeSource === `version:${rel.installedVersionId}`;
              const notesOpen = openNotesTag === rel.tagName;
              const notesPreview = parsedNotes[rel.tagName] ?? null;

              return (
                <div
                  key={rel.tagName}
                  className="list-row"
                  style={{ flexDirection: 'column', alignItems: 'stretch' }}
                >
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'space-between',
                      gap: '14px',
                    }}
                  >
                    <div className="list-row-main">
                      <div className="list-row-title">
                        <span>{rel.name}</span>
                        <span className="badge badge-sea">{rel.tagName}</span>
                        {rel.prerelease && <span className="badge badge-warn">Pre-release</span>}
                        {rel.installedVersionId && (
                          <span className="badge badge-success">Nainstalováno</span>
                        )}
                      </div>
                      <div className="list-row-sub">
                        <span>{rel.statusNote}</span>
                        {rel.publishedAt && (
                          <span>Vydáno: {rel.publishedAt.slice(0, 10)}</span>
                        )}
                        {rel.zipAsset && (
                          <span>Velikost: {formatBytes(rel.zipAsset.sizeBytes)}</span>
                        )}
                      </div>
                    </div>
                    <div className="list-row-actions">
                      {rel.body.trim().length > 0 && (
                        <button
                          type="button"
                          className={`btn ${notesOpen ? 'btn-sea' : ''}`}
                          onClick={() => void toggleNotes(rel)}
                        >
                          {notesOpen ? 'Skrýt poznámky' : 'Poznámky'}
                        </button>
                      )}
                      {rel.installedVersionId && (
                        <button
                          type="button"
                          className={`btn ${isInstalledActive ? '' : 'btn-sea'}`}
                          disabled={isInstalledActive}
                          onClick={() => onActivateVersion(rel.installedVersionId!)}
                        >
                          {isInstalledActive ? 'Aktivní' : 'Použít'}
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn"
                        onClick={() => onOpenReleaseUrl(rel.htmlUrl)}
                      >
                        Otevřít na GitHubu
                      </button>
                      {rel.zipAsset && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          disabled={Boolean(downloadProgress && downloadProgress.phase !== 'done')}
                          onClick={() => onDownloadRelease(rel)}
                        >
                          {isDownloading
                            ? downloadProgress.percent !== null
                              ? `${downloadProgress.percent} %`
                              : 'Stahuji…'
                            : 'Stáhnout .zip'}
                        </button>
                      )}
                    </div>
                  </div>

                  {notesOpen && (
                    <div
                      style={{
                        marginTop: '10px',
                        paddingTop: '10px',
                        borderTop: '1px solid var(--border-glass)',
                      }}
                    >
                      <ChangelogPanel
                        changelog={null}
                        releaseNotes={notesPreview}
                        compact={false}
                        onOpenReleaseUrl={onOpenReleaseUrl}
                      />
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </section>
    </>
  );
}
