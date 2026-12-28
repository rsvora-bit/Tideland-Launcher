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

interface ActionDockProps {
  config: LauncherConfig;
  browsers: BrowserDetection;
  effectivePort: number;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  activeVersionExists: boolean;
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
  onBuildDev: () => void;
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
  onBuildDev,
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

  const devBlockedByFriendMode = config.activeSource === 'dev' && config.friendMode;
  const needsDevBuild =
    !config.friendMode &&
    config.activeSource === 'dev' &&
    devStatus.valid &&
    !devStatus.distReady;

  const playDisabledReason = devBlockedByFriendMode
    ? 'V režimu pro kamaráda nelze spouštět lokální dev repozitář. Vyberte nainstalovanou verzi.'
    : config.activeSource === 'dev'
      ? !devStatus.configured
        ? 'Nejprve vyberte složku dev repozitáře Tideland v Nastavení nebo na Hlavní obrazovce.'
        : !devStatus.valid
          ? devStatus.validationError ?? 'Vybraná složka dev repozitáře není platná.'
          : null
      : !activeVersionExists
        ? 'Vybraná verze hry v knihovně chybí. Vyberte jiný kanál.'
        : null;

  const systemProfileLabel =
    config.browserChoice === 'chrome'
      ? 'Systémový Chrome'
      : config.browserChoice === 'edge'
        ? 'Systémový Edge'
        : config.browserChoice === 'custom'
          ? 'Vlastní prohlížeč'
          : browsers.chromePath
            ? 'Systémový Chrome'
            : browsers.edgePath
              ? 'Systémový Edge'
              : 'Výchozí prohlížeč';

  const nextProfile: ProfileMode =
    config.profileMode === 'system' ? 'isolated' : 'system';

  return (
    <footer className="action-dock">
      <div className="dock-left">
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

        {!config.friendMode && config.benchmarkUnboundedFps && (
          <span className="badge badge-warn" title="Benchmark režim: --disable-frame-rate-limit">
            FPS bez limitu
          </span>
        )}

        {!config.friendMode && config.benchmarkDisableVsync && (
          <span className="badge badge-warn" title="Benchmark režim: --disable-gpu-vsync">
            VSync vypnut
          </span>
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
                ? ` / ~${buildStatus.estimatedTotalSec} s)`
                : buildStatus?.startedAtMs
                  ? ')'
                  : ''}
            </span>
          </div>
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
                    downloadProgress.percent !== null ? ` (${downloadProgress.percent} %)` : ''
                  }`}
            </span>
          </div>
        )}
      </div>

      <div className="dock-right">
        <button
          type="button"
          className={`btn ${logsOpen ? 'btn-sea' : ''}`}
          onClick={onToggleLogs}
        >
          <span>Logy ({totalLogCount})</span>
          {errorLogCount > 0 && <span className="badge badge-error">{errorLogCount}</span>}
        </button>

        {server.running && (
          <button type="button" className="btn btn-danger" onClick={onStopServer}>
            Zastavit server
          </button>
        )}

        {buildRunning ? (
          <button type="button" className="btn-play is-stop" onClick={onCancelBuild}>
            Zrušit build
          </button>
        ) : needsDevBuild ? (
          <button type="button" className="btn-play" onClick={onBuildDev}>
            SESTAVIT
          </button>
        ) : (
          <button
            type="button"
            className="btn-play"
            disabled={launching || playDisabledReason !== null}
            title={
              playDisabledReason ??
              'Spustit lokální server a otevřít hru v prohlížeči (--app)'
            }
            onClick={onPlay}
          >
            {launching ? 'SPOUŠTÍM…' : 'HRÁT'}
          </button>
        )}
      </div>
    </footer>
  );
}
