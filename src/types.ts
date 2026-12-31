export interface AppError {
  code: string;
  message: string;
  detail: string;
}

export const CURRENT_TERMS_VERSION = '1.0';

export type BrowserChoice = 'auto' | 'chrome' | 'edge' | 'brave' | 'arc' | 'safari' | 'custom';
export type ProfileMode = 'system' | 'isolated';
export type BenchmarkWindowSize =
  | 'default'
  | '1280x720'
  | '1600x900'
  | '1920x1080'
  | 'maximized';
export type TabId = 'home' | 'versions' | 'storage' | 'benchmarks' | 'backups' | 'settings';

export interface BrowserProfile {
  id: string;
  name: string;
  mode: ProfileMode;
}

export interface LauncherConfig {
  port: number;
  activeSource: string;
  devRepoPath: string | null;
  browserChoice: BrowserChoice;
  customBrowserPath: string | null;
  profileMode: ProfileMode;
  benchmarkUnboundedFps: boolean;
  benchmarkDisableVsync: boolean;
  benchmarkWindowSize: BenchmarkWindowSize;
  autoStopServerOnExit?: boolean;
  trackedBranches: string[];
  autoTrackLatestDev: boolean;
  perChannelPort: boolean;
  friendMode: boolean;
  autoActivateUpdatedBuild?: boolean;
  replaceSameCommitSlot?: boolean;
  lastNpmCiSec?: number | null;
  lastNpmBuildSec?: number | null;
  browserProfiles?: BrowserProfile[];
  defaultProfileId?: string;
  versionPorts?: Record<string, number>;
  versionProfiles?: Record<string, string>;
  minimizeToTrayOnClose?: boolean;
  notifyOnBuildComplete?: boolean;
  developerMode?: boolean;
  launchPresets?: LaunchPreset[];
  autoBackupReminderOnSwitch?: boolean;
  diskLimitGb?: number | null;
  autoCheckIntegrityOnStartup?: boolean;
  autoCleanDebugTarget?: boolean;
  keepOnlyLatestPerBranch?: boolean;
  branchCleanupConfirmed?: boolean;
  firstRunCompleted?: boolean;
  termsAcceptedVersion?: string | null;
  customDataDir?: string | null;
  externalGamePath?: string | null;
  gameScanDirs?: string[];
  hiddenFoundGames?: string[];
  autoDownloadBranches?: string[];
}

export interface FoundGame {
  kind: 'external-dist' | 'archive-zip';
  path: string;
  name: string;
  sizeBytes: number | null;
  modifiedAt: string | null;
}

export interface FinderReport {
  games: FoundGame[];
  searched: string[];
  incomplete: boolean;
}

export interface InstallerCheck {
  ok: boolean;
  fileName: string;
  version: string;
}

export interface LaunchPreset {
  id: string;
  name: string;
  port: number;
  profileId: string;
  benchmarkUnboundedFps: boolean;
  benchmarkDisableVsync: boolean;
  benchmarkWindowSize: BenchmarkWindowSize;
  friendMode: boolean;
  developerMode: boolean;
}

export interface ServerStatus {
  running: boolean;
  port: number | null;
  url: string | null;
  sourceId: string | null;
  sourceLabel: string | null;
  rootDir: string | null;
  startedAt: string | null;
  browserRunning?: boolean;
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
  source: 'zip' | 'github' | 'branch';
  installedAt: string;
  sizeBytes: number;
  distPath: string;
  releaseTag: string | null;
  assetName: string | null;
  branch: string | null;
  commitSha: string | null;
  commitMessage: string | null;
  commitDate?: string | null;
  pinned: boolean;
  releaseNotes: string | null;
  changelogSnapshot: string | null;
  customLabel?: string | null;
  note?: string | null;
  lastPlayedAt?: string | null;
  playCount?: number;
  playtimeSeconds?: number;
  checksumStatus?: string | null;
  sha256?: string | null;
  fileCount?: number | null;
}

export interface GithubReleaseAssetInfo {
  name: string;
  downloadUrl: string;
  sizeBytes: number;
  sha256?: string | null;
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

export interface RemoteBranchInfo {
  name: string;
  commitSha: string;
  shortSha: string;
  isMain: boolean;
}

export interface BranchCommitSummary {
  shortSha: string;
  message: string;
}

export interface CiCheckStatus {
  state: 'success' | 'failure' | 'pending' | 'neutral' | string;
  summary: string;
}

export interface BranchUpdateInfo {
  branch: string;
  remoteSha: string;
  remoteShortSha: string;
  installedVersionId: string | null;
  installedSha: string | null;
  installedShortSha: string | null;
  updateAvailable: boolean;
  notInstalledYet: boolean;
  commitsAhead: number | null;
  newCommits: BranchCommitSummary[];
  ciStatus: CiCheckStatus | null;
}

export interface LauncherUpdateInfo {
  latestTag: string;
  htmlUrl: string;
  updateAvailable: boolean;
  releaseNotes: string;
  installerUrl: string;
}

export interface LauncherUpdaterProgress {
  downloadedBytes: number;
  totalBytes: number | null;
  finished: boolean;
}

export interface UpdateCheckResult {
  checkedAt: string;
  gitAvailable: boolean;
  gitError: string | null;
  remoteBranches: RemoteBranchInfo[];
  branchUpdates: BranchUpdateInfo[];
  releases: GithubReleaseInfo[];
  releasesError: string | null;
  launcherUpdate: LauncherUpdateInfo | null;
  launcherUpdateChecked: boolean;
}

export interface CleanupSummary {
  deletedCount: number;
  freedBytes: number;
}

export interface StorageUsageStats {
  versionsBytes: number;
  gitCacheBytes: number;
  gitCacheRepoBytes?: number;
  gitCacheWorktreeBytes?: number;
  gitCacheNodeModulesBytes?: number;
  saveBackupsBytes?: number;
  browserProfilesBytes?: number;
  totalAppBytes?: number;
  freeDiskBytes?: number | null;
  totalDiskBytes?: number | null;
  versionCount: number;
  unpinnedDeletableCount: number;
}

export interface SavedBenchmarkRun {
  id: string;
  label: string;
  versionTag: string | null;
  savedAt: string;
  data: unknown;
}

export interface IntegrityReport {
  versionId: string;
  ok: boolean;
  hasManifest: boolean;
  checkedCount: number;
  missingFiles: string[];
  corruptedFiles: string[];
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
  label?: string | null;
}

export interface BrowserDetection {
  chromePath: string | null;
  edgePath: string | null;
  bravePath?: string | null;
  arcPath?: string | null;
  safariPath?: string | null;
  platform: string;
  stageNote: string | null;
}

export type ChangelogCategory = 'added' | 'fixed' | 'changed' | 'perf' | 'other';

export type InlineToken =
  | { kind: 'text'; text: string }
  | { kind: 'bold'; text: string }
  | { kind: 'code'; text: string }
  | { kind: 'link'; text: string; url: string };

export interface ChangelogItem {
  category: ChangelogCategory;
  tokens: InlineToken[];
}

export interface ChangelogSection {
  title: string;
  date: string | null;
  items: ChangelogItem[];
}

export interface StructuredChangelog {
  sourceLabel: string;
  sections: ChangelogSection[];
  truncated: boolean;
}

export interface LogEntry {
  id: number;
  timestamp: string;
  level: 'info' | 'warn' | 'error' | 'build' | string;
  message: string;
}

export interface BuildStatusEvent {
  running: boolean;
  success: boolean | null;
  cancelled: boolean;
  exitCode: number | null;
  message: string;
  step?: number;
  totalSteps?: number;
  phase?: 'git' | 'deps' | 'build' | 'install' | string;
  startedAtMs?: number;
  estimatedTotalSec?: number;
  percent?: number | null;
  installedVersionId?: string;
  installedVersionName?: string;
}

export interface DownloadProgressEvent {
  tagName: string;
  assetName: string;
  downloadedBytes: number;
  totalBytes: number | null;
  percent: number | null;
  speedBytesPerSec?: number | null;
  etaSeconds?: number | null;
  phase: 'downloading' | 'extracting' | 'done' | string;
}

export interface BrowserLaunchResult {
  browserName: string;
  executablePath: string;
  url: string;
  profileMode: ProfileMode;
  benchmarkUnboundedFps: boolean;
  benchmarkDisableVsync: boolean;
  benchmarkWindowSize: BenchmarkWindowSize;
  pid: number;
}

export interface LauncherSnapshot {
  launcherVersion: string;
  config: LauncherConfig;
  effectivePort: number;
  server: ServerStatus;
  devStatus: DevRepoStatus;
  versions: InstalledVersion[];
  backups: SaveBackupEntry[];
  browsers: BrowserDetection;
  changelog: StructuredChangelog | null;
  buildRunning: boolean;
  dataDir: string;
  isolatedProfileDir: string;
  storage: StorageUsageStats;
  lastUpdates: UpdateCheckResult | null;
  configWarning: string | null;
  externalReady?: boolean;
}

export interface BundleExportResult {
  path: string;
  sizeBytes: number;
  sha256: string;
}

export interface VersionDiffReport {
  idA: string;
  idB: string;
  addedFiles: string[];
  removedFiles: string[];
  changedFiles: string[];
  sizeBytesA: number;
  sizeBytesB: number;
  sizeDeltaBytes: number;
  fileCountA: number;
  fileCountB: number;
  installedAtA: string;
  installedAtB: string;
  commitShaA: string | null;
  commitShaB: string | null;
}
