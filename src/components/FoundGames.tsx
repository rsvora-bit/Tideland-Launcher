import { useState } from 'react';
import { formatBytes } from '../api/launcher';
import type { FinderReport, FoundGame } from '../types';

export interface FoundGamesProps {
  report: FinderReport | null;
  searching: boolean;
  importing: boolean;
  hidden: readonly string[];
  /** Path of the folder that is played now. */
  activePath: string | null;
  onSearch: () => void;
  onAddFolder: () => void;
  onUse: (game: FoundGame) => void;
  onImport: (game: FoundGame) => void;
  onShow: (path: string) => void;
  onCopyPath: (path: string) => void;
  onHide: (path: string) => void;
  onUnhideAll: () => void;
}

/** Keeps the start and the end of a long path, which say the most. */
export function shortPath(path: string, limit = 64): string {
  if (path.length <= limit) return path;
  const head = Math.floor(limit * 0.3);
  return `${path.slice(0, head)}…${path.slice(path.length - (limit - head - 1))}`;
}

export function FoundGames(props: FoundGamesProps) {
  const { report, searching, importing, hidden, activePath } = props;
  const [showHidden, setShowHidden] = useState(false);
  const games = (report?.games ?? []).filter((game) => showHidden || !hidden.includes(game.path));
  const hiddenCount = (report?.games ?? []).filter((game) => hidden.includes(game.path)).length;

  return (
    <section className="glass-card" aria-busy={searching}>
      <div className="card-header-row">
        <div>
          <h2 className="card-title">Hra už v počítači</h2>
          <span className="field-hint">
            Hledá rozbalenou hru a archivy .zip ve složkách Stažené soubory, Plocha a Dokumenty. Nic nemění ani nestahuje.
          </span>
        </div>
        <div className="inline-group" style={{ flexWrap: 'wrap' }}>
          <button type="button" className="btn" onClick={props.onAddFolder}>Přidat složku…</button>
          <button type="button" className="btn btn-sea" disabled={searching} onClick={props.onSearch}>
            {searching ? 'Hledám…' : report ? 'Hledat znovu' : 'Najít hru v počítači'}
          </button>
        </div>
      </div>

      {report && !searching && (
        <p className="field-hint" style={{ margin: '0 0 8px' }}>
          {report.games.length === 0 ? 'Nic se nenašlo. ' : ''}Prohledáno: {report.searched.map((path) => shortPath(path, 40)).join(', ') || 'žádná složka'}
          {report.incomplete ? ' · Hledání skončilo na limitu, další kopie mohou chybět. Přidej přesnější složku.' : ''}
        </p>
      )}

      <div className="item-list">
        {games.map((game) => {
          const playable = game.kind === 'external-dist';
          const active = activePath === game.path;
          return (
            <div key={game.path} className={`list-row list-row-split ${active ? 'is-active' : ''}`}>
              <div className="list-row-main">
                <div className="list-row-title">
                  <span>{game.name}</span>
                  <span className="badge badge-success">Nalezeno v PC</span>
                  <span className="badge">{playable ? 'Připraveno ke hraní' : 'Archiv, je potřeba importovat'}</span>
                  {active && <span className="badge badge-sea">Vybráno</span>}
                </div>
                <div className="list-row-sub">
                  <code className="inline-code-chip" title={game.path}>{shortPath(game.path)}</code>
                  {game.modifiedAt && <span>{game.modifiedAt}</span>}
                  {game.sizeBytes !== null && <span>{formatBytes(game.sizeBytes)}</span>}
                </div>
              </div>
              <div className="list-row-actions">
                {playable && (
                  <button type="button" className="btn btn-sea" disabled={active} onClick={() => props.onUse(game)}>
                    {active ? 'Vybráno' : 'Použít přímo'}
                  </button>
                )}
                <button type="button" className={`btn ${playable ? '' : 'btn-sea'}`} disabled={importing} onClick={() => props.onImport(game)}>
                  {importing ? 'Importuji…' : 'Importovat do launcheru'}
                </button>
                <button type="button" className="btn" onClick={() => props.onShow(game.path)}>Otevřít složku</button>
                <button type="button" className="btn" onClick={() => props.onCopyPath(game.path)}>Kopírovat cestu</button>
                {!hidden.includes(game.path) && (
                  <button type="button" className="btn" onClick={() => props.onHide(game.path)}>Skrýt</button>
                )}
              </div>
            </div>
          );
        })}
      </div>
      {hiddenCount > 0 && (
        <div className="inline-group" style={{ marginTop: '8px' }}>
          <button type="button" className="btn" onClick={() => setShowHidden((now) => !now)}>
            {showHidden ? 'Skryté nezobrazovat' : `Zobrazit skryté (${hiddenCount})`}
          </button>
          {showHidden && <button type="button" className="btn" onClick={props.onUnhideAll}>Už nic neskrývat</button>}
        </div>
      )}
    </section>
  );
}
