export interface AppError {
  code: string;
  message: string;
  detail: string;
}

export type BrowserChoice = 'auto' | 'chrome' | 'edge' | 'custom';
export type ProfileMode = 'system' | 'isolated';
export type TabId = 'home' | 'versions' | 'backups' | 'settings';

export interface LauncherConfig {
  port: number;
  activeSource: string;
  devRepoPath: string | null;
  browserChoice: BrowserChoice;
  customBrowserPath: string | null;
  profileMode: ProfileMode;
  benchmarkUnboundedFps: boolean;
  autoStopServerOnExit: boolean;
}

export interface ServerStatus {
  running: boolean;
  port: number | null;
  url: string | null;
  sourceId: string | null;
  sourceLabel: string | null;
  rootDir: string | null;
  startedAt: string | null;
}

export interface DevRepoStatus {
  configured: boolean;
  valid: boolean;
  repoPath: string | null;
  packageName: string | null;
  packageVersion: string | null;
  gitBranch: string | null;
  gitCommit: string | null;
  hasUncommittedChanges: boolean;
  changedFilesCount: number;
  distReady: boolean;
  distModifiedAt: string | null;
  validationError: string | null;
}

export interface InstalledVersion {
  id: string;
  name: string;
  version: string;
  source: 'zip' | 'github';
  installedAt: string;
  sizeBytes: number;
  distPath: string;
  releaseTag: string | null;
  assetName: string | null;
}

export interface GithubReleaseAssetInfo {
  name: string;
  downloadUrl: string;
  sizeBytes: number;
}

export interface GithubReleaseInfo {
  tagName: string;
  name: string;
  publishedAt: string | null;
  htmlUrl: string;
  body: string;
  prerelease: boolean;
  zipAsset: GithubReleaseAssetInfo | null;
  statusNote: string;
  installedVersionId: string | null;
}

export interface SaveBackupMetadata {
  seed: number | null;
  saveVersion: number | null;
  worldGeneration: number | null;
  worldRevision: number | null;
  savedAtLabel: string | null;
  structureCount: number | null;
  recognizedTidelandSave: boolean;
}

export interface SaveBackupEntry {
  id: string;
  fileName: string;
  sizeBytes: number;
  modifiedAt: string;
  metadata: SaveBackupMetadata;
}

export interface BrowserDetection {
  chromePath: string | null;
  edgePath: string | null;
  platform: string;
  stageNote: string | null;
}

export interface ChangelogEntry {
  kind: 'subheading' | 'bullet' | 'text';
  text: string;
}

export interface ChangelogPreview {
  sourceLabel: string;
  sectionTitle: string;
  entries: ChangelogEntry[];
  truncated: boolean;
}

export interface LogEntry {
  id: number;
  timestamp: string;
  level: 'info' | 'warn' | 'error' | 'build' | string;
  message: string;
}

export interface BuildLogEvent {
  stream: string;
  line: string;
  timestamp: string;
}

export interface BuildStatusEvent {
  running: boolean;
  success: boolean | null;
  cancelled: boolean;
  exitCode: number | null;
  message: string;
}

export interface DownloadProgressEvent {
  tagName: string;
  assetName: string;
  downloadedBytes: number;
  totalBytes: number | null;
  percent: number | null;
  phase: 'downloading' | 'extracting' | 'done' | string;
}

export interface BrowserLaunchResult {
  browserName: string;
  executablePath: string;
  url: string;
  profileMode: ProfileMode;
  benchmarkUnboundedFps: boolean;
  pid: number;
}

export interface LauncherSnapshot {
  config: LauncherConfig;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  versions: InstalledVersion[];
  backups: SaveBackupEntry[];
  browsers: BrowserDetection;
  changelog: ChangelogPreview | null;
  buildRunning: boolean;
  dataDir: string;
  isolatedProfileDir: string;
  configWarning: string | null;
}
