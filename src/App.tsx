import { hasPlayableSelection, launchTargetLabel } from './utils/gameSelection';
import { explainUpdaterError } from './utils/installerHelp';
import { SpeedMeter, formatTransfer } from './utils/transfer';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
import { formatBytes, launcherApi, normalizeAppError } from './api/launcher';
import { ActionDock } from './components/ActionDock';
import { BackupsView } from './components/BackupsView';
import { BenchmarksView } from './components/BenchmarksView';
import { BranchCleanupModal } from './components/BranchCleanupModal';
import { ConfirmModal } from './components/ConfirmModal';
import { FirstRunWizard } from './components/FirstRunWizard';
import { HomeView } from './components/HomeView';
import { LogDrawer } from './components/LogDrawer';
import { SettingsView } from './components/SettingsView';
import { Sidebar } from './components/Sidebar';
import { StorageView } from './components/StorageView';
import { VersionsView } from './components/VersionsView';
import { CURRENT_TERMS_VERSION } from './types';
import type { FoundGamesProps } from './components/FoundGames';
import { withProfile } from './utils/profiles';
import { lastBackupText, playedSinceBackup, switchRisk } from './utils/saveGuard';
import {
  DOWNLOAD_HISTORY_KEY,
  finishRecord,
  readHistory,
  startRecord,
  type DownloadRecord,
} from './utils/downloadHistory';
import { isMac } from './utils/platform';
import {
  CACHED_LAUNCHER_UPDATE_KEY,
  LAST_LAUNCHER_CHECK_KEY,
  isNewerLauncherVersion,
  readCachedLauncherUpdate,
  shouldCheckLauncherUpdate,
} from './utils/launcherUpdateCache';
import type {
  BuildStatusEvent,
  DownloadProgressEvent,
  GithubReleaseInfo,
  InstalledVersion,
  LauncherUpdateInfo,
  LauncherConfig,
  LauncherSnapshot,
  LogEntry,
  BrowserProfile,
  FinderReport,
  FoundGame,
  SaveBackupEntry,
  SavedBenchmarkRun,
  TabId,
  UpdateCheckResult,
} from './types';

const DEFAULT_CONFIG: LauncherConfig = {
  port: 4173,
  activeSource: 'dev',
  devRepoPath: null,
  browserChoice: 'auto',
  customBrowserPath: null,
  profileMode: 'system',
  benchmarkUnboundedFps: false,
  benchmarkDisableVsync: false,
  benchmarkWindowSize: 'default',
  autoStopServerOnExit: true,
  trackedBranches: ['main'],
  autoTrackLatestDev: true,
  perChannelPort: false,
  friendMode: false,
  minimizeToTrayOnClose: false,
  notifyOnBuildComplete: true,
  developerMode: false,
};

type PendingConfirm =
  | { kind: 'version'; item: InstalledVersion }
  | { kind: 'uninstall'; item: InstalledVersion }
  | { kind: 'backup'; item: SaveBackupEntry }
  | { kind: 'cleanupUnpinned'; count: number };

export function App() {
  const [activeTab, setActiveTab] = useState<TabId>('home');
  const [snapshot, setSnapshot] = useState<LauncherSnapshot | null>(null);
  const configRef = useRef<LauncherConfig | null>(null);
  useEffect(() => {
    configRef.current = snapshot?.config ?? null;
  }, [snapshot?.config]);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);

  const [banner, setBanner] = useState<{ kind: 'error' | 'success' | 'warn'; text: string } | null>(
    null
  );
  const [storedLauncherUpdate, setLauncherUpdate] = useState<import('./types').LauncherUpdateInfo | null>(null);
  const [launcherUpdateDismissed, setLauncherUpdateDismissed] = useState(false);
  const [updaterBusy, setUpdaterBusy] = useState(false);
  const [updaterInstallSupported, setUpdaterInstallSupported] = useState(true);
  const [updaterProgress, setUpdaterProgress] = useState<string | null>(null);
  const [updaterError, setUpdaterError] = useState<string | null>(null);
  const [oldBuilds, setOldBuilds] = useState<InstalledVersion[]>([]);
  const [cleaningBuilds, setCleaningBuilds] = useState(false);
  const [backdropUrl, setBackdropUrl] = useState<string | null>(null);

  const [logsOpen, setLogsOpen] = useState(false);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [buildRunning, setBuildRunning] = useState(false);
  const [buildStatus, setBuildStatus] = useState<BuildStatusEvent | null>(null);
  const [launching, setLaunching] = useState(false);
  const [importingZip, setImportingZip] = useState(false);

  const [updates, setUpdates] = useState<UpdateCheckResult | null>(null);
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [downloadProgress, setDownloadProgress] = useState<DownloadProgressEvent | null>(null);
  const [benchmarks, setBenchmarks] = useState<SavedBenchmarkRun[]>([]);

  const [pendingConfirm, setPendingConfirm] = useState<PendingConfirm | null>(null);
  const [suppressBackupReminder, setSuppressBackupReminder] = useState(false);
  const [wizardManualOpen, setWizardManualOpen] = useState(false);
  const [backupReminder, setBackupReminder] = useState<{
    title: string;
    message: string;
    /** What goes on after the reminder: a change of the selection or an update of a branch. */
    patch?: Partial<LauncherConfig>;
    branch?: string;
  } | null>(null);
  const [importingBackup, setImportingBackup] = useState(false);
  const [confirmBusy, setConfirmBusy] = useState(false);

  const [foundReport, setFoundReport] = useState<FinderReport | null>(null);
  const [searchingGames, setSearchingGames] = useState(false);
  const [importingFound, setImportingFound] = useState(false);
  const [downloads, setDownloads] = useState<DownloadRecord[]>(() => {
    try {
      return readHistory(window.localStorage.getItem(DOWNLOAD_HISTORY_KEY));
    } catch {
      return [];
    }
  });
  useEffect(() => {
    try { window.localStorage.setItem(DOWNLOAD_HISTORY_KEY, JSON.stringify(downloads)); } catch { /* storage may be disabled */ }
  }, [downloads]);

  const snapshotSeqRef = useRef(0);
  const autoSearchRanRef = useRef(false);
  const autoDownloadedRef = useRef(new Set<string>());
  const lastBackdropKeyRef = useRef<string | null>(null);
  const initialUpdateCheckRanRef = useRef(false);
  const platformRef = useRef<LauncherSnapshot['browsers'] | null>(null);

  const refreshBackdrop = useCallback(async (key: string) => {
    if (lastBackdropKeyRef.current === key) return;
    lastBackdropKeyRef.current = key;
    try {
      const url = await launcherApi.getHeroBackdrop();
      setBackdropUrl(url);
    } catch {
      setBackdropUrl(null);
    }
  }, []);

  const launcherUpdate =
    storedLauncherUpdate &&
    isNewerLauncherVersion(storedLauncherUpdate.latestTag, snapshot?.launcherVersion)
      ? storedLauncherUpdate
      : null;

  const loadSnapshot = useCallback(
    async (opts?: { silent?: boolean }) => {
      const silent = opts?.silent ?? false;
      const seq = ++snapshotSeqRef.current;
      if (!silent) {
        setLoading(true);
        setLoadError(null);
      }
      try {
        const [snap, initialLogs, benchList] = await Promise.all([
          launcherApi.getSnapshot(),
          launcherApi.getLogs(),
          launcherApi.listBenchmarks().catch(() => [] as SavedBenchmarkRun[]),
        ]);
        // The backend hands the warning out once, so it must not get lost with an outdated answer.
        if (snap.configWarning) {
          setBanner({ kind: 'warn', text: snap.configWarning });
        }
        // A newer request is on its way; this answer may be older than what is shown.
        if (seq !== snapshotSeqRef.current) return;
        setSnapshot(snap);
        platformRef.current = snap.browsers;
        setBuildRunning(snap.buildRunning);
        setLogs(initialLogs);
        setBenchmarks(benchList);
        if (snap.lastUpdates) {
          setUpdates(snap.lastUpdates);
        }
        const backdropKey = `${snap.config.activeSource}::${snap.config.devRepoPath ?? ''}::${snap.devStatus.distModifiedAt ?? ''}`;
        await refreshBackdrop(backdropKey);
      } catch (err) {
        if (seq !== snapshotSeqRef.current) return;
        const parsed = normalizeAppError(err);
        if (silent) {
          setBanner({ kind: 'error', text: parsed.message });
        } else {
          setLoadError(parsed.message);
        }
      } finally {
        if (!silent) {
          setLoading(false);
        }
      }
    },
    [refreshBackdrop]
  );

  /** Asks before the very first cleanup of old builds; returns nothing once it was answered. */
  const askAboutOldBuilds = useCallback(async () => {
    try {
      setOldBuilds(await launcherApi.previewBranchCleanup());
    } catch {
      setOldBuilds([]);
    }
  }, []);

  const handleCheckUpdates = useCallback(async (force: boolean) => {
    setCheckingUpdates(true);
    try {
      const res = await launcherApi.checkUpdates(force, false);
      setUpdates(res);
      const config = configRef.current;
      const next = res.branchUpdates.find(
        (item) =>
          item.updateAvailable &&
          config?.developerMode &&
          !config.friendMode &&
          config.autoDownloadBranches?.includes(item.branch) &&
          !autoDownloadedRef.current.has(item.branch)
      );
      if (next && !force) {
        // Once per start of the launcher, so that a failing branch does not repeat for ever.
        autoDownloadedRef.current.add(next.branch);
        setDownloads((list) => startRecord(list, 'branch', next.branch, Date.now()));
        try {
          await launcherApi.buildBranchSnapshot(next.branch);
        } catch (err) {
          const reason = normalizeAppError(err).message;
          setDownloads((list) => finishRecord(list, 'branch', 'failed', reason, Date.now()));
          throw err;
        }
      }
      if (force) {
        const pendingBranches = res.branchUpdates.filter((b) => b.updateAvailable);
        if (res.gitError && pendingBranches.length === 0) {
          setBanner({ kind: 'error', text: res.gitError });
        } else if (res.releasesError && res.releases.length === 0) {
          setBanner({ kind: 'warn', text: res.releasesError });
        } else if (pendingBranches.length > 0) {
          const names = pendingBranches.map((b) => b.branch).join(', ');
          const installedAhead = pendingBranches
            .filter((b) => !b.notInstalledYet)
            .reduce((sum, b) => sum + (b.commitsAhead ?? b.newCommits.length), 0);
          const hasUninstalled = pendingBranches.some((b) => b.notInstalledYet);
          const suffix =
            installedAhead > 0
              ? ` (+${installedAhead} commitů)`
              : hasUninstalled
                ? ' (zatím nestaženo)'
                : '';
          setBanner({
            kind: 'warn',
            text: `Dostupná aktualizace pro ${names}${suffix}`,
          });
        } else {
          setBanner({
            kind: 'success',
            text: `Vše je aktuální (${res.checkedAt})`,
          });
        }
      }
    } catch (err) {
      const parsed = normalizeAppError(err);
      setBanner({ kind: 'error', text: parsed.message });
    } finally {
      setCheckingUpdates(false);
    }
  }, []);

  const handleCheckSignedUpdate = useCallback(async (force = false) => {
    let lastCheck: string | null = null;
    try { lastCheck = window.localStorage.getItem(LAST_LAUNCHER_CHECK_KEY); } catch { /* storage may be disabled */ }
    if (!force && !shouldCheckLauncherUpdate(lastCheck)) return;
    try {
      const installSupported = await launcherApi.canUpdateLauncher();
      setUpdaterInstallSupported(installSupported);
      const update = await launcherApi.checkSignedLauncherUpdate();
      try { window.localStorage.setItem(LAST_LAUNCHER_CHECK_KEY, String(Date.now())); } catch { /* storage may be disabled */ }
      if (update) {
        setLauncherUpdate(update);
        if (force) setLauncherUpdateDismissed(false);
        try { window.localStorage.setItem(CACHED_LAUNCHER_UPDATE_KEY, JSON.stringify(update)); } catch { /* storage may be disabled */ }
      } else {
        setLauncherUpdate(null);
        try { window.localStorage.removeItem(CACHED_LAUNCHER_UPDATE_KEY); } catch { /* storage may be disabled */ }
      }
      setUpdaterError(update && !installSupported
        ? (isMac(platformRef.current ?? undefined)
          ? 'Přesuňte aplikaci do složky Aplikace a spusťte ji odtud. Aktualizaci nelze nainstalovat z DMG ani dočasného umístění.'
          : 'Tato instalace Windows vyžaduje ruční stažení odpovídajícího instalátoru. Použijte odkaz na stránku vydání.')
        : null);
    } catch (error) {
      try { window.localStorage.removeItem(LAST_LAUNCHER_CHECK_KEY); } catch { /* storage may be disabled */ }
      setUpdaterError(`Kontrola aktualizace launcheru selhala. ${explainUpdaterError(error, isMac(platformRef.current ?? undefined))}`);
    }
  }, []);

  const handleInstallLauncherUpdate = useCallback(async () => {
    if (buildRunning) {
      setUpdaterError('Aktualizaci launcheru nelze spustit během sestavování hry. Zkuste to po dokončení.');
      return;
    }
    setUpdaterBusy(true);
    setUpdaterError(null);
    setUpdaterProgress('Připravuji podepsanou aktualizaci…');
    try {
      const meter = new SpeedMeter();
      let shownAt = 0;
      const unlisten = await launcherApi.onLauncherUpdateProgress((progress) => {
        const now = performance.now();
        if (progress.finished) {
          setUpdaterProgress('Instalace připravena…');
          return;
        }
        meter.add(progress.downloadedBytes, now);
        // Every chunk reports; the text changes four times a second at most.
        if (now - shownAt < 250 && progress.downloadedBytes !== progress.totalBytes) return;
        shownAt = now;
        setUpdaterProgress(`Stahuji aktualizaci · ${formatTransfer(progress.downloadedBytes, progress.totalBytes, meter.speed(now))}`);
      });
      try {
        await launcherApi.installSignedLauncherUpdate();
      } finally {
        unlisten();
      }
    } catch (error) {
      setUpdaterError(`Aktualizaci se nepodařilo nainstalovat. ${explainUpdaterError(error, isMac(platformRef.current ?? undefined))}`);
      setUpdaterProgress(null);
    } finally {
      setUpdaterBusy(false);
    }
  }, [buildRunning]);

  useEffect(() => {
    void loadSnapshot({ silent: false }).then(() => {
      if (!initialUpdateCheckRanRef.current) {
        initialUpdateCheckRanRef.current = true;
        let lastLauncherCheck: string | null = null;
        let cachedLauncherUpdate: LauncherUpdateInfo | null = null;
        try {
          lastLauncherCheck = window.localStorage.getItem(LAST_LAUNCHER_CHECK_KEY);
          cachedLauncherUpdate = readCachedLauncherUpdate(window.localStorage.getItem(CACHED_LAUNCHER_UPDATE_KEY));
        } catch { /* storage can be disabled */ }
        if (cachedLauncherUpdate) {
          setLauncherUpdate(cachedLauncherUpdate);
        }
        void handleCheckUpdates(false);
        void handleCheckSignedUpdate(shouldCheckLauncherUpdate(lastLauncherCheck));
      }
    });
  }, [loadSnapshot, handleCheckUpdates, handleCheckSignedUpdate]);

  useEffect(() => {
    const unlisteners: Array<() => void> = [];
    let cancelled = false;

    const setup = async () => {
      const uLog = await launcherApi.onLog((entry) => {
        setLogs((prev) => [...prev.slice(-499), entry]);
      });
      if (cancelled) {
        uLog();
        return;
      }
      unlisteners.push(uLog);

      const uBuild = await launcherApi.onBuildStatus((ev) => {
        setBuildRunning(ev.running);
        if (ev.running) {
          setBuildStatus(ev);
        } else {
          setBuildStatus(null);
          setDownloads((list) =>
            finishRecord(list, 'branch', ev.success ? 'done' : ev.cancelled ? 'cancelled' : 'failed', ev.success ? null : ev.message, Date.now())
          );
          if (ev.success && ev.installedVersionId) {
            const autoAct = configRef.current?.autoActivateUpdatedBuild ?? true;
            setBanner({
              kind: 'success',
              text: autoAct
                ? `Aktualizováno na ${ev.installedVersionName ?? ev.installedVersionId} — připraveno ke hře`
                : `Sestaveno: ${ev.installedVersionName ?? ev.installedVersionId}`,
            });
          } else {
            setBanner({
              kind: ev.success ? 'success' : ev.cancelled ? 'warn' : 'error',
              text: ev.message,
            });
          }
          void loadSnapshot({ silent: true });
          if (ev.success) {
            void askAboutOldBuilds();
            void handleCheckUpdates(false);
          }
        }
      });
      if (cancelled) {
        uBuild();
        return;
      }
      unlisteners.push(uBuild);

      const uDl = await launcherApi.onDownloadProgress((ev) => {
        setDownloadProgress(ev.phase === 'done' ? null : ev);
      });
      if (cancelled) {
        uDl();
        return;
      }
      unlisteners.push(uDl);
    };

    void setup();
    return () => {
      cancelled = true;
      for (const u of unlisteners) u();
    };
  }, [loadSnapshot, handleCheckUpdates]);

  const mac = isMac(snapshot?.browsers);
  const selectionReady = hasPlayableSelection(snapshot?.config, snapshot?.devStatus, snapshot?.versions ?? [], snapshot?.externalReady);

  const handleCheckEverything = useCallback(() => {
    void handleCheckUpdates(true);
    void handleCheckSignedUpdate(true);
  }, [handleCheckUpdates, handleCheckSignedUpdate]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || (mac && e.metaKey);
      const tag = (e.target as HTMLElement | null)?.tagName ?? '';
      const inInput = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
      if (mod && e.key.toLowerCase() === 'l') {
        e.preventDefault();
        setLogsOpen((o) => !o);
      } else if (e.key === 'F5' && !inInput) {
        e.preventDefault();
        if (!checkingUpdates) {
          handleCheckEverything();
        }
      } else if (mod && e.key.toLowerCase() === 'enter' && !inInput) {
        e.preventDefault();
        if (!buildRunning && !launching && selectionReady) {
          void handlePlay();
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [buildRunning, checkingUpdates, handleCheckEverything, launching, mac, selectionReady]);

  // A build can be deleted or finished outside the launcher; look again when its window gets the focus.
  useEffect(() => {
    const onFocus = () => void loadSnapshot({ silent: true });
    window.addEventListener('focus', onFocus);
    return () => window.removeEventListener('focus', onFocus);
  }, [loadSnapshot]);

  const showError = (err: unknown) => {
    const parsed = normalizeAppError(err);
    setBanner({
      kind: 'error',
      text: parsed.message,
    });
  };

  const handleSaveConfig = async (next: LauncherConfig) => {
    try {
      const saved = await launcherApi.updateConfig(next);
      setSnapshot((prev) => (prev ? { ...prev, config: saved } : prev));
      if (activeTab === 'benchmarks' && (saved.friendMode || !(saved.developerMode ?? false))) {
        setActiveTab('home');
      }
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: 'Nastavení bylo uloženo.' });
    } catch (err) {
      showError(err);
    }
  };

  const handleSelectSource = async (source: string, extra?: Partial<LauncherConfig>) => {
    if (!snapshot) return;
    const { config: current, versions, devStatus: dev, backups } = snapshot;
    if (source === current.activeSource && !extra) return;
    const patch = { ...extra, activeSource: source };
    const risk = switchRisk(current.activeSource, source, versions, dev);
    if (risk && (current.autoBackupReminderOnSwitch ?? true)) {
      setBackupReminder({
        title: 'Zálohovat savy před přepnutím?',
        message: `${risk} Ulož si ve hře pozici do souboru .json a naimportuj ji sem. ${lastBackupText(backups)}`,
        patch,
      });
      return;
    }
    await handleSaveConfig({ ...current, ...patch });
  };

  /** The update of the game that is being played. Its saves deserve a backup when none was made since. */
  const handleUpdateBranch = (branch: string) => {
    const played = snapshot?.versions.find((version) => `version:${version.id}` === snapshot.config.activeSource);
    if (snapshot && (snapshot.config.autoBackupReminderOnSwitch ?? true) && playedSinceBackup(played, snapshot.backups)) {
      setBackupReminder({
        title: 'Zálohovat savy před aktualizací?',
        message: `Od poslední zálohy jsi hrál. Ulož si ve hře pozici do souboru .json a naimportuj ji sem. ${lastBackupText(snapshot.backups)}`,
        branch,
      });
      return;
    }
    void handleBuildBranch(branch);
  };

  const handleRetryDownload = (record: DownloadRecord) => {
    if (record.kind === 'branch') {
      void handleBuildBranch(record.target);
      return;
    }
    const release = updates?.releases.find((item) => item.tagName === record.target);
    if (release?.zipAsset) void handleDownloadRelease(release);
    else setBanner({ kind: 'warn', text: `Vydání ${record.target} teď není v seznamu. Zkontroluj aktualizace a zkus to znovu.` });
  };

  const handleFindGames = async () => {
    setSearchingGames(true);
    try {
      setFoundReport(await launcherApi.findGames());
    } catch (err) {
      showError(err);
    } finally {
      setSearchingGames(false);
    }
  };

  const handleAddScanFolder = async () => {
    if (!snapshot) return;
    try {
      const selected = await openDialog({ directory: true, multiple: false, title: 'Vyber složku, ve které se má hledat hra' });
      if (!selected || Array.isArray(selected)) return;
      const dirs = snapshot.config.gameScanDirs ?? [];
      if (!dirs.includes(selected)) await handleSaveConfig({ ...snapshot.config, gameScanDirs: [...dirs, selected] });
      await handleFindGames();
    } catch (err) {
      showError(err);
    }
  };

  const handleImportFound = async (game: FoundGame) => {
    setImportingFound(true);
    try {
      const installed = await launcherApi.importFoundGame(game.path, game.name.replace(/\.zip$/i, ''));
      const current = configRef.current;
      if (current && !selectionReady) await launcherApi.updateConfig({ ...current, activeSource: `version:${installed.id}` });
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: `Hra „${installed.name}“ je v knihovně. Původní soubory zůstaly na svém místě.` });
    } catch (err) {
      showError(err);
    } finally {
      setImportingFound(false);
    }
  };

  const handleCheckBrowser = async () => {
    try {
      const opened = await launcherApi.openBrowserCheck();
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: `Kontrola se otevřela v ${opened.browserName}. Až ji přečteš, okno zavři a server zastav tlačítkem Vypnout.` });
    } catch (err) {
      showError(err);
    }
  };

  const handleVerifyInstaller = async () => {
    try {
      const selected = await openDialog({
        multiple: false,
        title: 'Vyber stažený instalátor Tideland Launcheru',
        filters: [{ name: 'Instalátor', extensions: mac ? ['dmg'] : ['exe', 'msi'] }],
      });
      if (!selected || Array.isArray(selected)) return;
      const result = await launcherApi.verifyInstaller(selected);
      setBanner(
        result.ok
          ? { kind: 'success', text: `${result.fileName} je v pořádku: součet souhlasí s vydáním v${result.version} na GitHubu.` }
          : { kind: 'error', text: `${result.fileName} NESOUHLASÍ s vydáním v${result.version}. Nespouštěj ho, smaž ho a stáhni znovu z oficiální stránky vydání.` }
      );
    } catch (err) {
      showError(err);
    }
  };

  const handleSelectProfile = async (profile: BrowserProfile) => {
    if (!snapshot) return;
    await handleSaveConfig(withProfile(snapshot.config, profile));
  };

  const handleToggleTrackBranch = async (branch: string) => {
    if (!snapshot) return;
    const current = snapshot.config.trackedBranches;
    const exists = current.includes(branch);
    const nextBranches = exists
      ? current.filter((b) => b !== branch)
      : [...current, branch];
    if (nextBranches.length === 0) {
      nextBranches.push('main');
    }
    await handleSaveConfig({
      ...snapshot.config,
      trackedBranches: nextBranches,
      autoDownloadBranches: (snapshot.config.autoDownloadBranches ?? []).filter((b) => nextBranches.includes(b)),
    });
    void handleCheckUpdates(false);
  };

  const handlePickDevRepo = async () => {
    try {
      const selected = await openDialog({
        directory: true,
        multiple: false,
        title: 'Vyberte složku lokálního repozitáře Tideland',
      });
      if (!selected || Array.isArray(selected)) return;
      await launcherApi.selectDevRepo(selected);
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: 'Dev repozitář Tideland byl připojen.' });
    } catch (err) {
      showError(err);
    }
  };

  const handlePickCustomBrowser = async () => {
    if (!snapshot) return;
    try {
      const selected = await openDialog({
        multiple: false,
        title: mac ? 'Vyberte aplikaci prohlížeče (.app)' : 'Vyberte spustitelný soubor prohlížeče (.exe)',
        ...(mac ? { defaultPath: '/Applications' } : {}),
        filters: mac
          ? [{ name: 'Aplikace', extensions: ['app'] }]
          : [{ name: 'Spustitelný soubor', extensions: ['exe'] }],
      });
      if (!selected || Array.isArray(selected)) return;
      await handleSaveConfig({
        ...snapshot.config,
        browserChoice: 'custom',
        customBrowserPath: selected,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleBuildDev = async () => {
    try {
      setBanner(null);
      setLogsOpen(true);
      await launcherApi.triggerDevBuild();
    } catch (err) {
      showError(err);
    }
  };

  const handleBuildBranch = async (branch: string) => {
    setDownloads((list) => startRecord(list, 'branch', branch, Date.now()));
    try {
      setBanner(null);
      setLogsOpen(true);
      await launcherApi.buildBranchSnapshot(branch);
    } catch (err) {
      const reason = normalizeAppError(err).message;
      setDownloads((list) => finishRecord(list, 'branch', 'failed', reason, Date.now()));
      showError(err);
    }
  };

  const handleBuildTag = async (rel: GithubReleaseInfo) => {
    try {
      setBanner(null);
      await launcherApi.buildTagSnapshot(rel.tagName, rel.name, rel.body || null);
    } catch (err) {
      showError(err);
    }
  };

  const handleCancelBuild = async () => {
    try {
      await launcherApi.cancelBuild();
    } catch (err) {
      showError(err);
    }
  };

  const handleStopServer = async () => {
    try {
      const status = await launcherApi.stopServer();
      setSnapshot((prev) => (prev ? { ...prev, server: status } : prev));
      setBanner({ kind: 'success', text: 'HTTP server byl zastaven a port uvolněn.' });
      void askAboutOldBuilds();
    } catch (err) {
      showError(err);
    }
  };

  const handlePlay = async (benchmark = false) => {
    if (!selectionReady) {
      setBanner({ kind: 'warn', text: 'Vybraná hra není připravená. Stáhni ji nebo vyber jinou v Knihovně verzí.' });
      return;
    }
    setLaunching(true);
    setBanner(null);
    try {
      const launched = await launcherApi.launchGame(benchmark);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: `Hra spuštěna v ${launched.browserName} (${launched.url}).`,
      });
    } catch (err) {
      showError(err);
    } finally {
      setLaunching(false);
    }
  };

  const handleImportBundle = async () => {
    try {
      const selected = await openDialog({
        title: 'Vybrat offline balíček (.zip)',
        multiple: false,
        filters: [{ name: 'ZIP balíček', extensions: ['zip'] }],
      });
      if (!selected || typeof selected !== 'string') return;
      const installed = await launcherApi.importVersionBundle(selected);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: `Offline balíček „${installed.name}“ byl naimportován (${installed.id}).`,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleExportBundle = async (ver: InstalledVersion) => {
    try {
      const dest = await saveDialog({
        title: 'Exportovat offline balíček pro kamaráda',
        defaultPath: `tideland-${ver.id}.zip`,
        filters: [{ name: 'ZIP archiv', extensions: ['zip'] }],
      });
      if (!dest) return;
      const res = await launcherApi.exportVersionBundle(ver.id, dest);
      setBanner({
        kind: 'success',
        text: `Balíček exportován (${(res.sizeBytes / (1024 * 1024)).toFixed(1)} MB, SHA-256: ${res.sha256.slice(0, 12)}…).`,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleImportZip = async () => {
    try {
      const selected = await openDialog({
        multiple: false,
        title: 'Vyberte .zip archiv buildu Tideland',
        filters: [{ name: 'ZIP archiv', extensions: ['zip'] }],
      });
      if (!selected || Array.isArray(selected)) return;
      setImportingZip(true);
      const installed = await launcherApi.importZipVersion(selected, null);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: `Verze „${installed.name}“ byla bezpečně naimportována.`,
      });
    } catch (err) {
      showError(err);
    } finally {
      setImportingZip(false);
    }
  };

  const handleDownloadRelease = async (rel: GithubReleaseInfo) => {
    if (!rel.zipAsset) return;
    setDownloads((list) => startRecord(list, 'release', rel.tagName, Date.now()));
    try {
      setBanner(null);
      const installed = await launcherApi.downloadGithubRelease({
        tagName: rel.tagName,
        releaseName: rel.name,
        assetName: rel.zipAsset.name,
        downloadUrl: rel.zipAsset.downloadUrl,
        releaseNotes: rel.body.trim().length > 0 ? rel.body : null,
        expectedSha256: rel.zipAsset.sha256 ?? null,
        expectedSizeBytes: rel.zipAsset.sizeBytes,
      });
      setDownloads((list) => finishRecord(list, 'release', 'done', null, Date.now()));
      const current = configRef.current;
      const selectedReady = hasPlayableSelection(current, snapshot?.devStatus, snapshot?.versions ?? [], snapshot?.externalReady);
      let selectionWarning = '';
      if (current && !selectedReady) {
        try {
          await launcherApi.updateConfig({ ...current, activeSource: `version:${installed.id}` });
        } catch {
          selectionWarning = ' Verzi vyberte v knihovně verzí.';
        }
      }
      await loadSnapshot({ silent: true });
      await handleCheckUpdates(false);
      setBanner({
        kind: selectionWarning ? 'warn' : 'success',
        text: `Release ${rel.tagName} byl stažen a nainstalován.${selectionWarning}`,
      });
    } catch (err) {
      setDownloadProgress(null);
      const reason = normalizeAppError(err).message;
      setDownloads((list) => finishRecord(list, 'release', 'failed', reason, Date.now()));
      showError(err);
    }
  };

  const handleUpdateVersionMeta = async (
    id: string,
    customLabel: string | null,
    note: string | null
  ) => {
    try {
      await launcherApi.updateVersionMeta(id, customLabel, note);
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: 'Metadata verze byla uložena.' });
    } catch (err) {
      showError(err);
    }
  };

  const handleTogglePinVersion = async (id: string, pinned: boolean) => {
    try {
      await launcherApi.setVersionPinned(id, pinned);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: pinned ? 'Verze byla připnuta.' : 'Verze byla odepnuta.',
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleSetBackupLabel = async (id: string, label: string | null) => {
    try {
      await launcherApi.setBackupLabel(id, label);
      await loadSnapshot({ silent: true });
    } catch (err) {
      showError(err);
    }
  };

  /** Answers whether a backup was really stored, so that a cancelled dialog changes nothing else. */
  const handleImportBackup = async (): Promise<boolean> => {
    try {
      const selected = await openDialog({
        multiple: false,
        title: 'Vyberte .json zálohu savu Tideland',
        filters: [{ name: 'JSON save', extensions: ['json'] }],
      });
      if (!selected || Array.isArray(selected)) return false;
      const entry = await launcherApi.importBackup(selected);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: `Záloha ${entry.fileName} byla uložena.`,
      });
      return true;
    } catch (err) {
      showError(err);
      return false;
    }
  };

  /** Switches after the reminder. One save holds both the version and the wish not to be asked again. */
  const finishBackupReminder = async (importFirst: boolean) => {
    const reminder = backupReminder;
    if (!reminder || importingBackup) return;
    if (importFirst) {
      setImportingBackup(true);
      const stored = await handleImportBackup().finally(() => setImportingBackup(false));
      if (!stored) return;
    }
    const current = configRef.current;
    if (!current) return;
    const suppress = suppressBackupReminder;
    setSuppressBackupReminder(false);
    setBackupReminder(null);
    const patch = { ...reminder.patch, ...(suppress ? { autoBackupReminderOnSwitch: false } : {}) };
    if (Object.keys(patch).length > 0) await handleSaveConfig({ ...current, ...patch });
    if (reminder.branch) await handleBuildBranch(reminder.branch);
  };

  const handleExportBackup = async (entry: SaveBackupEntry) => {
    try {
      const dest = await saveDialog({
        title: 'Exportovat kopii zálohy savu',
        defaultPath: entry.fileName,
        filters: [{ name: 'JSON save', extensions: ['json'] }],
      });
      if (!dest) return;
      await launcherApi.exportBackup(entry.id, dest);
      setBanner({ kind: 'success', text: `Kopie zálohy uložena do ${dest}.` });
    } catch (err) {
      showError(err);
    }
  };

  const handleExportDiagnostics = async () => {
    try {
      const dest = await saveDialog({
        title: 'Exportovat sanitizovaný diagnostický report',
        defaultPath: 'tideland-launcher-diagnostics.json',
        filters: [{ name: 'JSON report', extensions: ['json'] }],
      });
      if (!dest) return;
      await launcherApi.exportDiagnostics(dest);
      setBanner({
        kind: 'success',
        text: `Sanitizovaná diagnostika uložena do ${dest}.`,
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleConfirmAction = async () => {
    if (!pendingConfirm) return;
    setConfirmBusy(true);
    try {
      if (pendingConfirm.kind === 'version') {
        await launcherApi.deleteVersion(pendingConfirm.item.id);
        await loadSnapshot({ silent: true });
        setBanner({
          kind: 'success',
          text: `Verze ${pendingConfirm.item.name} byla smazána.`,
        });
      } else if (pendingConfirm.kind === 'uninstall') {
        await launcherApi.uninstallVersion(pendingConfirm.item.id, true);
        await loadSnapshot({ silent: true });
        setBanner({
          kind: 'success',
          text: `Verze ${pendingConfirm.item.name} byla odinstalována.`,
        });
      } else if (pendingConfirm.kind === 'backup') {
        await launcherApi.deleteBackup(pendingConfirm.item.id);
        await loadSnapshot({ silent: true });
        setBanner({
          kind: 'success',
          text: `Záloha ${pendingConfirm.item.fileName} byla smazána.`,
        });
      } else {
        const summary = await launcherApi.cleanupUnpinnedVersions();
        await loadSnapshot({ silent: true });
        setBanner({
          kind: 'success',
          text: `Vyčištěno ${summary.deletedCount} nepřipnutých buildů (uvolněno ${formatBytes(summary.freedBytes)}).`,
        });
      }
      setPendingConfirm(null);
    } catch (err) {
      setPendingConfirm(null);
      showError(err);
    } finally {
      setConfirmBusy(false);
    }
  };

  const handleDeleteOldBuilds = async () => {
    setCleaningBuilds(true);
    try {
      const summary = await launcherApi.confirmBranchCleanup(oldBuilds.map((build) => build.id));
      setBanner({
        kind: 'success',
        text: `Smazáno starších buildů: ${summary.deletedCount} (uvolněno ${formatBytes(summary.freedBytes)}).`,
      });
    } catch (err) {
      showError(err);
    } finally {
      setOldBuilds([]);
      setCleaningBuilds(false);
      void loadSnapshot({ silent: true });
    }
  };

  const handleKeepOldBuilds = () => {
    setOldBuilds([]);
    if (snapshot) void handleSaveConfig({ ...snapshot.config, keepOnlyLatestPerBranch: false });
  };

  const handleVerifyIntegrity = async (id: string) => {
    try {
      return await launcherApi.verifyVersionIntegrity(id);
    } catch (err) {
      showError(err);
      return null;
    }
  };

  const handleCreateManifest = async (id: string) => {
    try {
      const rep = await launcherApi.createBaselineManifest(id);
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: `Manifest vytvořen (${rep.checkedCount} souborů).` });
      return rep;
    } catch (err) {
      showError(err);
      return null;
    }
  };

  const handleReinstallVersion = async (ver: InstalledVersion) => {
    try {
      let zipPath: string | null = null;
      if (ver.source === 'zip') {
        const selected = await openDialog({
          multiple: false,
          title: `Vyberte .zip archiv pro přeinstalování ${ver.name}`,
          filters: [{ name: 'ZIP archiv', extensions: ['zip'] }],
        });
        if (!selected || Array.isArray(selected)) return;
        zipPath = selected;
      }
      if (ver.source === 'branch') {
        setLogsOpen(true);
      }
      await launcherApi.reinstallVersion(ver.id, zipPath);
      if (ver.source !== 'branch') {
        await loadSnapshot({ silent: true });
        setBanner({ kind: 'success', text: `Verze ${ver.name} byla přeinstalována.` });
      }
    } catch (err) {
      showError(err);
    }
  };

  const handleClearGitCache = async (mode: 'worktree' | 'all') => {
    try {
      await launcherApi.clearGitCache(mode);
      await loadSnapshot({ silent: true });
      setBanner({
        kind: 'success',
        text: mode === 'worktree' ? 'build-worktree byl vyčištěn.' : 'Celá git-cache byla vyčištěna.',
      });
    } catch (err) {
      showError(err);
    }
  };

  const handleCreateShortcut = async (ver: InstalledVersion) => {
    try {
      const p = await launcherApi.createDesktopShortcut(ver.id);
      setBanner({ kind: 'success', text: `Zástupce vytvořen: ${p}` });
    } catch (err) {
      showError(err);
    }
  };

  const handleExportConfig = async () => {
    try {
      const dest = await saveDialog({
        title: 'Exportovat konfiguraci launcheru',
        defaultPath: 'tideland-launcher-config.json',
        filters: [{ name: 'JSON', extensions: ['json'] }],
      });
      if (!dest) return;
      await launcherApi.exportConfig(dest);
      setBanner({ kind: 'success', text: 'Konfigurace byla exportována.' });
    } catch (err) {
      showError(err);
    }
  };

  const handleImportConfig = async () => {
    try {
      const src = await openDialog({
        multiple: false,
        title: 'Importovat konfiguraci launcheru',
        filters: [{ name: 'JSON', extensions: ['json'] }],
      });
      if (!src || Array.isArray(src)) return;
      await launcherApi.importConfig(src);
      await loadSnapshot({ silent: true });
      setBanner({ kind: 'success', text: 'Konfigurace byla importována.' });
    } catch (err) {
      showError(err);
    }
  };

  const handleOpenFolder = async (
    target: 'data' | 'backups' | 'versions' | 'gitCache' | 'isolatedProfile' | 'browserProfiles' | 'devRepo'
  ) => {
    try {
      await launcherApi.openFolder(target);
    } catch (err) {
      showError(err);
    }
  };

  const handleOpenReleaseUrl = async (url: string) => {
    try {
      await launcherApi.openReleaseUrl(url);
    } catch (err) {
      showError(err);
    }
  };

  const handleClearLogs = async () => {
    try {
      await launcherApi.clearLogs();
      setLogs([]);
    } catch (err) {
      showError(err);
    }
  };

  const config = snapshot?.config ?? DEFAULT_CONFIG;
  const effectivePort = snapshot?.effectivePort ?? config.port;
  const server = snapshot?.server ?? {
    running: false,
    port: null,
    url: null,
    sourceId: null,
    sourceLabel: null,
    rootDir: null,
    startedAt: null,
  };
  const devStatus = snapshot?.devStatus ?? {
    configured: false,
    valid: false,
    repoPath: null,
    packageName: null,
    packageVersion: null,
    gitBranch: null,
    gitCommit: null,
    hasUncommittedChanges: false,
    changedFilesCount: 0,
    distReady: false,
    distModifiedAt: null,
    validationError: null,
  };

  const found: FoundGamesProps = {
    report: foundReport,
    searching: searchingGames,
    importing: importingFound,
    hidden: config.hiddenFoundGames ?? [],
    activePath: config.activeSource === 'external' ? (config.externalGamePath ?? null) : null,
    onSearch: () => void handleFindGames(),
    onAddFolder: () => void handleAddScanFolder(),
    onUse: (game) => void handleSelectSource('external', { externalGamePath: game.path }),
    onImport: (game) => void handleImportFound(game),
    onShow: (path) => void launcherApi.showFoundGame(path).catch(showError),
    onCopyPath: (path) =>
      void navigator.clipboard.writeText(path).then(
        () => setBanner({ kind: 'success', text: `Cesta je ve schránce: ${path}` }),
        () => setBanner({ kind: 'warn', text: `Schránka není dostupná. Cesta: ${path}` })
      ),
    onHide: (path) => void handleSaveConfig({ ...config, hiddenFoundGames: [...(config.hiddenFoundGames ?? []), path] }),
    onUnhideAll: () => void handleSaveConfig({ ...config, hiddenFoundGames: [] }),
  };

  // Whoever has no game ready learns at once that it is in the computer already. macOS would ask for access, so there it waits for a click.
  useEffect(() => {
    if (!snapshot || mac || selectionReady || !snapshot.config.firstRunCompleted || autoSearchRanRef.current) return;
    autoSearchRanRef.current = true;
    void handleFindGames();
  }, [snapshot, mac, selectionReady]);

  const errorLogCount = useMemo(
    () => logs.filter((entry) => entry.level === 'error').length,
    [logs]
  );

  return (
    <div className="launcher-shell">
      <div className="backdrop-layer" aria-hidden="true">
        <svg className="backdrop-svg" viewBox="0 0 1400 840" preserveAspectRatio="xMidYMid slice">
          <defs>
            <radialGradient id="tide-glow" cx="72%" cy="32%" r="58%">
              <stop offset="0%" stopColor="#d98f62" stopOpacity="0.16" />
              <stop offset="45%" stopColor="#83b9b2" stopOpacity="0.12" />
              <stop offset="100%" stopColor="#0a1311" stopOpacity="0" />
            </radialGradient>
            <linearGradient id="tide-sea" x1="0%" y1="0%" x2="0%" y2="100%">
              <stop offset="0%" stopColor="#17332e" stopOpacity="0.45" />
              <stop offset="100%" stopColor="#0a1311" stopOpacity="0.92" />
            </linearGradient>
          </defs>
          <rect width="1400" height="840" fill="#0a1311" />
          <rect width="1400" height="840" fill="url(#tide-glow)" />
          <path
            d="M0 540 L240 490 L460 515 L740 430 L960 470 L1180 390 L1400 455 L1400 840 L0 840 Z"
            fill="rgba(19, 38, 34, 0.55)"
          />
          <path
            d="M0 605 Q 320 578 690 605 T 1400 595 L1400 840 L0 840 Z"
            fill="url(#tide-sea)"
          />
          <line x1="0" y1="600" x2="1400" y2="600" stroke="rgba(131, 185, 178, 0.14)" strokeWidth="1" />
        </svg>
        {backdropUrl && <img className="backdrop-photo" src={backdropUrl} alt="" />}
        <div className="backdrop-grid" />
        <div className="backdrop-scrim" />

    </div>

      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        server={server}
        effectivePort={effectivePort}
        friendMode={config.friendMode}
        developerMode={config.developerMode ?? false}
        launcherVersion={snapshot?.launcherVersion ?? null}
      />

      <main className="workspace-column">
        {banner && (
          <div style={{ padding: '14px 26px 0', flexShrink: 0 }}>
            <div className={`banner banner-${banner.kind}`} role="status">
              <span>{banner.text}</span>
              <button type="button" className="btn" onClick={() => setBanner(null)}>
                Zavřít
              </button>

    </div>

    </div>
        )}
        {launcherUpdate && !launcherUpdateDismissed && (
          <div style={{ padding: '14px 26px 0', flexShrink: 0 }}>
            <section className="banner banner-warn" role="status" style={{ alignItems: 'flex-start' }}>
              <div style={{ flex: 1, minWidth: 0 }}>
                <strong>Nová verze launcheru {launcherUpdate.latestTag}</strong>
                <p className="field-hint" style={{ margin: '5px 0 0' }}>
                  {launcherUpdate.releaseNotes.trim().slice(0, 500) || 'Instalační balíček pro tento systém je připraven.'}
                </p>
              </div>
      <button type="button" className="btn btn-primary" disabled={updaterBusy || buildRunning || !updaterInstallSupported} onClick={() => void handleInstallLauncherUpdate()}>
                {updaterBusy ? (updaterProgress ?? 'Aktualizuji…') : updaterInstallSupported ? 'Aktualizovat' : 'Použít instalátor'}
              </button>
              <button type="button" className="btn" onClick={() => void handleOpenReleaseUrl(launcherUpdate.htmlUrl)}>Instalátor / podrobnosti</button>
              <button type="button" className="btn" title="Vyber stažený instalátor. Launcher spočítá jeho součet a porovná ho s vydáním na GitHubu." onClick={() => void handleVerifyInstaller()}>Ověřit SHA-256…</button>
              <button type="button" className="btn" disabled={updaterBusy} onClick={() => { setLauncherUpdateDismissed(true); setUpdaterError(null); }}>
                Později
              </button>
            </section>
          </div>
        )}
        {updaterError && (
          <div style={{ padding: '0 26px' }}>
            <p role="alert" className="field-hint" style={{ color: 'var(--danger, #f88)' }}>
              {updaterError} <button type="button" className="btn" onClick={() => void handleCheckSignedUpdate(true)}>Zkusit znovu</button>{' '}
              <button type="button" className="btn" onClick={() => void handleOpenReleaseUrl(launcherUpdate?.htmlUrl ?? 'https://github.com/rsvora-bit/Tideland-Launcher/releases/latest')}>Stáhnout ručně</button>{' '}
              <button type="button" className="btn" onClick={() => setUpdaterError(null)}>Zavřít</button>
            </p>
          </div>
        )}

        <div className="viewport-scroll">
          {activeTab === 'home' && (
            <HomeView
              externalReady={snapshot?.externalReady ?? false}
              found={found}
              loading={loading}
              error={loadError}
              config={config}
              server={server}
              devStatus={devStatus}
              versions={snapshot?.versions ?? []}
              changelog={snapshot?.changelog ?? null}
              lastUpdates={updates}
              checkingUpdates={checkingUpdates}
              buildRunning={buildRunning}
              buildStatus={buildStatus}
              onSelectSource={handleSelectSource}
              onCheckUpdates={handleCheckEverything}
              onBuildBranch={handleBuildBranch}
              onDownloadRelease={(release) => void handleDownloadRelease(release)}
              onGoToVersions={() => setActiveTab('versions')}
              onOpenReleaseUrl={handleOpenReleaseUrl}
              onApplyPreset={(preset) => {
                void handleSaveConfig({
                  ...config,
                  port: preset.port,
                  defaultProfileId: preset.profileId,
                  profileMode: preset.profileId === 'system' ? 'system' : 'isolated',
                  benchmarkUnboundedFps: preset.benchmarkUnboundedFps,
                  benchmarkDisableVsync: preset.benchmarkDisableVsync,
                  benchmarkWindowSize: preset.benchmarkWindowSize,
                  friendMode: preset.friendMode,
                  developerMode: preset.developerMode,
                });
              }}
              onRetry={() => void loadSnapshot()}
            />
          )}

          {activeTab === 'versions' && (
            <VersionsView
              loading={loading}
              config={config}
              versions={snapshot?.versions ?? []}
              server={server}
              storage={
                snapshot?.storage ?? {
                  versionsBytes: 0,
                  gitCacheBytes: 0,
                  versionCount: 0,
                  unpinnedDeletableCount: 0,
                }
              }
              updates={updates}
              checkingUpdates={checkingUpdates}
              buildRunning={buildRunning}
              downloadProgress={downloadProgress}
              importingZip={importingZip}
              onImportZip={handleImportZip}
              onImportBundle={() => void handleImportBundle()}
              onExportBundle={(ver) => void handleExportBundle(ver)}
              onActivateVersion={(id) => void handleSelectSource(`version:${id}`)}
              onTogglePinVersion={handleTogglePinVersion}
              onUpdateVersionMeta={handleUpdateVersionMeta}
              onSaveConfig={handleSaveConfig}
              onReinstallVersion={(ver) => void handleReinstallVersion(ver)}
              onRequestUninstallVersion={(ver) =>
                setPendingConfirm({ kind: 'uninstall', item: ver })
              }
              onCreateShortcut={(ver) => void handleCreateShortcut(ver)}
              onRequestCleanupUnpinned={() =>
                setPendingConfirm({
                  kind: 'cleanupUnpinned',
                  count: snapshot?.storage.unpinnedDeletableCount ?? 0,
                })
              }
              onCheckUpdates={(force) => (force ? handleCheckEverything() : void handleCheckUpdates(false))}
              onBuildBranch={handleBuildBranch}
              onToggleTrackBranch={handleToggleTrackBranch}
              onDownloadRelease={handleDownloadRelease}
              onBuildTag={(rel) => void handleBuildTag(rel)}
              onOpenReleaseUrl={handleOpenReleaseUrl}
              found={found}
              downloads={downloads}
              onRetryDownload={handleRetryDownload}
              onClearDownloads={() => setDownloads([])}
              onOpenVersionsFolder={() => handleOpenFolder('versions')}
            />
          )}

          {activeTab === 'storage' && (
            <StorageView
              config={config}
              versions={snapshot?.versions ?? []}
              server={server}
              storage={
                snapshot?.storage ?? {
                  versionsBytes: 0,
                  gitCacheBytes: 0,
                  versionCount: 0,
                  unpinnedDeletableCount: 0,
                }
              }
              updates={updates}
              buildRunning={buildRunning}
              dataDir={snapshot?.dataDir ?? ''}
              onVerifyIntegrity={handleVerifyIntegrity}
              onCreateManifest={handleCreateManifest}
              onReinstallVersion={(ver) => void handleReinstallVersion(ver)}
              onRequestUninstallVersion={(ver) =>
                setPendingConfirm({ kind: 'uninstall', item: ver })
              }
              onBuildBranch={handleBuildBranch}
              onClearGitCache={(mode) => void handleClearGitCache(mode)}
              onOpenFolder={handleOpenFolder}
            />
          )}

          {activeTab === 'benchmarks' && !config.friendMode && (
            <BenchmarksView
              savedRuns={benchmarks}
              launchTarget={launchTargetLabel(config, devStatus, snapshot?.versions ?? [])}
              canRun={selectionReady && !launching && !server.running}
              onRun={() => void handlePlay(true)}
              onRefresh={() => void loadSnapshot({ silent: true })}
              onError={showError}
            />
          )}

          {activeTab === 'backups' && (
            <BackupsView
              loading={loading}
              error={loadError}
              backups={snapshot?.backups ?? []}
              dataDir={snapshot?.dataDir ?? ''}
              onImportBackup={() => void handleImportBackup()}
              onExportBackup={handleExportBackup}
              onSetBackupLabel={(id, label) => void handleSetBackupLabel(id, label)}
              onRequestDeleteBackup={(entry) =>
                setPendingConfirm({ kind: 'backup', item: entry })
              }
              onOpenBackupsFolder={() => handleOpenFolder('backups')}
              onRetry={() => void loadSnapshot()}
            />
          )}

          {activeTab === 'settings' && (
            <SettingsView
              config={config}
              effectivePort={effectivePort}
              browsers={
                snapshot?.browsers ?? {
                  chromePath: null,
                  edgePath: null,
                  platform: 'windows',
                  stageNote: null,
                }
              }
              devStatus={devStatus}
              firstInstalledVersionId={snapshot?.versions[0]?.id ?? null}
              buildRunning={buildRunning}
              dataDir={snapshot?.dataDir ?? ''}
              isolatedProfileDir={snapshot?.isolatedProfileDir ?? ''}
              remoteBranches={updates?.remoteBranches ?? []}
              canCheckBrowser={selectionReady}
              onCheckBrowser={() => void handleCheckBrowser()}
              onVerifyInstaller={() => void handleVerifyInstaller()}
              launcherVersion={snapshot?.launcherVersion ?? '—'}
              launcherUpdate={launcherUpdate}
              launcherUpdaterError={updaterError}
              checkingUpdates={checkingUpdates}
              onSaveConfig={handleSaveConfig}
              onPickDevRepo={handlePickDevRepo}
              onPickCustomBrowser={handlePickCustomBrowser}
              onRefreshDevStatus={() => void loadSnapshot({ silent: true })}
              onBuildDev={handleBuildDev}
              onCancelBuild={handleCancelBuild}
              onExportDiagnostics={handleExportDiagnostics}
              onExportConfig={() => void handleExportConfig()}
              onImportConfig={() => void handleImportConfig()}
              onReopenWizard={() => setWizardManualOpen(true)}
              onOpenFolder={handleOpenFolder}
              onCheckUpdates={handleCheckEverything}
            />
          )}

    </div>

        <LogDrawer
          open={logsOpen}
          logs={logs}
          onClear={handleClearLogs}
          onExportLogs={() => {
            void (async () => {
              try {
                const dest = await saveDialog({
                  title: 'Exportovat logy launcheru',
                  defaultPath: 'tideland-launcher-logs.txt',
                  filters: [{ name: 'Textový log', extensions: ['txt', 'log'] }],
                });
                if (!dest) return;
                await launcherApi.exportLogs(dest);
                setBanner({ kind: 'success', text: 'Logy byly exportovány.' });
              } catch (err) {
                showError(err);
              }
            })();
          }}
          onClose={() => setLogsOpen(false)}
        />

        <ActionDock
          config={config}
          browsers={
            snapshot?.browsers ?? {
              chromePath: null,
              edgePath: null,
              platform: 'windows',
              stageNote: null,
            }
          }
          effectivePort={effectivePort}
          server={server}
          ready={selectionReady}
          launchTarget={launchTargetLabel(config, devStatus, snapshot?.versions ?? [])}
          updateAvailableBranch={
            (() => {
              const av = (snapshot?.versions ?? []).find(
                (v) => `version:${v.id}` === config.activeSource
              );
              if (!av?.branch) return null;
              const u = updates?.branchUpdates.find((b) => b.branch === av.branch);
              if (!u) return null;
              const isAhead =
                u.updateAvailable ||
                (Boolean(av.commitSha) &&
                  Boolean(u.remoteSha) &&
                  !u.remoteSha.startsWith(av.commitSha!) &&
                  !av.commitSha!.startsWith(u.remoteSha));
              return isAhead ? u.branch : null;
            })()
          }
          buildRunning={buildRunning}
          buildStatus={buildStatus}
          downloadProgress={downloadProgress}
          launching={launching}
          logsOpen={logsOpen}
          errorLogCount={errorLogCount}
          totalLogCount={logs.length}
          onToggleLogs={() => setLogsOpen((o) => !o)}
          onSelectProfile={(profile) => void handleSelectProfile(profile)}
          onPlay={() => void handlePlay()}
          onInstall={() => setActiveTab('versions')}
          onUpdateBranch={handleUpdateBranch}
          onCancelBuild={handleCancelBuild}
          onStopServer={handleStopServer}
        />
      </main>

      <ConfirmModal
        open={pendingConfirm !== null}
        title={
          pendingConfirm?.kind === 'version'
            ? 'Smazat nainstalovanou verzi?'
            : pendingConfirm?.kind === 'uninstall'
              ? 'Odinstalovat verzi?'
              : pendingConfirm?.kind === 'backup'
                ? 'Smazat zálohu savu?'
                : 'Vyčistit staré nepřipnuté buildy?'
        }
        description={
          pendingConfirm?.kind === 'version'
            ? `Opravdu chcete odstranit build „${pendingConfirm.item.name}“ (${pendingConfirm.item.id}) z knihovny verzí? Tato akce je nevratná.`
            : pendingConfirm?.kind === 'uninstall'
              ? `Opravdu chcete odinstalovat „${pendingConfirm.item.name}“ (${pendingConfirm.item.id})? Pokud zrovna běží na serveru, server bude bezpečně zastaven. Zálohy savů zůstanou zachovány.`
              : pendingConfirm?.kind === 'backup'
                ? `Opravdu chcete smazat zálohu „${pendingConfirm.item.fileName}“?`
                : pendingConfirm
                  ? `Odstraní se až ${pendingConfirm.count} nepřipnutých buildů (aktivní verze ani běžící server nebudou smazány).`
                  : ''
        }
        confirmLabel={
          pendingConfirm?.kind === 'cleanupUnpinned'
            ? 'Vyčistit'
            : pendingConfirm?.kind === 'uninstall'
              ? 'Odinstalovat'
              : 'Smazat'
        }
        danger
        busy={confirmBusy}
        onConfirm={handleConfirmAction}
        onCancel={() => setPendingConfirm(null)}
      />

      <BranchCleanupModal
        builds={oldBuilds}
        busy={cleaningBuilds}
        onDelete={() => void handleDeleteOldBuilds()}
        onKeep={handleKeepOldBuilds}
        onLater={() => setOldBuilds([])}
      />

      {backupReminder && (
        <div className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="backup-reminder-title">
          <div className="modal-card">
            <h2 id="backup-reminder-title" className="modal-title">{backupReminder.title}</h2>
            <p className="modal-desc">{backupReminder.message}</p>
            <label className="inline-group" style={{ marginBottom: '12px', cursor: 'pointer' }}>
              <input
                type="checkbox"
                checked={suppressBackupReminder}
                onChange={(e) => setSuppressBackupReminder(e.target.checked)}
              />
              <span className="field-hint">Již nezobrazovat toto upozornění</span>
            </label>
            <div className="modal-actions">
              <button
                type="button"
                className="btn"
                disabled={importingBackup}
                onClick={() => {
                  setSuppressBackupReminder(false);
                  setBackupReminder(null);
                }}
              >
                Zrušit
              </button>
              <button
                type="button"
                className="btn btn-sea"
                disabled={importingBackup}
                onClick={() => void finishBackupReminder(true)}
              >
                {importingBackup ? 'Importuji…' : 'Importovat zálohu (.json)'}
              </button>
              <button
                type="button"
                className="btn btn-primary"
                disabled={importingBackup}
                onClick={() => void finishBackupReminder(false)}
              >
                Pokračovat rovnou
              </button>

    </div>

    </div>

    </div>
      )}
      <FirstRunWizard
        open={
          Boolean(snapshot) &&
          (wizardManualOpen ||
            !config.firstRunCompleted ||
            config.termsAcceptedVersion !== CURRENT_TERMS_VERSION)
        }
        config={config}
        dataDir={snapshot?.dataDir ?? ''}
        browsers={
          snapshot?.browsers ?? {
            chromePath: null,
            edgePath: null,
            platform: 'windows',
            stageNote: null,
          }
        }
        onComplete={async (patch) => {
          await handleSaveConfig({ ...config, ...patch });
          setWizardManualOpen(false);
          setActiveTab('home');
        }}
        onOpenDocs={handleOpenReleaseUrl}
      />
    </div>
  );
}

export default App;
