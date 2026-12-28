import assert from 'node:assert/strict';
import test from 'node:test';
import { compareBenchmarks, parseBenchmarkMetrics } from './benchmarkCompare.ts';

test('parses varied JSON benchmark shapes and compares FPS vs ms directions', () => {
  const a = parseBenchmarkMetrics({
    fpsAvg: 100,
    fps1Low: 60,
    p95: 12.0,
    resolution: '1920x1080',
    preset: 'high',
    seed: 731942,
  });
  const b = parseBenchmarkMetrics({
    avgFps: 120,
    onePercentLow: 75,
    p95Ms: 9.0,
    viewport: '1920x1080',
    quality: 'high',
    seed: 731942,
  });

  const { metrics, warnings } = compareBenchmarks(a, b);
  assert.equal(warnings.length, 0);

  const avgFps = metrics.find((m) => m.key === 'avgFps');
  assert.equal(avgFps?.absDiff, 20);
  assert.equal(avgFps?.pctDiff, 20);
  assert.equal(avgFps?.improved, true);

  const p95 = metrics.find((m) => m.key === 'p95Ms');
  assert.equal(p95?.absDiff, -3);
  assert.equal(p95?.pctDiff, -25);
  assert.equal(p95?.improved, true);
});

test('parses nested summary/gpu objects and handles null values', () => {
  const nested = parseBenchmarkMetrics({
    summary: { avgFps: 90 },
    gpu: { gpuMs: 7.5 },
  });
  assert.equal(nested.avgFps, 90);
  assert.equal(nested.gpuMs, 7.5);
  assert.equal(nested.onePercentLow, null);
});
