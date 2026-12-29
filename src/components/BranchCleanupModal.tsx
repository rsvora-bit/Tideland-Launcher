import { formatBytes } from '../api/launcher';
import type { InstalledVersion } from '../types';

interface BranchCleanupModalProps {
  builds: InstalledVersion[];
  busy: boolean;
  onDelete: () => void;
  onKeep: () => void;
  onLater: () => void;
}

export function BranchCleanupModal({ builds, busy, onDelete, onKeep, onLater }: BranchCleanupModalProps) {
  if (builds.length === 0) return null;
  const total = builds.reduce((sum, build) => sum + build.sizeBytes, 0);

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="branch-cleanup-title">
      <div className="modal-card" style={{ width: 'min(640px, 100%)' }}>
        <h2 id="branch-cleanup-title" className="modal-title">Smazat starší buildy hry?</h2>
        <p className="modal-desc">
          Launcher umí po aktualizaci nechávat jen nejnovější build každé větve. Teď by smazal tyto starší:
        </p>
        <div style={{ maxHeight: '240px', overflowY: 'auto', margin: '12px 0' }}>
          {builds.map((build) => (
            <div key={build.id} className="list-row" style={{ marginBottom: '6px' }}>
              <div style={{ minWidth: 0, flex: 1, overflowWrap: 'anywhere' }}>
                <strong>{build.customLabel || build.name}</strong>
                <div className="field-hint">
                  {build.version} · nainstalováno {build.installedAt}
                </div>
              </div>
              <span className="badge">{formatBytes(build.sizeBytes)}</span>
            </div>
          ))}
        </div>
        <p className="modal-desc">
          Celkem se uvolní <strong>{formatBytes(total)}</strong>. Savy, zálohy, připnuté buildy ani vybraná a spuštěná
          verze se nesmažou. Po potvrzení bude další úklid probíhat automaticky, vypnout ho můžeš v Nastavení.
        </p>
        <div className="modal-actions" style={{ flexWrap: 'wrap', marginTop: '14px' }}>
          <button type="button" className="btn" disabled={busy} onClick={onLater}>
            Rozhodnout později
          </button>
          <button type="button" className="btn btn-sea" disabled={busy} onClick={onKeep}>
            Nechat vše a nemazat
          </button>
          <button type="button" className="btn btn-danger" disabled={busy} onClick={onDelete}>
            {busy ? 'Mažu…' : `Smazat (${builds.length})`}
          </button>
        </div>
      </div>
    </div>
  );
}
