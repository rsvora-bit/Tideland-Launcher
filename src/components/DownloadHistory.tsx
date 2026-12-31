import { canRetry, type DownloadRecord } from '../utils/downloadHistory';
import { formatDuration } from '../utils/transfer';

const STATES: Record<DownloadRecord['state'], [string, string]> = {
  running: ['Probíhá', 'badge-warn'],
  done: ['Hotovo', 'badge-success'],
  failed: ['Nepovedlo se', 'badge-error'],
  cancelled: ['Zrušeno', ''],
};

interface DownloadHistoryProps {
  records: readonly DownloadRecord[];
  busy: boolean;
  onRetry: (record: DownloadRecord) => void;
  onClear: () => void;
}

export function DownloadHistory({ records, busy, onRetry, onClear }: DownloadHistoryProps) {
  if (records.length === 0) return null;
  return (
    <section className="glass-card">
      <div className="card-header-row">
        <div>
          <h2 className="card-title">Historie stahování</h2>
          <span className="field-hint">Přerušené stahování vydání naváže tam, kde skončilo. Větev se připravuje od začátku.</span>
        </div>
        <button type="button" className="btn" disabled={busy} onClick={onClear}>Vymazat historii</button>
      </div>
      <div className="item-list">
        {records.map((record) => (
          <div key={record.id} className="list-row">
            <div className="list-row-main">
              <div className="list-row-title">
                <span>{record.kind === 'branch' ? 'Větev' : 'Vydání'} {record.target}</span>
                <span className={`badge ${STATES[record.state][1]}`}>{STATES[record.state][0]}</span>
              </div>
              <div className="list-row-sub">
                <span>{new Date(record.startedAt).toLocaleString('cs-CZ')}</span>
                {record.finishedAt !== null && <span>trvalo {formatDuration((record.finishedAt - record.startedAt) / 1000)}</span>}
                {record.reason && <span>{record.reason}</span>}
              </div>
            </div>
            {canRetry(records, record) && (
              <button type="button" className="btn btn-sea" disabled={busy} onClick={() => onRetry(record)}>Zkusit znovu</button>
            )}
          </div>
        ))}
      </div>
    </section>
  );
}
