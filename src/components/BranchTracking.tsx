import type { LauncherConfig, RemoteBranchInfo } from '../types';

interface BranchTrackingProps {
  config: LauncherConfig;
  remoteBranches: readonly RemoteBranchInfo[];
  disabled: boolean;
  onChange: (patch: Partial<LauncherConfig>) => void;
}

type Mode = 'off' | 'notify' | 'auto';

/** Chooses for each branch whether its updates are only announced or also fetched. */
export function BranchTracking({ config, remoteBranches, disabled, onChange }: BranchTrackingProps) {
  const tracked = config.trackedBranches;
  const auto = config.autoDownloadBranches ?? [];
  // A tracked branch that was deleted on GitHub stays in the list, so that it can be switched off.
  const names = [...new Set([...remoteBranches.map((branch) => branch.name), ...tracked])];

  const set = (name: string, mode: Mode) => {
    const others = tracked.filter((item) => item !== name);
    const nextTracked = mode === 'off' ? others : [...others, name];
    onChange({
      trackedBranches: nextTracked.length > 0 ? nextTracked : ['main'],
      autoDownloadBranches: [...auto.filter((item) => item !== name), ...(mode === 'auto' ? [name] : [])],
    });
  };

  return (
    <div className="field-row" style={{ marginBottom: '14px' }}>
      <span className="field-label">Sledované větve</span>
      <span className="field-hint">
        Automatické stažení začne po spuštění launcheru, trvá několik minut a potřebuje Git a Node.js.
      </span>
      <div className="item-list">
        {names.map((name) => {
          const mode: Mode = auto.includes(name) && tracked.includes(name) ? 'auto' : tracked.includes(name) ? 'notify' : 'off';
          return (
            <div key={name} className="list-row" style={{ padding: '8px 10px' }}>
              <div className="list-row-main list-row-title">
                <span>{name}</span>
                {remoteBranches.length > 0 && !remoteBranches.some((branch) => branch.name === name) && (
                  <span className="badge badge-warn">Na GitHubu už není</span>
                )}
              </div>
              <select
                className="select"
                style={{ width: 'auto' }}
                aria-label={`Sledování větve ${name}`}
                disabled={disabled}
                value={mode}
                onChange={(event) => set(name, event.target.value as Mode)}
              >
                <option value="off">Nesledovat</option>
                <option value="notify">Jen upozornit</option>
                <option value="auto">Stahovat automaticky</option>
              </select>
            </div>
          );
        })}
      </div>
    </div>
  );
}
