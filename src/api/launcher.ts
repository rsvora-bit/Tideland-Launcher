import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppError,
  BrowserLaunchResult,
  BuildLogEvent,
  BuildStatusEvent,
  ChangelogPreview,
  DevRepoStatus,
  DownloadProgressEvent,
  GithubReleaseInfo,
  InstalledVersion,
  LauncherConfig,
  LauncherSnapshot,
  LogEntry,
  SaveBackupEntry,
  ServerStatus,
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
  getSnapshot: () => invoke<LauncherSnapshot>('get_launcher_snapshot'),
  updateConfig: (config: LauncherConfig) =>
    invoke<LauncherConfig>('update_config', { config }),
  selectDevRepo: (path: string) =>
    invoke<DevRepoStatus>('select_dev_repo', { path }),
  refreshDevStatus: () => invoke<DevRepoStatus>('refresh_dev_status'),
  triggerDevBuild: () => invoke<void>('trigger_dev_build'),
  cancelBuild: () => invoke<void>('cancel_build'),
  startServerOnly: () => invoke<ServerStatus>('start_server_only'),
  stopServer: () => invoke<ServerStatus>('stop_server'),
  launchGame: () => invoke<BrowserLaunchResult>('launch_game'),
  listVersions: () => invoke<InstalledVersion[]>('list_versions_cmd'),
  importZipVersion: (zipPath: string, customName: string | null) =>
    invoke<InstalledVersion>('import_zip_version', { zipPath, customName }),
  fetchGithubReleases: () =>
    invoke<GithubReleaseInfo[]>('fetch_github_releases_cmd'),
  downloadGithubRelease: (params: {
    tagName: string;
    releaseName: string;
    assetName: string;
    downloadUrl: string;
  }) => invoke<InstalledVersion>('download_github_release_cmd', params),
  deleteVersion: (id: string) => invoke<void>('delete_version_cmd', { id }),
  listBackups: () => invoke<SaveBackupEntry[]>('list_backups_cmd'),
  importBackup: (sourcePath: string) =>
    invoke<SaveBackupEntry>('import_backup_cmd', { sourcePath }),
  exportBackup: (id: string, destPath: string) =>
    invoke<void>('export_backup_cmd', { id, destPath }),
  deleteBackup: (id: string) => invoke<void>('delete_backup_cmd', { id }),
  openFolder: (
    target: 'data' | 'backups' | 'versions' | 'isolatedProfile' | 'devRepo'
  ) => invoke<void>('open_folder', { target }),
  openReleaseUrl: (url: string) => invoke<void>('open_release_url', { url }),
  getHeroBackdrop: () => invoke<string | null>('get_hero_backdrop'),
  getLogs: () => invoke<LogEntry[]>('get_logs'),
  clearLogs: () => invoke<void>('clear_logs'),
  parseReleaseNotes: (tag: string, body: string) =>
    invoke<ChangelogPreview>('parse_release_notes', { tag, body }),

  onLog: (cb: (entry: LogEntry) => void): Promise<UnlistenFn> =>
    listen<LogEntry>('launcher-log', (e) => cb(e.payload)),
  onBuildLog: (cb: (ev: BuildLogEvent) => void): Promise<UnlistenFn> =>
    listen<BuildLogEvent>('build-log', (e) => cb(e.payload)),
  onBuildStatus: (cb: (ev: BuildStatusEvent) => void): Promise<UnlistenFn> =>
    listen<BuildStatusEvent>('build-status', (e) => cb(e.payload)),
  onDownloadProgress: (
    cb: (ev: DownloadProgressEvent) => void
  ): Promise<UnlistenFn> =>
    listen<DownloadProgressEvent>('download-progress', (e) => cb(e.payload)),
};
