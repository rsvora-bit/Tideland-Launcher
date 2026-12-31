import { useState } from 'react';
import { chartScale } from '../utils/benchmarkChart';

export interface ChartRun {
  id: string;
  label: string;
  savedAt: string;
  avgFps: number | null;
  low1: number | null;
}

const WIDTH = 720;
const HEIGHT = 230;
const LEFT = 44;
const RIGHT = 74;
const TOP = 14;
const BOTTOM = 30;
const SERIES = [
  { key: 'avgFps', name: 'Průměr', color: '#c2784b' },
  { key: 'low1', name: '1% low', color: '#1fa094' },
] as const;

/** Runs in the order they were saved. A run without a value leaves a gap instead of a zero. */
export function BenchmarkChart({ runs }: { runs: readonly ChartRun[] }) {
  const [hover, setHover] = useState<number | null>(null);
  const { max, ticks } = chartScale(runs.flatMap((run) => [run.avgFps ?? 0, run.low1 ?? 0]));
  const x = (index: number) => LEFT + (index / Math.max(1, runs.length - 1)) * (WIDTH - LEFT - RIGHT);
  const y = (fps: number) => HEIGHT - BOTTOM - (fps / max) * (HEIGHT - TOP - BOTTOM);
  const shown = hover !== null ? runs[hover] : undefined;
  const lastLabels = SERIES.map((series) => {
    const index = runs.reduce((last, run, at) => (run[series.key] !== null ? at : last), -1);
    return index < 0 ? null : { ...series, index, value: runs[index]![series.key]! };
  });
  const gap = lastLabels[0] && lastLabels[1] ? y(lastLabels[1].value) - y(lastLabels[0].value) : 99;

  return (
    <div className="fps-chart">
      <div className="inline-group" aria-hidden="true">
        {SERIES.map((series) => (
          <span key={series.key} className="field-hint inline-group">
            <i style={{ background: series.color }} /> {series.name}
          </span>
        ))}
        <span className="field-hint">FPS, od nejstaršího běhu</span>
      </div>
      <svg
        viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
        role="img"
        tabIndex={0}
        aria-label={`Vývoj FPS v ${runs.length} uložených bězích. Hodnoty jsou i v seznamu pod grafem. Šipkami projdeš jednotlivé běhy.`}
        onPointerMove={(event) => {
          const box = event.currentTarget.getBoundingClientRect();
          const at = ((event.clientX - box.left) / box.width) * WIDTH;
          const step = (WIDTH - LEFT - RIGHT) / Math.max(1, runs.length - 1);
          setHover(Math.min(runs.length - 1, Math.max(0, Math.round((at - LEFT) / step))));
        }}
        onPointerLeave={() => setHover(null)}
        onBlur={() => setHover(null)}
        onKeyDown={(event) => {
          const move = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0;
          if (!move) return;
          event.preventDefault();
          setHover((now) => Math.min(runs.length - 1, Math.max(0, now === null ? (move > 0 ? 0 : runs.length - 1) : now + move)));
        }}
      >
        {ticks.map((tick) => (
          <g key={tick}>
            <line x1={LEFT} x2={WIDTH - RIGHT} y1={y(tick)} y2={y(tick)} className="fps-grid" />
            <text x={LEFT - 8} y={y(tick) + 4} textAnchor="end">{tick}</text>
          </g>
        ))}
        {[0, runs.length - 1].map((index) => (
          <text key={index} x={x(index)} y={HEIGHT - 8} textAnchor={index === 0 ? 'start' : 'end'}>
            {runs[index]!.savedAt.slice(0, 10)}
          </text>
        ))}
        {hover !== null && <line x1={x(hover)} x2={x(hover)} y1={TOP} y2={HEIGHT - BOTTOM} className="fps-cross" />}
        {SERIES.map((series) => {
          let pen = 'M';
          const path = runs
            .map((run, index) => {
              const value = run[series.key];
              if (value === null) {
                pen = 'M';
                return '';
              }
              const part = `${pen}${x(index)} ${y(value)}`;
              pen = 'L';
              return part;
            })
            .join('');
          return (
            <g key={series.key}>
              <path d={path} fill="none" stroke={series.color} strokeWidth="2" strokeLinejoin="round" />
              {runs.map((run, index) => {
                const value = run[series.key];
                return value === null ? null : (
                  <circle key={run.id} cx={x(index)} cy={y(value)} r={hover === index ? 5.5 : 4} fill={series.color} stroke="#0a1311" strokeWidth="2" />
                );
              })}
            </g>
          );
        })}
        {lastLabels.map((label, order) =>
          label ? (
            <text key={label.key} x={x(label.index) + 10} y={y(label.value) + 4 + (gap < 16 ? (order ? 8 : -8) : 0)} className="fps-value">
              {label.value.toFixed(0)} {order ? 'low' : 'FPS'}
            </text>
          ) : null
        )}
      </svg>
      {shown && hover !== null && (
        <div className="fps-tip" role="status" style={{ left: `${(x(hover) / WIDTH) * 100}%`, transform: `translateX(${hover > (runs.length - 1) / 2 ? '-104%' : '4%'})` }}>
          <strong>{shown.label}</strong>
          <span>{shown.savedAt}</span>
          {SERIES.map((series) => (
            <span key={series.key}>
              {series.name}: <b>{shown[series.key] !== null ? `${shown[series.key]!.toFixed(1)} FPS` : 'není v souboru'}</b>
            </span>
          ))}
        </div>
      )}
    </div>
  );
}
