import type { ServerStatus, TabId } from '../types';

interface SidebarProps {
  activeTab: TabId;
  onSelectTab: (tab: TabId) => void;
  server: ServerStatus;
  effectivePort: number;
  friendMode: boolean;
  developerMode: boolean;
  launcherVersion: string | null;
}

const NAV_ITEMS: Array<{ id: TabId; label: string; icon: 'home' | 'versions' | 'storage' | 'benchmarks' | 'backups' | 'settings' }> = [
  { id: 'home', label: 'Hlavní', icon: 'home' },
  { id: 'versions', label: 'Knihovna verzí', icon: 'versions' },
  { id: 'storage', label: 'Úložiště', icon: 'storage' },
  { id: 'benchmarks', label: 'Benchmarky', icon: 'benchmarks' },
  { id: 'backups', label: 'Savy & Zálohy', icon: 'backups' },
  { id: 'settings', label: 'Nastavení', icon: 'settings' },
];

function NavIcon({ kind }: { kind: 'home' | 'versions' | 'storage' | 'benchmarks' | 'backups' | 'settings' }) {
  switch (kind) {
    case 'home':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5.5v-6h-5v6H4a1 1 0 0 1-1-1v-9.5Z" />
        </svg>
      );
    case 'versions':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <path d="M4 7.5 12 3l8 4.5-8 4.5L4 7.5Z" />
          <path d="M4 12.5 12 17l8-4.5" />
          <path d="M4 17.5 12 22l8-4.5" />
        </svg>
      );
    case 'storage':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <ellipse cx="12" cy="6" rx="8" ry="3" />
          <path d="M4 6v6c0 1.66 3.58 3 8 3s8-1.34 8-3V6" />
          <path d="M4 12v6c0 1.66 3.58 3 8 3s8-1.34 8-3v-6" />
        </svg>
      );
    case 'benchmarks':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <path d="M3 17l6-6 4 4 8-8" />
          <path d="M17 7h4v4" />
        </svg>
      );
    case 'backups':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <path d="M5 4h11l3 3v13a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1Z" />
          <path d="M8 4v5h7V4M8 21v-6h8v6" />
        </svg>
      );
    case 'settings':
      return (
        <svg className="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.79 1 1.44 1.07H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51.93Z" />
        </svg>
      );
  }
}

export function Sidebar({
  activeTab,
  onSelectTab,
  server,
  effectivePort,
  friendMode,
  developerMode,
  launcherVersion,
}: SidebarProps) {
  return (
    <aside className="sidebar" aria-label="Hlavní navigace">
      <div className="brand-header">
        <div className="brand-emblem" aria-hidden="true">
          <svg width="24" height="24" viewBox="0 0 32 32" fill="none" strokeLinecap="round" strokeLinejoin="round">
            <path d="M8 16 16 4l8 12" stroke="#d98f62" strokeWidth="2.4" />
            <path d="M3 21c4-4 8-4 13 0s9 4 13 0" stroke="#d98f62" strokeWidth="2.2" />
            <path d="M3 27c4-4 8-4 13 0s9 4 13 0" stroke="#83b9b2" strokeWidth="2" />
          </svg>
        </div>
        <div className="brand-text">
          <span className="brand-wordmark">TIDELAND</span>
          <span className="brand-badge">{launcherVersion ? `LAUNCHER v${launcherVersion}` : 'LAUNCHER'}</span>
        </div>
      </div>

      {friendMode && (
        <div style={{ marginTop: '10px', padding: '0 4px' }}>
          <span className="badge badge-sea" style={{ width: '100%', justifyContent: 'center' }}>
            Režim pro kamaráda
          </span>
        </div>
      )}

      <nav className="sidebar-nav">
        {NAV_ITEMS.filter((item) => !((friendMode || !developerMode) && item.id === 'benchmarks')).map((item) => (
          <button
            key={item.id}
            type="button"
            className={`nav-item ${activeTab === item.id ? 'active' : ''}`}
            onClick={() => onSelectTab(item.id)}
          >
            <NavIcon kind={item.icon} />
            <span>{item.label}</span>
          </button>
        ))}
      </nav>

      <div className="sidebar-server-box" aria-live="polite">
        <div className="server-indicator-row">
          <span className={`status-dot ${server.running ? 'online' : 'offline'}`} />
          <span>{server.running ? 'Server běží' : 'Server zastaven'}</span>
        </div>
        <div className="server-meta-line" title={server.url ?? `http://127.0.0.1:${effectivePort}/`}>
          {server.running ? `127.0.0.1:${server.port}` : `Cílový port :${effectivePort}`}
        </div>
        {server.running && server.sourceLabel && (
          <div className="server-meta-line" title={server.sourceLabel}>
            {server.sourceLabel}
          </div>
        )}
      </div>
    </aside>
  );
}
