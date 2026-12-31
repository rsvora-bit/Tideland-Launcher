import { useTransferText } from '../utils/useTransfer';
import { useElapsedSeconds } from '../utils/useElapsedSeconds';
import { activeProfile } from '../utils/profiles';
import type {
  BrowserDetection,
  BuildStatusEvent,
  DownloadProgressEvent,
  LauncherConfig,
  BrowserProfile,
  ServerStatus,
} from '../types';
import { browserChoices, detectedBrowserName, opensPlainWindow } from '../utils/platform';

interface ActionDockProps {
  config: LauncherConfig;
  browsers: BrowserDetection;
  effectivePort: number;
  server: ServerStatus;
  /** The selected source exists and has its `dist/index.html`. */
  ready: boolean;
  launchTarget: string | null;
  updateAvailableBranch: string | null;
  buildRunning: boolean;
  buildStatus: BuildStatusEvent | null;
  downloadProgress: DownloadProgressEvent | null;
  launching: boolean;
  logsOpen: boolean;
  errorLogCount: number;
  totalLogCount: number;
  onToggleLogs: () => void;
  onSelectProfile: (profile: BrowserProfile) => void;
  onPlay: () => void;
  onInstall: () => void;
  onUpdateBranch: (branch: string) => void;
  onCancelBuild: () => void;
  onStopServer: () => void;
}

export function ActionDock({
  config,
  browsers,
  effectivePort,
  server,
  ready,
  launchTarget,
  updateAvailableBranch,
  buildRunning,
  buildStatus,
  downloadProgress,
  launching,
  logsOpen,
  errorLogCount,
  totalLogCount,
  onToggleLogs,
  onSelectProfile,
  onPlay,
  onInstall,
  onUpdateBranch,
  onCancelBuild,
  onStopServer,
}: ActionDockProps) {
  const elapsedSec = useElapsedSeconds(buildRunning, buildStatus?.startedAtMs);

  const transfer = useTransferText(downloadProgress);

  // The narrowest window has no room for the progress and the choice of the profile at once.
  const busy = buildRunning || (downloadProgress !== null && downloadProgress.phase !== 'done');
  const devMode = config.developerMode ?? false;

  const chosenBrowser = browserChoices(browsers).find(([id]) => id === config.browserChoice)?.[1];
  const systemProfileLabel =
    config.browserChoice === 'custom'
      ? 'Vlastní prohlížeč'
      : config.browserChoice === 'auto' || !chosenBrowser
        ? (detectedBrowserName(browsers) ?? 'Výchozí prohlížeč').replace(
            /^(Google|Microsoft) /,
            'Systémový '
          )
        : `Systémový ${chosenBrowser}`;

  const profile = activeProfile(config);
  // Arc and Safari open a normal window, so a separate profile would be a promise the browser does not keep.
  const noProfiles = opensPlainWindow(config.browserChoice, browsers);

  return (
    <footer className="action-dock">
      <div className="dock-left">
        {devMode && !busy && (
          <>
            <select
              className="select dock-profile"
              aria-label="Profil prohlížeče"
              title={noProfiles ? 'Vybraný prohlížeč neumí oddělené profily. Hra použije jeho běžný profil.' : 'Každý profil má vlastní savy'}
              disabled={noProfiles || server.running}
              value={noProfiles ? '' : (profile?.id ?? '')}
              onChange={(event) => {
                const next = config.browserProfiles?.find((item) => item.id === event.target.value);
                if (next) onSelectProfile(next);
              }}
            >
              {(noProfiles || !profile) && <option value="">Profil: {systemProfileLabel}</option>}
              {(config.browserProfiles ?? []).map((item) => (
                <option key={item.id} value={item.id}>
                  Profil: {item.id === 'system' ? systemProfileLabel : item.id === 'isolated' ? 'Oddělený profil' : item.name}
                </option>
              ))}
            </select>
            <span className="badge badge-sea" title="Lokální port pro localStorage savy">
              127.0.0.1:{effectivePort}
            </span>
          </>
        )}

        {buildRunning && (
          <div className="inline-group">
            <div className="progress-track" aria-label="Průběh přípravy hry">
              <div
                className={`progress-fill ${
                  buildStatus?.step && buildStatus?.totalSteps ? '' : 'progress-indeterminate'
                }`}
                style={
                  buildStatus?.step && buildStatus?.totalSteps
                    ? {
                        width: `${Math.round(
                          (buildStatus.step / buildStatus.totalSteps) * 100
                        )}%`,
                      }
                    : undefined
                }
              />
            </div>
            <span className="field-hint dock-status">
              {buildStatus?.message ?? 'Připravuji hru…'}
              {buildStatus?.startedAtMs ? ` (${elapsedSec} s` : ''}
              {buildStatus?.startedAtMs && buildStatus?.estimatedTotalSec
                ? elapsedSec > buildStatus.estimatedTotalSec
                  ? ' · dokončuji…)'
                  : ` / ~${buildStatus.estimatedTotalSec} s)`
                : buildStatus?.startedAtMs
                  ? ')'
                  : ''}
              {buildStatus?.percent != null ? ` · ${buildStatus.percent} %` : ''}
            </span>
          </div>
        )}

        {!buildRunning && server.running && (
          <span className={`badge ${server.browserRunning ? 'badge-sea' : ''}`}>
            {server.browserRunning ? 'Hra běží' : 'Běží jen server'}
          </span>
        )}

        {!buildRunning && downloadProgress && downloadProgress.phase !== 'done' && (
          <div className="inline-group">
            <div className="progress-track" aria-label="Průběh stahování">
              <div
                className={`progress-fill ${
                  downloadProgress.percent === null ? 'progress-indeterminate' : ''
                }`}
                style={
                  downloadProgress.percent !== null
                    ? { width: `${downloadProgress.percent}%` }
                    : undefined
                }
              />
            </div>
            <span className="field-hint dock-status">
              {downloadProgress.phase === 'extracting' ? (
                `Rozbaluji ${downloadProgress.tagName}…`
              ) : (
                <>
                  Stahuji {downloadProgress.tagName} · <span className="dock-speed">{transfer}</span>
                </>
              )}
            </span>
          </div>
        )}
      </div>

      <div className="dock-right">
        {ready && !busy && launchTarget && (
          <span className="field-hint dock-target" title={`Spustí se: ${launchTarget}`}>
            {launchTarget}
          </span>
        )}
        {(devMode || errorLogCount > 0) && (
          <button
            type="button"
            className={`btn ${logsOpen ? 'btn-sea' : ''}`}
            onClick={onToggleLogs}
          >
            <span>Logy ({totalLogCount})</span>
            {errorLogCount > 0 && <span className="badge badge-error">{errorLogCount}</span>}
          </button>
        )}

        {buildRunning ? (
          <button type="button" className="btn-play is-stop" onClick={onCancelBuild}>
            ZRUŠIT
          </button>
        ) : server.running ? (
          <>
            <button type="button" className="btn" disabled={!ready || launching} onClick={onPlay}>
              Otevřít hru
            </button>
            <button type="button" className="btn-play is-stop" onClick={onStopServer}>
              VYPNOUT
            </button>
          </>
        ) : !ready ? (
          <>
            <button
              type="button"
              className="btn btn-sea"
              disabled={Boolean(downloadProgress)}
              onClick={onInstall}
              title="Otevřít knihovnu a vybrat nebo stáhnout hru"
            >
              Vybrat / stáhnout hru
            </button>
            <button type="button" className="btn-play" disabled title="Nejdřív stáhni nebo vyber nainstalovanou hru">
              HRÁT
            </button>
          </>
        ) : updateAvailableBranch ? (
          <>
            <button type="button" className="btn" disabled={launching} onClick={onPlay}>
              Hrát bez aktualizace
            </button>
            <button
              type="button"
              className="btn-play"
              onClick={() => onUpdateBranch(updateAvailableBranch)}
            >
              AKTUALIZOVAT
            </button>
          </>
        ) : (
          <button
            type="button"
            className="btn-play"
            disabled={launching}
            onClick={onPlay}
          >
            {launching ? 'SPOUŠTÍM…' : 'HRÁT'}
          </button>
        )}
      </div>
    </footer>
  );
}
