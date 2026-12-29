/** Whether the selected source can be launched without changing the user's selection. */
export function hasPlayableSelection(
  source: string | null | undefined,
  friendMode: boolean | undefined,
  devReady: boolean,
  installedIds: readonly string[]
): boolean {
  if (source === 'dev') return !friendMode && devReady;
  return installedIds.some((id) => source === `version:${id}`);
}
