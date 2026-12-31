import { useMemo, useState } from 'react';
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
import { DownloadHistory } from './DownloadHistory';
import { FoundGames, type FoundGamesProps } from './FoundGames';
import type { DownloadRecord } from '../utils/downloadHistory';

interface VersionsViewProps {
  found: FoundGamesProps;
  downloads: readonly DownloadRecord[];
  onRetryDownload: (record: DownloadRecord) => void;
  onClearDownloads: () => void;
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
  onImportBundle: () => void;
  onExportBundle: (ver: InstalledVersion) => void;
  onActivateVersion: (id: string) => void;
  onTogglePinVersion: (id: string, pinned: boolean) => void;
  onUpdateVersionMeta: (id: string, customLabel: string | null, note: string | null) => Promise<void>;
  onSaveConfig: (next: LauncherConfig) => Promise<void>;
  onReinstallVersion: (ver: InstalledVersion) => void;
  onRequestUninstallVersion: (ver: InstalledVersion) => void;
  onCreateShortcut: (ver: InstalledVersion) => void;
  onRequestCleanupUnpinned: () => void;
  onCheckUpdates: (force: boolean) => void;
  onBuildBranch: (branch: string) => void;
  onToggleTrackBranch: (branch: string) => void;
  onDownloadRelease: (release: GithubReleaseInfo) => void;
  onBuildTag: (release: GithubReleaseInfo) => void;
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
  onImportBundle,
  onExportBundle,
  onActivateVersion,
  onTogglePinVersion,
  onUpdateVersionMeta,
  onSaveConfig,
  onReinstallVersion,
  onRequestUninstallVersion,
  onCreateShortcut,
  onRequestCleanupUnpinned,
  onCheckUpdates,
  onBuildBranch,
  onToggleTrackBranch,
  onDownloadRelease,
  onBuildTag,
  onOpenReleaseUrl,
  onOpenVersionsFolder,
  found,
  downloads,
  onRetryDownload,
  onClearDownloads,
}: VersionsViewProps) {
  const [openNotesTag, setOpenNotesTag] = useState<string | null>(null);
  const [parsedNotes, setParsedNotes] = useState<Record<string, StructuredChangelog>>({});
  const [searchQuery, setSearchQuery] = useState('');
  const [sourceFilter, setSourceFilter] = useState<'all' | 'branch' | 'github' | 'zip' | 'pinned'>('all');
  const [sortBy, setSortBy] = useState<'lastPlayed' | 'installedAt' | 'size' | 'name'>('installedAt');
  const [editingId, setEditingId] = useState<string | null>(null);
  const [portError, setPortError] = useState<string | null>(null);
  const [editLabel, setEditLabel] = useState('');
  const [editNote, setEditNote] = useState('');
  const [portDrafts, setPortDrafts] = useState<Record<string, string>>({});

  const filteredVersions = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    const list = versions.filter((v) => {
      if (sourceFilter === 'pinned' && !v.pinned) return false;
      if (sourceFilter !== 'all' && sourceFilter !== 'pinned' && v.source !== sourceFilter) return false;
      if (!q) return true;
      return (
        v.name.toLowerCase().includes(q) ||
        (v.customLabel ?? '').toLowerCase().includes(q) ||
        (v.note ?? '').toLowerCase().includes(q) ||
        v.id.toLowerCase().includes(q) ||
        (v.branch ?? '').toLowerCase().includes(q)
      );
    });
    list.sort((a, b) => {
      switch (sortBy) {
        case 'lastPlayed':
          return (b.lastPlayedAt ?? '').localeCompare(a.lastPlayedAt ?? '');
        case 'size':
          return b.sizeBytes - a.sizeBytes;
        case 'name':
          return (a.customLabel || a.name).localeCompare(b.customLabel || b.name);
        case 'installedAt':
        default:
          return b.installedAt.localeCompare(a.installedAt);
      }
    });
    return list;
  }, [versions, searchQuery, sourceFilter, sortBy]);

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
              ? 'Oficiální verze z GitHub Releases, stažení větve main a lokální .zip buildy.'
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
          <button
            type="button"
            className="btn"
            disabled={importingZip}
            onClick={onImportBundle}
          >
            + Importovat balíček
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
              Větev se stáhne z repozitáře do interní složky <code>git-cache</code> a tam se připraví ke
              hraní. Tvůj pracovní repozitář se nikdy nemění.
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
                            ? 'Zatím nestaženo'
                            : info.commitsAhead !== null
                              ? `+${info.commitsAhead} nových commitů`
                              : 'Novější commit'}
                        </span>
                      )}
                      {info && !info.updateAvailable && (
                        <span className="badge badge-success">Aktuální</span>
                      )}
                      {info?.ciStatus && (config.developerMode ?? false) && (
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
                    {!config.friendMode && (config.developerMode ?? false) && (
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
                      title={`Stáhne větev ${branch.name} z repozitáře Tideland a připraví ji ke hraní. Potřebuje Git a Node.js, trvá obvykle několik minut.`}
                      onClick={() => onBuildBranch(branch.name)}
                    >
                      {buildRunning
                        ? 'Připravuji…'
                        : info?.installedVersionId
                          ? info.updateAvailable
                            ? 'Stáhnout aktualizaci'
                            : 'Znovu stáhnout'
                          : 'Stáhnout větev'}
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
              Klikněte na „Stáhnout větev“ výše nebo na „+ Importovat .zip build“.
            </span>
          </div>
        ) : (
          <div className="item-list">
            <div className="inline-group" style={{ flexWrap: 'wrap', gap: '8px', marginBottom: '6px' }}>
              <input
                type="search"
                className="input"
                style={{ flex: '1 1 200px' }}
                placeholder="Hledat podle názvu, poznámky, větve nebo ID…"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
              />
              <select
                className="select"
                style={{ flex: '0 1 180px' }}
                aria-label="Filtrovat podle zdroje"
                value={sourceFilter}
                onChange={(e) => setSourceFilter(e.target.value as typeof sourceFilter)}
              >
                <option value="all">Vše ({versions.length})</option>
                <option value="branch">Větve</option>
                <option value="github">GitHub Releases</option>
                <option value="zip">Lokální ZIP</option>
                <option value="pinned">Připnuté</option>
              </select>
              <select
                className="select"
                style={{ flex: '0 1 180px' }}
                aria-label="Řadit verze"
                value={sortBy}
                onChange={(e) => setSortBy(e.target.value as typeof sortBy)}
              >
                <option value="installedAt">Datum instalace</option>
                <option value="lastPlayed">Poslední spuštění</option>
                <option value="size">Velikost</option>
                <option value="name">Název</option>
              </select>
            </div>
            {filteredVersions.map((ver) => {
              const isActive = config.activeSource === `version:${ver.id}`;
              const isServedNow =
                server.running && server.sourceId === `version:${ver.id}`;
              const customPort = config.versionPorts?.[ver.id];
              const effectiveSlotPort =
                customPort ??
                (config.perChannelPort && ver.branch?.startsWith('dev/')
                  ? Math.min(65535, config.port + 1)
                  : config.port);
              const assignedProfileId =
                config.versionProfiles?.[ver.id] ??
                config.defaultProfileId ??
                config.profileMode;
              const isEditing = editingId === ver.id;
              const branchUpdate = ver.branch
                ? branchUpdates.find((b) => b.branch === ver.branch && b.updateAvailable)
                : undefined;

              return (
                <div
                  key={ver.id}
                  className={`list-row ${isActive ? 'is-active' : ''}`}
                  style={{ flexDirection: 'column', alignItems: 'stretch', gap: '8px' }}
                >
                  <div className="list-row-split">
                    <div className="list-row-main">
                      <div className="list-row-title">
                        <span>{ver.customLabel || ver.name}</span>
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
                        <span className="badge" title="Efektivní port slotu">:{effectiveSlotPort}</span>
                        {ver.pinned && <span className="badge badge-warn">Připnuto</span>}
                        {isActive && <span className="badge badge-sea">Aktivní</span>}
                        {isServedNow && <span className="badge badge-success">Běží na serveru</span>}
                      </div>
                      <div className="list-row-sub">
                        <span>ID: {ver.id}</span>
                        <span>Velikost: {formatBytes(ver.sizeBytes)}</span>
                        <span>Nainstalováno: {ver.installedAt}</span>
                        {ver.lastPlayedAt && (
                          <span>
                            Hráno: {ver.lastPlayedAt} ({ver.playCount ?? 0}×
                            {(ver.playtimeSeconds ?? 0) > 0
                              ? `, ${Math.floor((ver.playtimeSeconds ?? 0) / 3600)} h ${Math.floor(((ver.playtimeSeconds ?? 0) % 3600) / 60)} m`
                              : ''}
                            )
                          </span>
                        )}
                        {ver.note && <span>Poznámka: {ver.note}</span>}
                        {ver.commitMessage && (
                          <span title={ver.commitMessage}>Commit: {ver.commitMessage}</span>
                        )}
                      </div>
                    </div>
                    <div className="list-row-actions">
                      {branchUpdate && !buildRunning && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          onClick={() => onBuildBranch(branchUpdate.branch)}
                        >
                          Aktualizovat ({branchUpdate.remoteShortSha})
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn"
                        onClick={() => {
                          setPortError(null);
                          if (isEditing) {
                            setEditingId(null);
                          } else {
                            setEditingId(ver.id);
                            setEditLabel(ver.customLabel ?? '');
                            setEditNote(ver.note ?? '');
                            setPortDrafts((prev) => ({
                              ...prev,
                              [ver.id]: customPort ? String(customPort) : '',
                            }));
                          }
                        }}
                      >
                        {isEditing ? 'Zrušit úpravy' : 'Upravit'}
                      </button>
                      <button
                        type="button"
                        className={`btn ${ver.pinned ? 'btn-sea' : ''}`}
                        onClick={() => onTogglePinVersion(ver.id, !ver.pinned)}
                      >
                        {ver.pinned ? 'Odepnout' : 'Připnout'}
                      </button>
                      <button
                        type="button"
                        className="btn"
                        onClick={() => onExportBundle(ver)}
                      >
                        Exportovat balíček (.zip)
                      </button>
                      <button
                        type="button"
                        className={`btn ${isActive ? '' : 'btn-sea'}`}
                        disabled={isActive}
                        onClick={() => onActivateVersion(ver.id)}
                      >
                        {isActive ? 'Vybráno' : 'Použít'}
                      </button>
                      {(config.developerMode ?? false) && (
                        <button
                          type="button"
                          className="btn"
                          onClick={() => onCreateShortcut(ver)}
                        >
                          Zástupce na plochu
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn"
                        disabled={buildRunning}
                        onClick={() => onReinstallVersion(ver)}
                      >
                        Reinstalovat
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
                        onClick={() => onRequestUninstallVersion(ver)}
                      >
                        Odinstalovat
                      </button>
                    </div>
                  </div>

                  {isEditing && (
                    <div
                      style={{
                        display: 'flex',
                        flexWrap: 'wrap',
                        gap: '8px',
                        paddingTop: '8px',
                        borderTop: '1px solid var(--border-glass)',
                      }}
                    >
                      <input
                        type="text"
                        className="input"
                        style={{ flex: '1 1 160px' }}
                        placeholder="Vlastní název (např. RTX 5060 baseline)…"
                        value={editLabel}
                        onChange={(e) => setEditLabel(e.target.value)}
                      />
                      <input
                        type="text"
                        className="input"
                        style={{ flex: '2 1 220px' }}
                        placeholder="Poznámka ke slotu…"
                        value={editNote}
                        onChange={(e) => setEditNote(e.target.value)}
                      />
                      <input
                        type="number"
                        min={1024}
                        max={65535}
                        className="input input-mono"
                        style={{ width: '100px' }}
                        placeholder={String(config.port)}
                        value={portDrafts[ver.id] ?? (customPort ? String(customPort) : '')}
                        onChange={(e) =>
                          setPortDrafts((prev) => ({ ...prev, [ver.id]: e.target.value }))
                        }
                      />
                      <select
                        className="select"
                        aria-label="Profil prohlížeče pro slot"
                        value={assignedProfileId}
                        onChange={(e) => {
                          const nextProfiles = { ...(config.versionProfiles ?? {}) };
                          nextProfiles[ver.id] = e.target.value;
                          void onSaveConfig({ ...config, versionProfiles: nextProfiles });
                        }}
                      >
                        {(config.browserProfiles ?? []).map((p) => (
                          <option key={p.id} value={p.id}>
                            Profil: {p.name}
                          </option>
                        ))}
                      </select>
                      <button
                        type="button"
                        className="btn btn-sea"
                        onClick={() => {
                          const rawPort = (portDrafts[ver.id] ?? '').trim();
                          const nextPorts = { ...(config.versionPorts ?? {}) };
                          if (!rawPort) {
                            delete nextPorts[ver.id];
                          } else {
                            const n = Number(rawPort);
                            if (!Number.isInteger(n) || n < 1024 || n > 65535) {
                              setPortError(`Neplatný port "${rawPort}". Povoleno je 1024–65535.`);
                              return;
                            }
                            nextPorts[ver.id] = n;
                          }
                          setPortError(null);
                          void (async () => {
                            await onUpdateVersionMeta(
                              ver.id,
                              editLabel.trim() || null,
                              editNote.trim() || null
                            );
                            await onSaveConfig({ ...config, versionPorts: nextPorts });
                            setEditingId(null);
                          })();
                        }}
                      >
                        Uložit
                      </button>
                      {portError && <span className="field-error">{portError}</span>}
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </section>

      <FoundGames {...found} />

      <DownloadHistory
        records={downloads}
        busy={buildRunning || downloadProgress !== null}
        onRetry={onRetryDownload}
        onClear={onClearDownloads}
      />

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
                  <div className="list-row-split">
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
                      {(config.developerMode ?? false) && (
                        <button
                          type="button"
                          className="btn"
                          onClick={() => onOpenReleaseUrl(rel.htmlUrl)}
                        >
                          Otevřít na GitHubu
                        </button>
                      )}
                      {rel.zipAsset ? (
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
                            : 'Stáhnout'}
                        </button>
                      ) : !rel.installedVersionId && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          disabled={buildRunning}
                          title="Stáhne se zdrojový kód vydání a hra se z něj připraví"
                          onClick={() => onBuildTag(rel)}
                        >
                          Nainstalovat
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
