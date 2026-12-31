import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/**
 * Pictures of the Windows installers, drawn by this script alone: an island at dusk in the colours of the launcher.
 * NSIS wants a 164 × 314 sidebar and a 150 × 57 header, MSI a 493 × 312 dialog and a 493 × 58 banner. All are 24-bit BMP files.
 */
const output = fileURLToPath(new URL('../src-tauri/target/installer-art/', import.meta.url));
mkdirSync(output, { recursive: true });

const SAMPLES = 4;
const COPPER = [236, 164, 112];
const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const smooth = (a, b, v) => {
  const t = clamp((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const hash = (n) => {
  const v = Math.sin(n * 127.1 + 311.7) * 43758.5453;
  return v - Math.floor(v);
};
/** Ragged outline of a ridge, about 0 to 1. */
const ridge = (x, seed) => {
  let sum = 0;
  let size = 0.5;
  for (let octave = 0, f = 2.3; octave < 5; octave++, f *= 2.1, size *= 0.5) {
    const at = x * f + seed * 17.3;
    const i = Math.floor(at);
    sum += (hash(i + octave * 57) * (1 - (at - i)) + hash(i + 1 + octave * 57) * (at - i)) * size;
  }
  return sum;
};
const segment = (x, y, ax, ay, bx, by) => {
  const dx = bx - ax;
  const dy = by - ay;
  const t = clamp(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy));
  return Math.hypot(x - ax - t * dx, y - ay - t * dy);
};

/** The mark of the launcher: a roof over two waves. Coordinates reach from -1 to 1. */
const mark = (x, y) => {
  const lines = [[-0.86, 0.25, 0, -0.8], [0, -0.8, 0.86, 0.25], [-0.47, 0.2, 0, -0.32], [0, -0.32, 0.47, 0.2]];
  if (lines.some((l) => segment(x, y, ...l) < 0.075)) return true;
  return [0.48, 0.79].some((level) => Math.abs(x) < 0.94 && Math.abs(y - level - 0.105 * Math.sin(x * 4.5)) < 0.07);
};

/** Letters of the name as strokes in a box 0..1 wide and 0..1.5 high. */
const LETTERS = {
  T: [[0, 0, 1, 0], [0.5, 0, 0.5, 1.5]],
  I: [[0.5, 0, 0.5, 1.5]],
  D: [[0, 0, 0, 1.5], [0, 0, 0.6, 0], [0.6, 0, 0.95, 0.35], [0.95, 0.35, 0.95, 1.15], [0.95, 1.15, 0.6, 1.5], [0.6, 1.5, 0, 1.5]],
  E: [[0, 0, 0, 1.5], [0, 0, 0.9, 0], [0, 0.72, 0.75, 0.72], [0, 1.5, 0.9, 1.5]],
  L: [[0, 0, 0, 1.5], [0, 1.5, 0.9, 1.5]],
  A: [[0, 1.5, 0.5, 0], [0.5, 0, 1, 1.5], [0.2, 1, 0.8, 1]],
  N: [[0, 1.5, 0, 0], [0, 0, 0.95, 1.5], [0.95, 1.5, 0.95, 0]],
};
const NAME = [...'TIDELAND'].map((c) => ({ strokes: LETTERS[c], wide: c === 'I' ? 0.45 : 1, shift: c === 'I' ? -0.27 : 0 }));
const NAME_WIDE = NAME.reduce((sum, l) => sum + l.wide + 0.42, -0.42);
/** `x`, `y` in letter widths from the upper left corner of the name. */
const name = (x, y) => {
  if (y < -0.2 || y > 1.7) return false;
  let left = 0;
  for (const l of NAME) {
    if (x > left - 0.2 && x < left + l.wide + 0.2 && l.strokes.some((s) => segment(x - left - l.shift, y, ...s) < 0.12)) return true;
    left += l.wide + 0.42;
  }
  return false;
};

/** Sky, far mountains, the sea with the way of the sun, and a shore with pines. `u` 0..1 across, `v` 0..1 down, `aspect` width by height. */
function scene(u, v, aspect) {
  const x = u * aspect;
  const horizon = 0.66;
  const sun = { x: aspect * 0.62, y: 0.6 };
  const glow = Math.max(0, 1 - Math.hypot((x - sun.x) * 0.9, v - sun.y) * 1.9);
  let colour = mix([9, 22, 27], [31, 62, 66], smooth(0, horizon, v));
  colour = mix(colour, [206, 124, 78], glow ** 2 * 0.72);
  if (Math.hypot(x - sun.x, v - sun.y) < 0.036) colour = [250, 203, 150];
  if (v < 0.4 && hash(Math.floor(u * 90) + Math.floor(v * 170) * 131) > 0.994) colour = mix(colour, [200, 220, 215], 0.45 * (1 - v / 0.4));
  if (v > horizon - 0.02 - ridge(x * 1.4, 3) * 0.16) colour = mix([42, 76, 80], [130, 98, 78], glow * 0.55);
  if (v > horizon - ridge(x * 1.9 + 4, 8) * 0.095) colour = mix([22, 48, 52], [82, 66, 56], glow * 0.45);
  if (v > horizon) {
    const depth = (v - horizon) / (1 - horizon);
    colour = mix([26, 58, 62], [8, 24, 29], smooth(0, 0.8, depth));
    const wave = Math.sin(v * 420 / (1 + depth * 2.4) + Math.sin(x * 9 + v * 60) * 1.4);
    const way = Math.max(0, 1 - Math.abs(x - sun.x) / (0.045 + depth * 0.16));
    colour = mix(colour, [228, 146, 96], way * (0.32 + 0.5 * Math.max(0, wave)) * (1 - depth * 0.7));
    if (wave > 0.86) colour = mix(colour, [70, 108, 108], 0.18);
  }
  // The shore in front falls from the left to the right; pines stand on it.
  const shore = 0.8 + u * 0.13 - ridge(x * 2 + 2, 21) * 0.05;
  let land = v > shore;
  for (let i = 0; i < 9 && !land; i++) {
    const at = (0.03 + i * 0.085 + hash(i) * 0.03) * aspect;
    const foot = 0.8 + (at / aspect) * 0.13 + 0.01;
    const tall = (0.17 - i * 0.012) * (0.75 + hash(i + 40) * 0.4);
    const up = (foot - v) / tall;
    if (up < 0 || up > 1) continue;
    const branch = (1 - up) * tall * 0.3 * (0.62 + 0.38 * (1 - ((up * 7) % 1)));
    land = Math.abs(x - at) < Math.max(0.0022, up < 0.1 ? 0.004 : branch);
  }
  return land ? mix([5, 14, 16], [12, 26, 27], smooth(shore, 1, v)) : colour;
}

function picture(width, height, paint) {
  const stride = (width * 3 + 3) & ~3;
  const pixels = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const sum = [0, 0, 0];
      for (let a = 0; a < SAMPLES; a++) {
        for (let b = 0; b < SAMPLES; b++) {
          const c = paint(x + (a + 0.5) / SAMPLES, y + (b + 0.5) / SAMPLES);
          for (let k = 0; k < 3; k++) sum[k] += c[k];
        }
      }
      const at = (height - 1 - y) * stride + x * 3;
      for (let k = 0; k < 3; k++) pixels[at + 2 - k] = clamp(Math.round(sum[k] / SAMPLES ** 2), 0, 255);
    }
  }
  const header = Buffer.alloc(54);
  header.write('BM');
  header.writeUInt32LE(54 + pixels.length, 2);
  header.writeUInt32LE(54, 10);
  header.writeUInt32LE(40, 14);
  header.writeInt32LE(width, 18);
  header.writeInt32LE(height, 22);
  header.writeUInt16LE(1, 26);
  header.writeUInt16LE(24, 28);
  header.writeUInt32LE(pixels.length, 34);
  return Buffer.concat([header, pixels]);
}

/** Mark and name above the landscape, `width` wide. */
const side = (width, height) => (x, y) => {
  const middle = width / 2;
  if (mark((x - middle) / 27, (y - height * 0.17) / 27)) return COPPER;
  const letter = 116 / NAME_WIDE;
  if (name((x - middle + 58) / letter, (y - height * 0.305) / letter)) return [236, 232, 220];
  return scene(x / width, y / height, width / height);
};
/** A band whose picture fades into the white side where the installer writes its text. */
const band = (width, height, from) => (x, y) => {
  if (mark((x - width + 30) / 17, (y - height * 0.5) / 17)) return COPPER;
  const u = (x - from) / (width - from);
  const colour = scene(0.35 + u * 0.65, 0.34 + (y / height) * 0.5, 1.7);
  return mix([255, 255, 255], colour, smooth(0, 0.42, u));
};

/** NSIS puts the header on the left and its text on the right, so there the picture fades the other way. */
const header = (width, height) => (x, y) => {
  if (mark((x - 30) / 17, (y - height * 0.5) / 17)) return COPPER;
  const colour = scene(0.35 + (x / width) * 0.65, 0.34 + (y / height) * 0.5, 1.7);
  return mix(colour, [255, 255, 255], smooth(0.5, 0.98, x / width));
};

const sidebar = side(164, 314);
const dialog = side(164, 312);
writeFileSync(`${output}/sidebar.bmp`, picture(164, 314, sidebar));
writeFileSync(`${output}/header.bmp`, picture(150, 57, header(150, 57)));
writeFileSync(`${output}/dialog.bmp`, picture(493, 312, (x, y) => (x < 164 ? dialog(x, y) : [255, 255, 255])));
writeFileSync(`${output}/banner.bmp`, picture(493, 58, band(493, 58, 330)));
