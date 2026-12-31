import { useEffect, useState } from 'react';
import { launcherApi } from '../api/launcher';
import type { BranchCommitSummary, GithubReleaseInfo, InstalledVersion } from '../types';
import { releasesSincePlayed } from '../utils/sinceLastPlayed';

interface SinceLastPlayedProps {
  selected: InstalledVersion | null;
  versions: readonly InstalledVersion[];
  releases: readonly GithubReleaseInfo[];
  onOpenReleaseUrl: (url: string) => void;
}

/** Only what came to the selected game since the last time it was played. Without a difference it shows nothing. */
export function SinceLastPlayed({ selected, versions, releases, onOpenReleaseUrl }: SinceLastPlayedProps) {
  const [commits, setCommits] = useState<BranchCommitSummary[]>([]);
  const [all, setAll] = useState(false);
  const branchId = selected?.branch ? selected.id : null;
  const key = `${selected?.commitSha}:${selected?.lastPlayedAt}`;

  useEffect(() => {
    let cancelled = false;
    setCommits([]);
    if (!branchId) return;
    launcherApi.changesSincePlayed(branchId).then(
      (list) => { if (!cancelled) setCommits(list); },
      () => { /* without the internal clone there is nothing to compare */ }
    );
    return () => { cancelled = true; };
  }, [branchId, key]);

  const news = releasesSincePlayed(selected, versions, releases);
  if (commits.length === 0 && news.length === 0) return null;
  return (
    <section className="glass-card">
      <h2 className="card-title" style={{ marginBottom: '8px' }}>Co je nového od posledního hraní</h2>
      {news.map((release) => (
        <div key={release.tagName} className="inline-group" style={{ marginBottom: '6px' }}>
          <span className="badge badge-sea">{release.tagName}</span>
          <button type="button" className="inline-link" onClick={() => onOpenReleaseUrl(release.htmlUrl)}>{release.name}</button>
        </div>
      ))}
      {(all ? commits : commits.slice(0, 5)).map((commit) => (
        <div key={commit.shortSha} className="field-hint" style={{ marginBottom: '4px' }}>
          <code className="inline-code-chip">{commit.shortSha}</code> {commit.message}
        </div>
      ))}
      {commits.length > 5 && (
        <button type="button" className="btn" onClick={() => setAll((now) => !now)}>
          {all ? 'Zobrazit méně' : `Zobrazit všechny (${commits.length})`}
        </button>
      )}
    </section>
  );
}
