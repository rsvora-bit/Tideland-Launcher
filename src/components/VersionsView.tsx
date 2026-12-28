import { useState } from 'react';
import { formatBytes, launcherApi } from '../api/launcher';
import type {
  ChangelogPreview,
  DownloadProgressEvent,
  GithubReleaseInfo,
  InstalledVersion,
  ServerStatus,
} from '../types';

interface VersionsViewProps {
  loading: boolean;
  versions: InstalledVersion[];
  activeSource: string;
  server: ServerStatus;
  releases: GithubReleaseInfo[];
  releasesLoading: boolean;
  releasesError: string | null;
  downloadProgress: DownloadProgressEvent | null;
  importingZip: boolean;
  onImportZip: () => void;
  onActivateVersion: (id: string) => void;
  onRequestDeleteVersion: (ver: InstalledVersion) => void;
  onRefreshReleases: () => void;
  onDownloadRelease: (release: GithubReleaseInfo) => void;
  onOpenReleaseUrl: (url: string) => void;
  onOpenVersionsFolder: () => void;
}

export function VersionsView({
  loading,
  versions,
  activeSource,
  server,
  releases,
  releasesLoading,
  releasesError,
  downloadProgress,
  importingZip,
  onImportZip,
  onActivateVersion,
  onRequestDeleteVersion,
  onRefreshReleases,
  onDownloadRelease,
  onOpenReleaseUrl,
  onOpenVersionsFolder,
}: VersionsViewProps) {
  const [openNotesTag, setOpenNotesTag] = useState<string | null>(null);
  const [parsedNotes, setParsedNotes] = useState<Record<string, ChangelogPreview>>({});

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
        // Keep drawer closed or fallback gracefully if notes parsing fails.
      }
    }
  };

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Knihovna verzí</h1>
          <p className="view-subtitle">
            Import lokálních <code>.zip</code> buildů i přehled vydání z{' '}
            <code>rsvora-bit/Tideland</code>.
          </p>
        </div>
        <div className="inline-group">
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
          <h2 className="card-title">Nainstalované buildy ({versions.length})</h2>
        </div>

        {loading ? (
          <div className="loading-state">
            <strong>Načítám nainstalované verze…</strong>
          </div>
        ) : versions.length === 0 ? (
          <div className="empty-state">
            <strong>Zatím nemáte naimportovaný žádný build</strong>
            <span>
              Klikněte na „+ Importovat .zip build“ a vyberte archiv s <code>index.html</code> v
              kořeni nebo ve složce <code>dist/</code>.
            </span>
          </div>
        ) : (
          <div className="item-list">
            {versions.map((ver) => {
              const isActive = activeSource === `version:${ver.id}`;
              const isServedNow =
                server.running && server.sourceId === `version:${ver.id}`;
              return (
                <div key={ver.id} className={`list-row ${isActive ? 'is-active' : ''}`}>
                  <div className="list-row-main">
                    <div className="list-row-title">
                      <span>{ver.name}</span>
                      <span className="badge">{ver.version}</span>
                      <span className="badge">
                        {ver.source === 'github' ? 'GitHub' : 'ZIP'}
                      </span>
                      {isActive && <span className="badge badge-sea">Aktivní</span>}
                      {isServedNow && <span className="badge badge-success">Běží na serveru</span>}
                    </div>
                    <div className="list-row-sub">
                      <span>ID: {ver.id}</span>
                      <span>Velikost: {formatBytes(ver.sizeBytes)}</span>
                      <span>Nainstalováno: {ver.installedAt}</span>
                    </div>
                  </div>
                  <div className="list-row-actions">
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
            disabled={releasesLoading}
            onClick={onRefreshReleases}
          >
            {releasesLoading ? 'Načítám…' : 'Obnovit seznam'}
          </button>
        </div>

        {releasesLoading && releases.length === 0 ? (
          <div className="loading-state">
            <strong>Načítám vydání z GitHub Releases…</strong>
          </div>
        ) : releasesError ? (
          <div className="banner banner-error">
            <span>{releasesError}</span>
            <button type="button" className="btn" onClick={onRefreshReleases}>
              Zkusit znovu
            </button>
          </div>
        ) : releases.length === 0 ? (
          <div className="empty-state">
            <strong>Na GitHubu zatím nejsou žádná vydání</strong>
            <span>Jakmile vyjde release na rsvora-bit/Tideland, zobrazí se zde.</span>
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
                activeSource === `version:${rel.installedVersionId}`;
              const notesOpen = openNotesTag === rel.tagName;
              const notesPreview = parsedNotes[rel.tagName];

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
                      {!notesPreview ? (
                        <span className="field-hint">Načítám poznámky k vydání…</span>
                      ) : notesPreview.entries.length === 0 ? (
                        <span className="field-hint">
                          Release neobsahuje žádné textové poznámky.
                        </span>
                      ) : (
                        <div className="changelog-list">
                          {notesPreview.entries.map((entry, idx) =>
                            entry.kind === 'subheading' ? (
                              <div key={idx} className="changelog-sub">
                                {entry.text}
                              </div>
                            ) : entry.kind === 'bullet' ? (
                              <div key={idx} className="changelog-bullet">
                                {entry.text}
                              </div>
                            ) : (
                              <div key={idx} className="changelog-text">
                                {entry.text}
                              </div>
                            )
                          )}
                        </div>
                      )}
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
