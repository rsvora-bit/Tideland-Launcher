/** Round steps from zero to above the highest value. */
export function chartScale(values: readonly number[]): { max: number; ticks: number[] } {
  const top = Math.max(60, ...values);
  const step = [20, 25, 50, 100, 200, 250, 500, 1000].find((size) => top / size <= 4) ?? Math.ceil(top / 4);
  const count = Math.ceil(top / step);
  return { max: count * step, ticks: Array.from({ length: count + 1 }, (_, i) => i * step) };
}
