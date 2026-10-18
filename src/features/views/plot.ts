/** Plotter view helpers: the numbers a program's final values can chart. */

/**
 * The number hidden in a value's text, if there is one. `describe()` in the
 * runner renders plain values honestly ("3", "2.5"), anything else (lists,
 * strings, "True") is not chartable and answers null.
 */
export function numberIn(value: string): number | null {
  if (!/^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/.test(value.trim())) return null;
  const n = Number(value);
  return Number.isFinite(n) ? n : null;
}

/** An SVG `points` string over `size`, y flipped so up means bigger. */
export function sparkline(values: number[], width = 200, height = 40): string {
  if (values.length === 0) return "";
  const min = Math.min(...values);
  const max = Math.max(...values);
  if (values.length === 1 || min === max) {
    const midY = height / 2;
    return values.map((_, i) => point(i, values.length, midY, width)).join(" ");
  }
  const step = values.length > 1 ? width / (values.length - 1) : 0;
  return values
    .map((v, i) => {
      const y = height - 2 - ((v - min) / (max - min)) * (height - 4);
      return `${i * step},${y.toFixed(2)}`;
    })
    .join(" ");
}

function point(i: number, count: number, y: number, width: number): string {
  const x = count > 1 ? (i / (count - 1)) * width : width / 2;
  return `${x.toFixed(2)},${y.toFixed(2)}`;
}
