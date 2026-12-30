import test from 'node:test';
import assert from 'node:assert/strict';
import { SpeedMeter, formatDuration, formatTransfer } from './transfer.ts';

const MB = 1024 * 1024;
test('speed is what really arrived within the last seconds', () => {
  const meter = new SpeedMeter(3000);
  assert.equal(meter.speed(0), null);
  meter.add(0, 0);
  assert.equal(meter.speed(50), null);
  for (let i = 1; i <= 10; i++) meter.add(i * MB, i * 500);
  assert.equal(meter.speed(5000), 2 * MB);
  for (let i = 1; i <= 10; i++) meter.add(10 * MB + i * 4 * MB, 5000 + i * 500);
  assert.equal(meter.speed(10000), 8 * MB);
});
test('a stalled transfer shows no old speed', () => {
  const meter = new SpeedMeter(3000);
  meter.add(0, 0);
  meter.add(MB, 1000);
  assert.equal(meter.speed(1500), MB);
  assert.equal(meter.speed(4500), 0);
  assert.match(formatTransfer(MB, 4 * MB, 0), /čekám na data$/);
});
test('a new download starts to measure again', () => {
  const meter = new SpeedMeter();
  meter.add(0, 0);
  meter.add(50 * MB, 1000);
  meter.add(0, 1200);
  assert.equal(meter.speed(1200), null);
});
test('text shows progress, amount, speed and time that is left', () => {
  assert.equal(formatTransfer(12 * MB, 24 * MB, 4 * MB), '50 % · 12,0 / 24,0 MB · 4,0 MB/s · zbývá 3 s');
  assert.equal(formatTransfer(12 * MB, null, 4 * MB), '12,0 MB · 4,0 MB/s');
  assert.equal(formatTransfer(MB, 2 * MB, null), '50 % · 1,0 / 2,0 MB');
  assert.equal(formatTransfer(MB, 2 * MB, 20 * 1024), '50 % · 1,0 / 2,0 MB · 20 kB/s · zbývá 51 s');
  assert.equal(formatDuration(125), '2 min 5 s');
  assert.equal(formatDuration(7320), '2 h 2 min');
});
