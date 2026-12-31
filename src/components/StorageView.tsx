import { useEffect, useState } from 'react';
import { diffAreas } from '../utils/diffAreas';
import { formatBytes, launcherApi } from '../api/launcher';
import type {
  InstalledVersion,
  IntegrityReport,
  LauncherConfig,
  ServerStatus,
  StorageUsageStats,
  UpdateCheckResult,
  VersionDiffReport,
} from '../types';

interface StorageViewProps {
  config: LauncherConfig;
  versions: InstalledVersion[];
  server: ServerStatus;
  storage: StorageUsageStats;
  updates: UpdateCheckResult | null;
  buildRunning: boolean;
  dataDir: string;
  onVerifyIntegrity: (id: string) => Promise<IntegrityReport | null>;
  onCreateManifest: (id: string) => Promise<IntegrityReport | null>;
  onReinstallVersion: (ver: InstalledVersion) => void;
  onRequestUninstallVersion: (ver: InstalledVersion) => void;
  onBuildBranch: (branch: string) => void;
  onClearGitCache: (mode: 'worktree' | 'all') => void;
  onOpenFolder: (
    target: 'data' | 'backups' | 'versions' | 'gitCache' | 'isolatedProfile' | 'browserProfiles' | 'devRepo'
  ) => void;
}

function formatGbMb(bytes: number): string {
  const gb = bytes / (1024 * 1024 * 1024);
  if (gb >= 1) {
    return `${gb.toFixed(2)} GB`;
  }
  return formatBytes(bytes);
}

export function StorageView({
  config,
  versions,
  server,
  storage,
  updates,
  buildRunning,
  dataDir,
  onVerifyIntegrity,
  onCreateManifest,
  onReinstallVersion,
  onRequestUninstallVersion,
  onBuildBranch,
  onClearGitCache,
  onOpenFolder,
}: StorageViewProps) {
  const [reports, setReports] = useState<Record<string, IntegrityReport>>({});
  const [verifyingId, setVerifyingId] = useState<string | null>(null);
  const [diffIdA, setDiffIdA] = useState<string>('');
  const [diffIdB, setDiffIdB] = useState<string>('');
  const [diffReport, setDiffReport] = useState<VersionDiffReport | null>(null);
  const [diffError, setDiffError] = useState<string | null>(null);
  const [diffLoading, setDiffLoading] = useState(false);
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [diffPreviewImages, setDiffPreviewImages] = useState<string[]>([]);

  useEffect(() => {
    let cancelled = false;
    setDiffPreviewImages([]);
    const ver = versions.find((item) => item.id === diffReport?.idB);
    const urls = Array.from(
      (ver?.releaseNotes ?? '').matchAll(
        /https:\/\/(?:github\.com|raw\.githubusercontent\.com)\/rsvora-bit\/Tideland\/[^\s)"']+\.(?:png|jpe?g|webp)/gi
      )
    ).map((match) => match[0]).slice(0, 2);
    if (urls.length === 0) return () => { cancelled = true; };
    void Promise.all(urls.map((url) => launcherApi.fetchDiffPreview(url).catch(() => null))).then((images) => {
      if (!cancelled) setDiffPreviewImages(images.filter((image): image is string => image !== null));
    });
    return () => { cancelled = true; };
  }, [diffReport?.idB, versions]);

  const totalApp =
    storage.totalAppBytes ??
    storage.versionsBytes + storage.gitCacheBytes + (storage.saveBackupsBytes ?? 0) + (storage.browserProfilesBytes ?? 0);
  const parts = [
    { name: 'Verze', bytes: storage.versionsBytes, color: 'var(--copper)' },
    { name: 'Zdrojové soubory větví (git-cache)', bytes: storage.gitCacheBytes, color: 'var(--sea)' },
    { name: 'Zálohy savů', bytes: storage.saveBackupsBytes ?? 0, color: 'var(--warn)' },
    { name: 'Profily prohlížeče', bytes: storage.browserProfilesBytes ?? 0, color: '#8a8f98' },
  ];

  const handleVerify = async (id: string) => {
    setVerifyingId(id);
    try {
      const rep = await onVerifyIntegrity(id);
      if (rep) setReports((prev) => ({ ...prev, [id]: rep }));
    } finally {
      setVerifyingId(null);
    }
  };

  const handleCreateBaseline = async (id: string) => {
    setVerifyingId(id);
    try {
      const rep = await onCreateManifest(id);
      if (rep) setReports((prev) => ({ ...prev, [id]: rep }));
    } finally {
      setVerifyingId(null);
    }
  };

  const handleCopyPath = async (id: string, p: string) => {
    try {
      await navigator.clipboard.writeText(p);
      setCopiedId(id);
      window.setTimeout(() => setCopiedId(null), 1600);
    } catch {
      // Ignore clipboard failures.
    }
  };

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Úložiště &amp; Integrita</h1>
          <p className="view-subtitle">
            Přehled využití disku, ověření souborů (SHA-256 manifest), reinstalace a čištění cache.
          </p>
        </div>
        <div className="inline-group">
          <button type="button" className="btn" onClick={() => onOpenFolder('data')}>
            Otevřít datovou složku
          </button>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">Využití disku</h2>
            <span className="field-hint">
              Celkem launcher zabírá <strong>{formatGbMb(totalApp)}</strong>
              {storage.freeDiskBytes != null && (
                <> · Volné místo na disku: <strong>{formatGbMb(storage.freeDiskBytes)}</strong></>
              )}
            </span>
          </div>
          <span className="badge badge-sea">{storage.versionCount} nainstalovaných verzí</span>
        </div>

        <div
          style={{
            display: 'flex',
            height: '12px',
            borderRadius: '6px',
            overflow: 'hidden',
            background: 'rgba(255,255,255,0.06)',
            margin: '10px 0',
          }}
          aria-label="Rozložení místa na disku"
        >
          {parts.filter((part) => part.bytes > 0).map((part) => (
            <div key={part.name} style={{ flex: `${part.bytes} 0 0`, background: part.color }} title={`${part.name}: ${formatBytes(part.bytes)}`} />
          ))}
        </div>

        <div className="inline-group" style={{ flexWrap: 'wrap', gap: '14px' }}>
          {parts.map((part) => (
            <span key={part.name} className="field-hint">
              <span style={{ color: part.color }}>●</span> {part.name}: <strong>{formatBytes(part.bytes)}</strong>
            </span>
          ))}
        </div>
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">Nainstalované buildy ({versions.length})</h2>
          <button type="button" className="btn" onClick={() => onOpenFolder('versions')}>
            Otevřít složku verzí
          </button>
        </div>

        {versions.length === 0 ? (
          <div className="empty-state">
            <strong>Žádný build není nainstalovaný</strong>
            <span>Nainstalujte verzi v Knihovně verzí.</span>
          </div>
        ) : (
          <div className="item-list">
            {versions.map((ver) => {
              const installDir = ver.distPath.replace(/[\\/]dist$/, '');
              const isServedNow = server.running && server.sourceId === `version:${ver.id}`;
              const rep = reports[ver.id];
              const branchUpdate = ver.branch
                ? updates?.branchUpdates.find((b) => b.branch === ver.branch && b.updateAvailable)
                : undefined;

              const isActive = config.activeSource === `version:${ver.id}`;
              const isLatestForBranch = Boolean(
                ver.branch &&
                  versions.find((other) => other.branch === ver.branch)?.id === ver.id
              );

              return (
                <div key={ver.id} className="list-row" style={{ flexDirection: 'column', alignItems: 'stretch' }}>
                  <div className="list-row-split">
                    <div className="list-row-main">
                      <div className="list-row-title">
                        <span>{ver.customLabel || ver.name}</span>
                        {isActive && <span className="badge badge-sea">Aktivní</span>}
                        {isLatestForBranch && <span className="badge badge-success">Nejnovější</span>}
                        {ver.pinned && <span className="badge">Připnuto</span>}
                        <span className="badge">{formatBytes(ver.sizeBytes)}</span>
                        {ver.fileCount != null && <span className="badge">{ver.fileCount} souborů</span>}
                        {isServedNow && <span className="badge badge-success">Běží na serveru</span>}
                        {rep && rep.ok && <span className="badge badge-success">Integrita OK ({rep.checkedCount})</span>}
                        {rep && !rep.ok && !rep.hasManifest && (
                          <span className="badge badge-warn">Chybí manifest.json</span>
                        )}
                        {rep && !rep.ok && rep.hasManifest && (
                          <span className="badge badge-error">
                            Poškozeno ({rep.missingFiles.length} chybí, {rep.corruptedFiles.length} změněno)
                          </span>
                        )}
                      </div>
                      <div className="list-row-sub">
                        <code className="inline-code-chip" title={installDir}>{installDir}</code>
                        {ver.lastPlayedAt && <span>Naposledy hráno: {ver.lastPlayedAt}</span>}
                      </div>
                    </div>

                    <div className="list-row-actions">
                      {branchUpdate && !buildRunning && (
                        <button type="button" className="btn btn-sea" onClick={() => onBuildBranch(branchUpdate.branch)}>
                          Aktualizovat ({branchUpdate.remoteShortSha})
                        </button>
                      )}
                      <button type="button" className="btn" onClick={() => handleCopyPath(ver.id, installDir)}>
                        {copiedId === ver.id ? 'Zkopírováno' : 'Kopírovat cestu'}
                      </button>
                      <button
                        type="button"
                        className="btn"
                        disabled={verifyingId === ver.id}
                        onClick={() => void handleVerify(ver.id)}
                      >
                        {verifyingId === ver.id ? 'Ověřuji…' : 'Ověřit soubory'}
                      </button>
                      {rep && !rep.hasManifest && (
                        <button
                          type="button"
                          className="btn btn-sea"
                          disabled={verifyingId === ver.id}
                          onClick={() => void handleCreateBaseline(ver.id)}
                        >
                          Vytvořit základní manifest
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
                        onClick={() => onRequestUninstallVersion(ver)}
                      >
                        Odinstalovat
                      </button>
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>

      {!config.friendMode && (config.developerMode ?? false) && (
        <section className="glass-card">
          <div className="card-header-row">
            <div>
              <h2 className="card-title">Vývojářská cache &amp; profily prohlížeče</h2>
              <span className="field-hint">Kořen dat: <code>{dataDir}</code></span>
            </div>
          </div>
          <div className="item-list">
            <div className="list-row">
              <div className="list-row-main">
                <div className="list-row-title">
                  <span>git-cache/repo</span>
                  <span className="badge">{formatBytes(storage.gitCacheRepoBytes ?? 0)}</span>
                </div>
                <div className="list-row-sub"><span>Interní klon repozitáře Tideland pro build větví.</span></div>
              </div>
              <div className="list-row-actions">
                <button type="button" className="btn" onClick={() => onOpenFolder('gitCache')}>Otevřít složku</button>
                <button type="button" className="btn btn-danger" disabled={buildRunning} onClick={() => onClearGitCache('all')}>
                  Vyčistit celou git-cache
                </button>
              </div>
            </div>

            <div className="list-row">
              <div className="list-row-main">
                <div className="list-row-title">
                  <span>git-cache/build-worktree</span>
                  <span className="badge">{formatBytes(storage.gitCacheWorktreeBytes ?? 0)}</span>
                  <span className="badge">node_modules: {formatBytes(storage.gitCacheNodeModulesBytes ?? 0)}</span>
                </div>
                <div className="list-row-sub"><span>Pracovní strom pro npm ci a npm run build.</span></div>
              </div>
              <div className="list-row-actions">
                <button type="button" className="btn btn-danger" disabled={buildRunning} onClick={() => onClearGitCache('worktree')}>
                  Vyčistit build-worktree
                </button>
              </div>
            </div>

            <div className="list-row">
              <div className="list-row-main">
                <div className="list-row-title">
                  <span>browser-profiles</span>
                  <span className="badge">{formatBytes(storage.browserProfilesBytes ?? 0)}</span>
                </div>
                <div className="list-row-sub"><span>Izolované profily prohlížeče a jejich localStorage.</span></div>
              </div>
              <div className="list-row-actions">
                <button type="button" className="btn" onClick={() => onOpenFolder('browserProfiles')}>Otevřít složku profilů</button>
              </div>
            </div>
          </div>
        </section>
      )}

      {config.diskLimitGb &&
        totalApp > config.diskLimitGb * 1024 * 1024 * 1024 && (
          <div className="banner banner-warn">
            Využití místa launcherem ({formatGbMb(totalApp)}) překročilo
            nastavený limit {config.diskLimitGb} GB. Zvažte vyčištění starých nepřipnutých buildů
            nebo <code>build-worktree</code>.
          </div>
        )}

      {versions.length >= 2 && (
        <section className="glass-card">
          <div className="card-header-row">
            <div>
              <h2 className="card-title">Porovnání dvou buildů (Slot Diff)</h2>
              <span className="field-hint">
                Porovná soubory, velikost a změny mezi dvěma nainstalovanými sloty podle manifest.json.
              </span>
            </div>
          </div>
          <div className="inline-group" style={{ flexWrap: 'wrap', marginBottom: '12px' }}>
            <select
              className="select"
              aria-label="Build A"
              value={diffIdA}
              onChange={(e) => setDiffIdA(e.target.value)}
            >
              <option value="">Vyberte build A…</option>
              {versions.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.customLabel || v.name} ({v.id})
                </option>
              ))}
            </select>
            <span>→</span>
            <select
              className="select"
              aria-label="Build B"
              value={diffIdB}
              onChange={(e) => setDiffIdB(e.target.value)}
            >
              <option value="">Vyberte build B…</option>
              {versions.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.customLabel || v.name} ({v.id})
                </option>
              ))}
            </select>
            <button
              type="button"
              className="btn btn-sea"
              disabled={!diffIdA || !diffIdB || diffIdA === diffIdB || diffLoading}
              onClick={() => {
                setDiffLoading(true);
                setDiffError(null);
                void launcherApi
                  .compareVersions(diffIdA, diffIdB)
                  .then((res) => setDiffReport(res))
                  .catch((err) => setDiffError(err?.message ?? String(err)))
                  .finally(() => setDiffLoading(false));
              }}
            >
              {diffLoading ? 'Porovnávám…' : 'Porovnat'}
            </button>
          </div>
          {diffError && <div className="banner banner-error">{diffError}</div>}
          {diffReport && (
            <div className="list-stack">
              <div className="list-row">
                <div className="list-row-main">
                  <div className="list-row-title">
                    {diffReport.idA} → {diffReport.idB}
                  </div>
                  <div className="list-row-sub">
                    <span>
                      Velikost: {formatBytes(diffReport.sizeBytesA)} →{' '}
                      {formatBytes(diffReport.sizeBytesB)} (
                      {diffReport.sizeDeltaBytes >= 0 ? '+' : ''}
                      {formatBytes(Math.abs(diffReport.sizeDeltaBytes))})
                    </span>
                    <span>
                      Soubory: {diffReport.fileCountA} → {diffReport.fileCountB}
                    </span>
                    <span className="badge badge-success">+{diffReport.addedFiles.length} přidáno</span>
                    <span className="badge badge-sea">~{diffReport.changedFiles.length} změněno</span>
                    <span className="badge">-{diffReport.removedFiles.length} odebráno</span>
                  </div>
                  {(diffReport.addedFiles.length > 0 || diffReport.changedFiles.length > 0) && (
                    <div className="list-row-sub" style={{ marginTop: '6px', flexWrap: 'wrap' }}>
                      {diffReport.addedFiles.slice(0, 4).map((f) => (
                        <code key={`add-${f}`} className="inline-code-chip">+ {f}</code>
                      ))}
                      {diffReport.changedFiles.slice(0, 4).map((f) => (
                        <code key={`chg-${f}`} className="inline-code-chip">~ {f}</code>
                      ))}
                    </div>
                  )}
                  {(() => {
                    // Without pictures the list says where the changes are.
                    if (diffPreviewImages.length === 0) {
                      const areas = diffAreas(diffReport);
                      return areas.length === 0 ? (
                        <span className="field-hint">Oba buildy mají stejné soubory.</span>
                      ) : (
                        <ul className="diff-areas">
                          {areas.slice(0, 8).map(([area, count]) => (
                            <li key={area}><code>{area}</code> {count.join(' · ')}</li>
                          ))}
                          {areas.length > 8 && <li>a dalších {areas.length - 8} složek</li>}
                        </ul>
                      );
                    }
                    return (
                      <div style={{ display: 'flex', gap: '10px', flexWrap: 'wrap', marginTop: '8px' }}>
                        {diffPreviewImages.map((src, index) => (
                          <img
                            key={`${diffReport.idB}-${index}`}
                            src={src}
                            alt={`Náhled změn ${diffReport.idB}`}
                            style={{
                              maxWidth: '280px',
                              borderRadius: '8px',
                              border: '1px solid rgba(235, 234, 221, 0.14)',
                            }}
                          />
                        ))}
                      </div>
                    );
                  })()}
                </div>
              </div>
            </div>
          )}
        </section>
      )}
    </>
  );
}
