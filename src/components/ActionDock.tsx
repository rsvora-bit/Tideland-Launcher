import { useEffect, useState } from 'react';
import type {
  BrowserDetection,
  BuildStatusEvent,
  DevRepoStatus,
  DownloadProgressEvent,
  LauncherConfig,
  ProfileMode,
  ServerStatus,
} from '../types';
import { browserChoices, detectedBrowserName } from '../utils/platform';

interface ActionDockProps {
  config: LauncherConfig;
  browsers: BrowserDetection;
  effectivePort: number;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  activeVersionExists: boolean;
  updateAvailableBranch: string | null;
  buildRunning: boolean;
  buildStatus: BuildStatusEvent | null;
  downloadProgress: DownloadProgressEvent | null;
  launching: boolean;
  logsOpen: boolean;
  errorLogCount: number;
  totalLogCount: number;
  onToggleLogs: () => void;
  onSwitchProfileMode: (mode: ProfileMode) => void;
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
  devStatus,
  activeVersionExists,
  updateAvailableBranch,
  buildRunning,
  buildStatus,
  downloadProgress,
  launching,
  logsOpen,
  errorLogCount,
  totalLogCount,
  onToggleLogs,
  onSwitchProfileMode,
  onPlay,
  onInstall,
  onUpdateBranch,
  onCancelBuild,
  onStopServer,
}: ActionDockProps) {
  const [elapsedSec, setElapsedSec] = useState(0);

  useEffect(() => {
    if (!buildRunning || !buildStatus?.startedAtMs) {
      setElapsedSec(0);
      return;
    }
    const update = () => {
      setElapsedSec(Math.max(0, Math.floor((Date.now() - buildStatus.startedAtMs!) / 1000)));
    };
    update();
    const timer = window.setInterval(update, 1000);
    return () => window.clearInterval(timer);
  }, [buildRunning, buildStatus?.startedAtMs]);

  const devMode = config.developerMode ?? false;
  const isReady =
    config.activeSource === 'dev'
      ? devMode && !config.friendMode && devStatus.valid && devStatus.distReady
      : activeVersionExists;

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

  const nextProfile: ProfileMode =
    config.profileMode === 'system' ? 'isolated' : 'system';

  return (
    <footer className="action-dock">
      <div className="dock-left">
        {devMode && (
          <>
            <button
              type="button"
              className="btn"
              title="Přepnout režim profilu prohlížeče"
              onClick={() => onSwitchProfileMode(nextProfile)}
            >
              <span>Profil:</span>
              <strong style={{ color: 'var(--sea)' }}>
                {config.profileMode === 'system' ? systemProfileLabel : 'Oddělený profil'}
              </strong>
            </button>
            <span className="badge badge-sea" title="Lokální port pro localStorage savy">
              127.0.0.1:{effectivePort}
            </span>
          </>
        )}

        {buildRunning && (
          <div className="inline-group">
            <div className="progress-track" aria-label="Průběh sestavení">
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
            <span className="field-hint">
              {buildStatus?.message ?? 'Sestavuji build…'}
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
            <span className="field-hint">
              {downloadProgress.phase === 'extracting'
                ? `Rozbaluji ${downloadProgress.tagName}…`
                : `Stahuji ${downloadProgress.tagName}${
                    downloadProgress.percent !== null ? ` — ${downloadProgress.percent} %` : ''
                  }${
                    downloadProgress.totalBytes
                      ? ` (${(downloadProgress.downloadedBytes / (1024 * 1024)).toFixed(1)} / ${(
                          downloadProgress.totalBytes /
                          (1024 * 1024)
                        ).toFixed(1)} MB)`
                      : ''
                  }${
                    downloadProgress.speedBytesPerSec
                      ? ` · ${(downloadProgress.speedBytesPerSec / (1024 * 1024)).toFixed(1)} MB/s`
                      : ''
                  }${
                    downloadProgress.etaSeconds != null
                      ? ` · ~${downloadProgress.etaSeconds} s`
                      : ''
                  }`}
            </span>
          </div>
        )}
      </div>

      <div className="dock-right">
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
            <button type="button" className="btn" onClick={onPlay}>
              Otevřít hru
            </button>
            <button type="button" className="btn-play is-stop" onClick={onStopServer}>
              VYPNOUT
            </button>
          </>
        ) : !isReady ? (
          <button
            type="button"
            className="btn-play"
            disabled={Boolean(downloadProgress)}
            onClick={onInstall}
            title="Otevřít knihovnu a vybrat nebo stáhnout hru"
          >
            Vybrat / stáhnout hru
          </button>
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
