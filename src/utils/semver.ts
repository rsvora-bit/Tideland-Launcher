/** Splits `v1.2.3-beta.1+build` by the rules of semver.org. Missing numbers count as zero, build data is ignored. */
function parse(value: string): { core: number[]; pre: string[] } {
  const clean = value.trim().replace(/^v/i, '').split('+')[0] ?? '';
  const dash = clean.indexOf('-');
  const core = (dash < 0 ? clean : clean.slice(0, dash)).split('.').map((part) => (/^\d+$/.test(part) ? Number(part) : 0));
  return { core, pre: dash < 0 ? [] : clean.slice(dash + 1).split('.') };
}

/** Negative when `left` is older, positive when it is newer. A pre-release is older than its final version. */
export function compareVersions(left: string, right: string): number {
  const a = parse(left);
  const b = parse(right);
  for (let i = 0; i < Math.max(3, a.core.length, b.core.length); i += 1) {
    const diff = (a.core[i] ?? 0) - (b.core[i] ?? 0);
    if (diff !== 0) return diff;
  }
  if (!a.pre.length || !b.pre.length) return b.pre.length - a.pre.length;
  for (let i = 0; i < Math.max(a.pre.length, b.pre.length); i += 1) {
    const x = a.pre[i];
    const y = b.pre[i];
    if (x === undefined) return -1;
    if (y === undefined) return 1;
    if (x === y) continue;
    const xNumeric = /^\d+$/.test(x);
    const yNumeric = /^\d+$/.test(y);
    if (xNumeric && yNumeric) return Number(x) - Number(y);
    if (xNumeric !== yNumeric) return xNumeric ? -1 : 1;
    return x < y ? -1 : 1;
  }
  return 0;
}
