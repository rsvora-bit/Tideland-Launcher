import { useEffect, useMemo, useRef, useState } from 'react';
import type { LogEntry } from '../types';

interface LogDrawerProps {
  open: boolean;
  logs: LogEntry[];
  onClear: () => void;
  onExportLogs: () => void;
  onClose: () => void;
}

type LogFilter = 'all' | 'error' | 'warn' | 'build';

export function LogDrawer({ open, logs, onClear, onExportLogs, onClose }: LogDrawerProps) {
  const [filter, setFilter] = useState<LogFilter>('all');
  const [copied, setCopied] = useState(false);
  const bodyRef = useRef<HTMLDivElement | null>(null);

  const filtered = useMemo(() => {
    if (filter === 'all') return logs;
    return logs.filter((entry) => entry.level === filter);
  }, [logs, filter]);

  useEffect(() => {
    if (!open || !bodyRef.current) return;
    bodyRef.current.scrollTop = bodyRef.current.scrollHeight;
  }, [open, filtered.length]);

  if (!open) return null;

  const handleCopy = async () => {
    const text = filtered
      .map((l) => `[${l.timestamp}] [${l.level.toUpperCase()}] ${l.message}`)
      .join('\n');
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      // Clipboard may be unavailable in restricted contexts.
    }
  };

  return (
    <section className="log-drawer" aria-label="Panel logů">
      <div className="log-drawer-header">
        <div className="inline-group">
          <strong style={{ fontFamily: 'var(--font-display)', letterSpacing: '0.06em', fontSize: '16px' }}>
            PROTOKOL &amp; BUILD LOGY
          </strong>
          <div className="segmented" role="tablist" aria-label="Filtr logů">
            <button
              type="button"
              className={filter === 'all' ? 'active' : ''}
              onClick={() => setFilter('all')}
            >
              Vše ({logs.length})
            </button>
            <button
              type="button"
              className={filter === 'error' ? 'active' : ''}
              onClick={() => setFilter('error')}
            >
              Chyby
            </button>
            <button
              type="button"
              className={filter === 'warn' ? 'active' : ''}
              onClick={() => setFilter('warn')}
            >
              Varování
            </button>
            <button
              type="button"
              className={filter === 'build' ? 'active' : ''}
              onClick={() => setFilter('build')}
            >
              Build
            </button>
          </div>
        </div>

        <div className="inline-group">
          <button type="button" className="btn" onClick={handleCopy} disabled={filtered.length === 0}>
            {copied ? 'Zkopírováno' : 'Kopírovat'}
          </button>
          <button type="button" className="btn" onClick={onExportLogs} disabled={logs.length === 0}>
            Exportovat (.txt)
          </button>
          <button type="button" className="btn" onClick={onClear} disabled={logs.length === 0}>
            Vyčistit
          </button>
          <button type="button" className="btn" onClick={onClose}>
            Skrýt
          </button>
        </div>
      </div>

      <div className="log-drawer-body" ref={bodyRef}>
        {filtered.length === 0 ? (
          <div className="field-hint" style={{ padding: '14px 0' }}>
            Pro vybraný filtr zatím nejsou žádné záznamy.
          </div>
        ) : (
          filtered.map((entry) => (
            <div key={entry.id} className="log-line">
              <span className="log-ts">{entry.timestamp}</span>
              <span className={`log-lvl log-lvl-${entry.level}`}>{entry.level}</span>
              <span>{entry.message}</span>
            </div>
          ))
        )}
      </div>
    </section>
  );
}
