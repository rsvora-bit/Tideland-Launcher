import { useMemo, useState } from 'react';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import { launcherApi } from '../api/launcher';
import type { SavedBenchmarkRun } from '../types';
import { compareBenchmarks, parseBenchmarkMetrics } from '../utils/benchmarkCompare';

interface BenchmarksViewProps {
  savedRuns: SavedBenchmarkRun[];
  onRefresh: () => void;
  onError: (err: unknown) => void;
}

export function BenchmarksView({ savedRuns, onRefresh, onError }: BenchmarksViewProps) {
  const [runA, setRunA] = useState<{ name: string; data: unknown } | null>(null);
  const [runB, setRunB] = useState<{ name: string; data: unknown } | null>(null);
  const [saveLabel, setSaveLabel] = useState('');
  const [saveVersion, setSaveVersion] = useState('');

  const pickFile = async (slot: 'A' | 'B') => {
    try {
      const selected = await openDialog({
        multiple: false,
        title: `Vyberte JSON benchmark (${slot})`,
        filters: [{ name: 'JSON benchmark', extensions: ['json'] }],
      });
      if (!selected || Array.isArray(selected)) return;
      const data = await launcherApi.readBenchmarkJson(selected);
      const name = selected.split(/[\\/]/).pop() ?? selected;
      if (slot === 'A') setRunA({ name, data });
      else setRunB({ name, data });
      if (!saveLabel.trim()) {
        const today = new Date().toISOString().slice(0, 10);
        setSaveLabel(`${name.replace(/\.json$/i, '')} (${today})`);
      }
      if (!saveVersion.trim()) {
        const parsed = parseBenchmarkMetrics(data);
        if (parsed.version) setSaveVersion(parsed.version);
      }
    } catch (err) {
      onError(err);
    }
  };

  const parsedA = useMemo(() => (runA ? parseBenchmarkMetrics(runA.data) : null), [runA]);
  const parsedB = useMemo(() => (runB ? parseBenchmarkMetrics(runB.data) : null), [runB]);
  const comparison = useMemo(
    () => (parsedA && parsedB ? compareBenchmarks(parsedA, parsedB) : null),
    [parsedA, parsedB]
  );

  const handleSaveRun = async (target: { name: string; data: unknown }) => {
    try {
      await launcherApi.saveBenchmarkRun(
        saveLabel.trim() || target.name.replace(/\.json$/i, ''),
        saveVersion.trim() || null,
        target.data
      );
      setSaveLabel('');
      setSaveVersion('');
      onRefresh();
    } catch (err) {
      onError(err);
    }
  };

  const handleDeleteSaved = async (id: string) => {
    try {
      await launcherApi.deleteBenchmarkRun(id);
      onRefresh();
    } catch (err) {
      onError(err);
    }
  };

  // Build SVG trend points for saved runs
  const chartData = useMemo(() => {
    return savedRuns.map((r) => {
      const m = parseBenchmarkMetrics(r.data);
      return {
        id: r.id,
        label: r.label,
        avgFps: m.avgFps,
        low1: m.onePercentLow,
      };
    });
  }, [savedRuns]);

  const maxFps = Math.max(
    60,
    ...chartData.map((d) => Math.max(d.avgFps ?? 0, d.low1 ?? 0))
  );

  return (
    <>
      <div className="view-header">
        <div>
          <h1 className="view-title">Benchmarky &amp; A/B srovnání</h1>
          <p className="view-subtitle">
            Porovnání dvou JSON exportů výkonu (FPS, 1% low, P95/P99) a historie trendů.
          </p>
        </div>
      </div>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">A/B srovnání souborů</h2>
          <div className="inline-group">
            <button type="button" className="btn btn-sea" onClick={() => void pickFile('A')}>
              {runA ? `A: ${runA.name}` : 'Načíst soubor A…'}
            </button>
            <button type="button" className="btn btn-sea" onClick={() => void pickFile('B')}>
              {runB ? `B: ${runB.name}` : 'Načíst soubor B…'}
            </button>
          </div>
        </div>

        {comparison && comparison.warnings.length > 0 && (
          <div className="banner banner-warn" style={{ marginBottom: '12px' }}>
            <span>Pozor: {comparison.warnings.join(' · ')}</span>
          </div>
        )}

        {comparison ? (
          <div className="item-list">
            {comparison.metrics.map((m) => (
              <div key={m.key} className="list-row">
                <div className="list-row-main">
                  <div className="list-row-title">
                    <span>{m.label}</span>
                    {m.improved === true && <span className="badge badge-success">Zlepšení</span>}
                    {m.improved === false && <span className="badge badge-error">Zhoršení</span>}
                  </div>
                </div>
                <div className="inline-group" style={{ fontFamily: 'var(--font-mono)', fontSize: '13px' }}>
                  <span>A: {m.a !== null ? `${m.a.toFixed(1)} ${m.unit}` : '—'}</span>
                  <span>B: {m.b !== null ? `${m.b.toFixed(1)} ${m.unit}` : '—'}</span>
                  <span>
                    Δ:{' '}
                    {m.absDiff !== null
                      ? `${m.absDiff >= 0 ? '+' : ''}${m.absDiff.toFixed(1)} ${m.unit}${
                          m.pctDiff !== null ? ` (${m.pctDiff >= 0 ? '+' : ''}${m.pctDiff.toFixed(1)} %)` : ''
                        }`
                      : '—'}
                  </span>
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="empty-state">
            <strong>Vyberte dva JSON soubory benchmarku (A a B)</strong>
            <span>Zobrazí se srovnávací tabulka s rozdíly v FPS a milisekundách.</span>
          </div>
        )}

        {(runA || runB) && (
          <div className="inline-group" style={{ marginTop: '12px', flexWrap: 'wrap' }}>
            <input
              type="text"
              className="input"
              placeholder="Název běhu do historie…"
              value={saveLabel}
              onChange={(e) => setSaveLabel(e.target.value)}
            />
            <input
              type="text"
              className="input"
              placeholder="Štítek verze (např. v0.21)…"
              value={saveVersion}
              onChange={(e) => setSaveVersion(e.target.value)}
            />
            {runA && (
              <button type="button" className="btn" onClick={() => void handleSaveRun(runA)}>
                Uložit A do historie
              </button>
            )}
            {runB && (
              <button type="button" className="btn btn-sea" onClick={() => void handleSaveRun(runB)}>
                Uložit B do historie
              </button>
            )}
          </div>
        )}
      </section>

      <section className="glass-card">
        <div className="card-header-row">
          <h2 className="card-title">Historie &amp; trend FPS ({savedRuns.length})</h2>
        </div>

        {chartData.length >= 2 && (
          <svg
            viewBox="0 0 640 160"
            style={{ width: '100%', height: '160px', marginBottom: '12px', background: 'rgba(0,0,0,0.2)', borderRadius: '8px' }}
            aria-label="Trend FPS napříč uloženými benchmarky"
          >
            <polyline
              fill="none"
              stroke="#d98f62"
              strokeWidth="2.5"
              points={chartData
                .map((d, idx) => {
                  const x = 30 + (idx / Math.max(1, chartData.length - 1)) * 580;
                  const y = 135 - ((d.avgFps ?? 0) / maxFps) * 110;
                  return `${x},${y}`;
                })
                .join(' ')}
            />
            <polyline
              fill="none"
              stroke="#83b9b2"
              strokeWidth="2"
              strokeDasharray="4 3"
              points={chartData
                .map((d, idx) => {
                  const x = 30 + (idx / Math.max(1, chartData.length - 1)) * 580;
                  const y = 135 - ((d.low1 ?? 0) / maxFps) * 110;
                  return `${x},${y}`;
                })
                .join(' ')}
            />
          </svg>
        )}

        {savedRuns.length === 0 ? (
          <div className="empty-state">
            <strong>Zatím nejsou uložené žádné běhy</strong>
            <span>Načtěte JSON benchmark výše a uložte ho do historie.</span>
          </div>
        ) : (
          <div className="item-list">
            {savedRuns.map((run) => {
              const m = parseBenchmarkMetrics(run.data);
              return (
                <div key={run.id} className="list-row">
                  <div className="list-row-main">
                    <div className="list-row-title">
                      <span>{run.label}</span>
                      {run.versionTag && <span className="badge badge-sea">{run.versionTag}</span>}
                      {m.avgFps !== null && <span className="badge">{m.avgFps.toFixed(1)} FPS</span>}
                      {m.onePercentLow !== null && <span className="badge">1% low: {m.onePercentLow.toFixed(1)}</span>}
                    </div>
                    <div className="list-row-sub">
                      <span>Uloženo: {run.savedAt}</span>
                    </div>
                  </div>
                  <div className="list-row-actions">
                    <button
                      type="button"
                      className="btn"
                      onClick={() => setRunA({ name: run.label, data: run.data })}
                    >
                      Porovnat jako A
                    </button>
                    <button
                      type="button"
                      className="btn"
                      onClick={() => setRunB({ name: run.label, data: run.data })}
                    >
                      Porovnat jako B
                    </button>
                    <button
                      type="button"
                      className="btn btn-danger"
                      onClick={() => void handleDeleteSaved(run.id)}
                    >
                      Smazat
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </>
  );
}
