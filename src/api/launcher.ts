import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppError,
  BranchCommitSummary,
  BrowserLaunchResult,
  BuildStatusEvent,
  CleanupSummary,
  DevRepoStatus,
  DownloadProgressEvent,
  FinderReport,
  GithubReleaseInfo,
  InstalledVersion,
  InstallerCheck,
  IntegrityReport,
  LauncherConfig,
  LauncherSnapshot,
  LauncherUpdateInfo,
  LauncherUpdaterProgress,
  LogEntry,
  RemoteBranchInfo,
  SaveBackupEntry,
  SavedBenchmarkRun,
  ServerStatus,
  StructuredChangelog,
  UpdateCheckResult,
} from '../types';

export function normalizeAppError(err: unknown): AppError {
  if (err && typeof err === 'object' && 'message' in err && 'code' in err) {
    const typed = err as Partial<AppError>;
    return {
      code: String(typed.code ?? 'UNKNOWN'),
      message: String(typed.message ?? 'Neznámá chyba launcheru.'),
      detail: String(typed.detail ?? ''),
    };
  }
  if (err instanceof Error) {
    return {
      code: 'FRONTEND_ERROR',
      message: err.message,
      detail: err.stack ?? err.message,
    };
  }
  return {
    code: 'UNKNOWN',
    message: typeof err === 'string' ? err : 'Operace se nezdařila.',
    detail: String(err),
  };
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  const mb = kb / 1024;
  if (mb < 1024) return `${mb.toFixed(1)} MB`;
  return `${(mb / 1024).toFixed(2)} GB`;
}

export const launcherApi = {
  canUpdateLauncher: () => invoke<boolean>('can_update_launcher_cmd'),
  checkSignedLauncherUpdate: () => invoke<LauncherUpdateInfo | null>('check_signed_launcher_update_cmd'),
  installSignedLauncherUpdate: () => invoke<void>('install_signed_launcher_update_cmd'),
  onLauncherUpdateProgress: (handler: (progress: LauncherUpdaterProgress) => void) =>
    listen<LauncherUpdaterProgress>('launcher-update-progress', (event) => handler(event.payload)),
  getSnapshot: () => invoke<LauncherSnapshot>('get_launcher_snapshot'),
  updateConfig: (config: LauncherConfig) =>
    invoke<LauncherConfig>('update_config', { config }),
  selectDevRepo: (path: string) =>
    invoke<DevRepoStatus>('select_dev_repo', { path }),
  refreshDevStatus: () => invoke<DevRepoStatus>('refresh_dev_status'),
  triggerDevBuild: () => invoke<void>('trigger_dev_build'),
  cancelBuild: () => invoke<void>('cancel_build'),
  listRemoteBranches: () =>
    invoke<RemoteBranchInfo[]>('list_remote_branches_cmd'),
  checkUpdates: (force: boolean, checkLauncherUpdate = true) =>
    invoke<UpdateCheckResult>('check_updates_cmd', { force, checkLauncherUpdate }),
  buildBranchSnapshot: (branch: string) =>
    invoke<void>('build_branch_snapshot_cmd', { branch }),
  buildTagSnapshot: (tag: string, releaseName: string, releaseNotes: string | null) =>
    invoke<void>('build_tag_snapshot_cmd', { tag, releaseName, releaseNotes }),
  startServerOnly: () => invoke<ServerStatus>('start_server_only'),
  stopServer: () => invoke<ServerStatus>('stop_server'),
  launchGame: (benchmark = false) => invoke<BrowserLaunchResult>('launch_game', { benchmark }),
  openBrowserCheck: () => invoke<BrowserLaunchResult>('open_browser_check_cmd'),
  findGames: () => invoke<FinderReport>('find_games_cmd'),
  importFoundGame: (path: string, name: string) => invoke<InstalledVersion>('import_found_game_cmd', { path, name }),
  showFoundGame: (path: string) => invoke<void>('show_found_game_cmd', { path }),
  changesSincePlayed: (versionId: string) => invoke<BranchCommitSummary[]>('changes_since_played_cmd', { versionId }),
  verifyInstaller: (path: string) => invoke<InstallerCheck>('verify_installer_cmd', { path }),
  listVersions: () => invoke<InstalledVersion[]>('list_versions_cmd'),
  importZipVersion: (zipPath: string, customName: string | null) =>
    invoke<InstalledVersion>('import_zip_version', { zipPath, customName }),
  setVersionPinned: (id: string, pinned: boolean) =>
    invoke<InstalledVersion>('set_version_pinned_cmd', { id, pinned }),
  updateVersionMeta: (id: string, customLabel: string | null, note: string | null) =>
    invoke<InstalledVersion>('update_version_meta_cmd', { id, customLabel, note }),
  previewBranchCleanup: () => invoke<InstalledVersion[]>('preview_branch_cleanup_cmd'),
  confirmBranchCleanup: (ids: string[]) =>
    invoke<CleanupSummary>('confirm_branch_cleanup_cmd', { ids }),
  cleanupUnpinnedVersions: () =>
    invoke<CleanupSummary>('cleanup_unpinned_versions_cmd'),
  fetchGithubReleases: () =>
    invoke<GithubReleaseInfo[]>('fetch_github_releases_cmd'),
  downloadGithubRelease: (params: {
    tagName: string;
    releaseName: string;
    assetName: string;
    downloadUrl: string;
    releaseNotes: string | null;
    expectedSha256?: string | null;
    expectedSizeBytes?: number;
  }) => invoke<InstalledVersion>('download_github_release_cmd', params),
  deleteVersion: (id: string) => invoke<void>('delete_version_cmd', { id }),
  verifyVersionIntegrity: (id: string) =>
    invoke<IntegrityReport>('verify_version_integrity_cmd', { id }),
  createBaselineManifest: (id: string) =>
    invoke<IntegrityReport>('create_baseline_manifest_cmd', { id }),
  reinstallVersion: (id: string, zipPath: string | null) =>
    invoke<void>('reinstall_version_cmd', { id, zipPath }),
  uninstallVersion: (id: string, stopServerIfRunning: boolean) =>
    invoke<void>('uninstall_version_cmd', { id, stopServerIfRunning }),
  clearGitCache: (mode: 'worktree' | 'all') =>
    invoke<void>('clear_git_cache_cmd', { mode }),
  listBackups: () => invoke<SaveBackupEntry[]>('list_backups_cmd'),
  importBackup: (sourcePath: string) =>
    invoke<SaveBackupEntry>('import_backup_cmd', { sourcePath }),
  setBackupLabel: (id: string, label: string | null) =>
    invoke<void>('set_backup_label_cmd', { id, label }),
  exportVersionBundle: (versionId: string, destZipPath: string) =>
    invoke<import('../types').BundleExportResult>('export_version_bundle_cmd', {
      versionId,
      destZipPath,
    }),
  importVersionBundle: (bundleZipPath: string) =>
    invoke<InstalledVersion>('import_version_bundle_cmd', { bundleZipPath }),
  compareVersions: (idA: string, idB: string) =>
    invoke<import('../types').VersionDiffReport>('compare_versions_cmd', { idA, idB }),
  exportLogs: (destPath: string) => invoke<void>('export_logs_cmd', { destPath }),
  validateDataDir: (path: string) =>
    invoke<{ valid: boolean; path: string; freeBytes: number | null; error: string | null }>(
      'validate_data_dir_cmd',
      { path }
    ),
  exportBackup: (id: string, destPath: string) =>
    invoke<void>('export_backup_cmd', { id, destPath }),
  deleteBackup: (id: string) => invoke<void>('delete_backup_cmd', { id }),
  readBenchmarkJson: (path: string) =>
    invoke<unknown>('read_benchmark_json_cmd', { path }),
  listBenchmarks: () => invoke<SavedBenchmarkRun[]>('list_benchmarks_cmd'),
  saveBenchmarkRun: (label: string, versionTag: string | null, data: unknown) =>
    invoke<SavedBenchmarkRun>('save_benchmark_cmd', { label, versionTag, data }),
  deleteBenchmarkRun: (id: string) =>
    invoke<void>('delete_benchmark_cmd', { id }),
  exportDiagnostics: (destPath: string) =>
    invoke<void>('export_diagnostics_cmd', { destPath }),
  createDesktopShortcut: (versionId: string) =>
    invoke<string>('create_desktop_shortcut_cmd', { versionId }),
  exportConfig: (destPath: string) =>
    invoke<void>('export_config_cmd', { destPath }),
  importConfig: (sourcePath: string) =>
    invoke<LauncherConfig>('import_config_cmd', { sourcePath }),
  openFolder: (
    target: 'data' | 'backups' | 'versions' | 'gitCache' | 'isolatedProfile' | 'browserProfiles' | 'devRepo'
  ) => invoke<void>('open_folder', { target }),
  openReleaseUrl: (url: string) => invoke<void>('open_release_url', { url }),
  getHeroBackdrop: () => invoke<string | null>('get_hero_backdrop'),
  fetchDiffPreview: (url: string) => invoke<string>('fetch_diff_preview', { url }),
  getLogs: () => invoke<LogEntry[]>('get_logs'),
  clearLogs: () => invoke<void>('clear_logs'),
  parseReleaseNotes: (tag: string, body: string) =>
    invoke<StructuredChangelog>('parse_release_notes', { tag, body }),

  onLog: (cb: (entry: LogEntry) => void): Promise<UnlistenFn> =>
    listen<LogEntry>('launcher-log', (e) => cb(e.payload)),
  onBuildStatus: (cb: (ev: BuildStatusEvent) => void): Promise<UnlistenFn> =>
    listen<BuildStatusEvent>('build-status', (e) => cb(e.payload)),
  onDownloadProgress: (
    cb: (ev: DownloadProgressEvent) => void
  ): Promise<UnlistenFn> =>
    listen<DownloadProgressEvent>('download-progress', (e) => cb(e.payload)),
};
