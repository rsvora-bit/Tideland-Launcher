export interface ParsedBenchmark {
  avgFps: number | null;
  onePercentLow: number | null;
  p95Ms: number | null;
  p99Ms: number | null;
  avgFrameMs: number | null;
  gpuMs: number | null;
  cpuMs: number | null;
  preset: string | null;
  version: string | null;
  seed: string | null;
  viewport: string | null;
}

export interface BenchmarkMetricDiff {
  key: keyof Pick<
    ParsedBenchmark,
    'avgFps' | 'onePercentLow' | 'p95Ms' | 'p99Ms' | 'avgFrameMs' | 'gpuMs' | 'cpuMs'
  >;
  label: string;
  unit: 'FPS' | 'ms';
  direction: 'higher-better' | 'lower-better';
  a: number | null;
  b: number | null;
  absDiff: number | null;
  pctDiff: number | null;
  improved: boolean | null;
}

function pickNumber(obj: Record<string, unknown>, keys: string[]): number | null {
  for (const k of keys) {
    const val = obj[k];
    if (typeof val === 'number' && Number.isFinite(val)) return val;
  }
  return null;
}

function pickString(obj: Record<string, unknown>, keys: string[]): string | null {
  for (const k of keys) {
    const val = obj[k];
    if (typeof val === 'string' && val.trim().length > 0) return val.trim();
    if (typeof val === 'number' && Number.isFinite(val)) return String(val);
  }
  return null;
}

export function parseBenchmarkMetrics(raw: unknown): ParsedBenchmark {
  const root =
    raw && typeof raw === 'object' && !Array.isArray(raw)
      ? (raw as Record<string, unknown>)
      : {};
  const sub = (k: string): Record<string, unknown> => {
    const v = root[k];
    return v && typeof v === 'object' && !Array.isArray(v)
      ? (v as Record<string, unknown>)
      : {};
  };
  const obj: Record<string, unknown> = {
    ...sub('summary'),
    ...sub('metrics'),
    ...sub('frameTime'),
    ...sub('gpu'),
    ...sub('cpu'),
    ...root,
  };

  return {
    avgFps: pickNumber(obj, ['avgFps', 'fpsAvg', 'fps']),
    onePercentLow: pickNumber(obj, ['onePercentLow', 'low1', 'fps1Low']),
    p95Ms: pickNumber(obj, ['p95Ms', 'p95']),
    p99Ms: pickNumber(obj, ['p99Ms', 'p99']),
    avgFrameMs: pickNumber(obj, ['avgFrameMs', 'frameMs']),
    gpuMs: pickNumber(obj, ['gpuMs', 'gpuP95Ms']),
    cpuMs: pickNumber(obj, ['cpuMs', 'cpuP95Ms']),
    preset: pickString(obj, ['preset', 'quality']),
    version: pickString(obj, ['version']),
    seed: pickString(obj, ['seed']),
    viewport: pickString(obj, ['viewport', 'resolution']),
  };
}

const METRIC_SPECS: Array<{
  key: BenchmarkMetricDiff['key'];
  label: string;
  unit: 'FPS' | 'ms';
  direction: 'higher-better' | 'lower-better';
}> = [
  { key: 'avgFps', label: 'Průměrné FPS', unit: 'FPS', direction: 'higher-better' },
  { key: 'onePercentLow', label: '1% Low FPS', unit: 'FPS', direction: 'higher-better' },
  { key: 'p95Ms', label: 'P95 čas snímku', unit: 'ms', direction: 'lower-better' },
  { key: 'p99Ms', label: 'P99 čas snímku', unit: 'ms', direction: 'lower-better' },
  { key: 'avgFrameMs', label: 'Průměr snímku', unit: 'ms', direction: 'lower-better' },
  { key: 'gpuMs', label: 'GPU čas', unit: 'ms', direction: 'lower-better' },
  { key: 'cpuMs', label: 'CPU čas', unit: 'ms', direction: 'lower-better' },
];

export function compareBenchmarks(
  a: ParsedBenchmark,
  b: ParsedBenchmark
): { metrics: BenchmarkMetricDiff[]; warnings: string[] } {
  const metrics: BenchmarkMetricDiff[] = METRIC_SPECS.map((spec) => {
    const va = a[spec.key];
    const vb = b[spec.key];
    if (va === null || vb === null) {
      return {
        ...spec,
        a: va,
        b: vb,
        absDiff: null,
        pctDiff: null,
        improved: null,
      };
    }
    const absDiff = vb - va;
    const pctDiff = va !== 0 ? ((vb - va) / Math.abs(va)) * 100 : null;
    const improved =
      Math.abs(absDiff) < 1e-6
        ? null
        : spec.direction === 'higher-better'
          ? absDiff > 0
          : absDiff < 0;

    return {
      ...spec,
      a: va,
      b: vb,
      absDiff,
      pctDiff,
      improved,
    };
  });

  const warnings: string[] = [];
  if (a.viewport && b.viewport && a.viewport !== b.viewport) {
    warnings.push(`Rozdílné rozlišení: ${a.viewport} vs ${b.viewport}`);
  }
  if (a.preset && b.preset && a.preset !== b.preset) {
    warnings.push(`Rozdílný preset: ${a.preset} vs ${b.preset}`);
  }
  if (a.seed && b.seed && a.seed !== b.seed) {
    warnings.push(`Rozdílný seed: ${a.seed} vs ${b.seed}`);
  }

  return { metrics, warnings };
}
