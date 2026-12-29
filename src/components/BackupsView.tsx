import { useState } from 'react';
import { formatBytes } from '../api/launcher';
import type { SaveBackupEntry } from '../types';

interface BackupsViewProps {
  loading: boolean;
  error: string | null;
  backups: SaveBackupEntry[];
  dataDir: string;
  onImportBackup: () => void;
  onExportBackup: (entry: SaveBackupEntry) => void;
  onSetBackupLabel: (id: string, label: string | null) => void;
  onRequestDeleteBackup: (entry: SaveBackupEntry) => void;
  onOpenBackupsFolder: () => void;
  onRetry: () => void;
}

const EXPORT_SNIPPET = "copy(localStorage.getItem('tideland:save:v1:slot:1'))";

export function BackupsView({
  loading,
  error,
  backups,
  dataDir,
  onImportBackup,
  onExportBackup,
  onSetBackupLabel,
  onRequestDeleteBackup,
  onOpenBackupsFolder,
  onRetry,
}: BackupsViewProps) {
  const [copied, setCopied] = useState(false);
  const [editingLabelId, setEditingLabelId] = useState<string | null>(null);
  const [labelDraft, setLabelDraft] = useState('');
  const [filterText, setFilterText] = useState('');

  const backupsDirDisplay = dataDir
    ? `${dataDir}${dataDir.includes('/') ? '/' : '\\'}save-backups`
    : '%LOCALAPPDATA%\\TidelandLauncher\\save-backups';

  const handleCopySnippet = async () => {
    try {
      await navigator.clipboard.writeText(EXPORT_SNIPPET);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // Clipboard might fail in restricted environments.
    }
  };

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Savy &amp; Zálohy</h1>
          <p className="view-subtitle">
            Bezpečná správa exportovaných <code>.json</code> savů v{' '}
            <code>{backupsDirDisplay}</code>.
          </p>
        </div>
        <div className="inline-group">
          <button type="button" className="btn" onClick={onOpenBackupsFolder}>
            Otevřít složku záloh
          </button>
          <button type="button" className="btn btn-sea" onClick={onImportBackup}>
            + Importovat .json zálohu
          </button>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <div>
            <h2 className="card-title">Jak vyexportovat save z veřejné v0.20</h2>
            <span className="field-hint">
              Launcher nikdy nesahá přímo na zamčenou databázi LevelDB v běžícím Chromu. Save si
              bezpečně zkopíruj přes vývojářskou konzoli prohlížeče (F12 → Console):
            </span>
          </div>
        </div>

        <div className="code-copy-box">
          <code>{EXPORT_SNIPPET}</code>
          <button type="button" className="btn btn-sea" onClick={handleCopySnippet}>
            {copied ? 'Zkopírováno!' : 'Kopírovat příkaz'}
          </button>
        </div>

        <p className="field-hint" style={{ margin: '8px 0 0' }}>
          Pro sloty 2 až 5 stačí v příkazu změnit koncové číslo (např.{' '}
          <code>tideland:save:v1:slot:2</code>), vložit obsah do souboru <code>save.json</code> a
          naimportovat ho sem. <strong>Poznámka pro v0.21+:</strong> novější verze hry už mají
          tlačítka Export / Import <code>.json</code> přímo v menu hry.
        </p>
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">Uložené zálohy ({backups.length})</h2>
        </div>

        {loading ? (
          <div className="loading-state">
            <strong>Načítám seznam záloh savů…</strong>
          </div>
        ) : error ? (
          <div className="banner banner-error">
            <span>{error}</span>
            <button type="button" className="btn" onClick={onRetry}>
              Zkusit znovu
            </button>
          </div>
        ) : backups.length === 0 ? (
          <div className="empty-state">
            <strong>Zatím nemáte žádné uložené zálohy savů</strong>
            <span>
              Naimportujte existující <code>.json</code> export savu přes tlačítko „+ Importovat
              .json zálohu“.
            </span>
          </div>
        ) : (
          <>
          <div style={{ marginBottom: '10px' }}>
            <input
              type="text"
              className="input"
              placeholder="Filtrovat podle názvu, štítku nebo verze (např. v20)…"
              value={filterText}
              onChange={(e) => setFilterText(e.target.value)}
            />
          </div>
          <div className="item-list">
            {backups
              .filter((item) => {
                const q = filterText.trim().toLowerCase();
                if (!q) return true;
                return (
                  item.fileName.toLowerCase().includes(q) ||
                  (item.label ?? '').toLowerCase().includes(q) ||
                  (item.metadata.saveVersion !== null && `v${item.metadata.saveVersion}`.includes(q))
                );
              })
              .map((item) => (
              <div key={item.id} className="list-row">
                <div className="list-row-main">
                  <div className="list-row-title">
                    <span>{item.fileName}</span>
                    {item.metadata.recognizedTidelandSave ? (
                      <span className="badge badge-success">Tideland Save</span>
                    ) : (
                      <span className="badge">Obecný JSON</span>
                    )}
                    {item.metadata.seed !== null && (
                      <span className="badge badge-sea">Seed: {item.metadata.seed}</span>
                    )}
                    {item.metadata.worldRevision !== null && (
                      <span className="badge">Revize světa: {item.metadata.worldRevision}</span>
                    )}
                  </div>
                  <div className="list-row-sub">
                    <span>Velikost: {formatBytes(item.sizeBytes)}</span>
                    <span>Soubor upraven: {item.modifiedAt}</span>
                    {item.metadata.saveVersion !== null && (
                      <span>Formát savu v{item.metadata.saveVersion}</span>
                    )}
                    {item.metadata.structureCount !== null && (
                      <span>Staveb: {item.metadata.structureCount}</span>
                    )}
                    {item.metadata.savedAtLabel && (
                      <span>Uloženo ve hře: {item.metadata.savedAtLabel}</span>
                    )}
                    {item.label && <span className="badge badge-sea">{item.label}</span>}
                  </div>
                  {editingLabelId === item.id && (
                    <div className="inline-group" style={{ marginTop: '6px' }}>
                      <input
                        type="text"
                        className="input"
                        placeholder="Štítek (např. v0.20 před updatem)…"
                        value={labelDraft}
                        onChange={(e) => setLabelDraft(e.target.value)}
                      />
                      <button
                        type="button"
                        className="btn btn-sea"
                        onClick={() => {
                          onSetBackupLabel(item.id, labelDraft.trim() || null);
                          setEditingLabelId(null);
                        }}
                      >
                        Uložit
                      </button>
                      <button
                        type="button"
                        className="btn"
                        onClick={() => setEditingLabelId(null)}
                      >
                        Zrušit
                      </button>
                    </div>
                  )}
                </div>
                <div className="list-row-actions">
                  <button
                    type="button"
                    className="btn"
                    onClick={() => {
                      setEditingLabelId(item.id);
                      setLabelDraft(item.label ?? '');
                    }}
                  >
                    Štítek
                  </button>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => onExportBackup(item)}
                  >
                    Uložit kopii…
                  </button>
                  <button
                    type="button"
                    className="btn btn-danger"
                    onClick={() => onRequestDeleteBackup(item)}
                  >
                    Smazat
                  </button>
                </div>
              </div>
            ))}
          </div>
          </>
        )}
      </section>
    </>
  );
}
