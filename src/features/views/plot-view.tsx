import type { ValueInfo } from "@/features/assistant/explain/types";
import { Hint } from "./hint";
import { numberIn, sparkline } from "./plot";

export interface RunHistory {
  run: number;
  values: ValueInfo[];
}

/** Thonny's Plotter: the chartable top-level numbers, one sparkline per name. */
export function PlotView({ history }: { history: RunHistory[] }) {
  const chartable = new Map<string, number[]>();
  for (const { values } of history) {
    for (const value of values) {
      const number = numberIn(value.repr);
      if (number !== null) {
        const series = chartable.get(value.name) ?? [];
        series.push(number);
        chartable.set(value.name, series);
      }
    }
  }
  return (
    <div aria-label="Plotter" className="min-h-0 flex-1 overflow-auto p-2">
      {chartable.size === 0 ? (
        <Hint>Run a program whose top-level numbers change, and each run adds a point.</Hint>
      ) : (
        [...chartable.entries()].map(([name, series]) => (
          <figure key={name} className="border-b py-2 last:border-b-0">
            <figcaption className="flex items-baseline justify-between">
              <span className="font-mono text-sm text-primary">{name}</span>
              <span className="font-mono text-xs text-muted-foreground">
                runs 1–{series.length}
              </span>
            </figcaption>
            <svg
              viewBox="0 0 200 40"
              className="w-full"
              preserveAspectRatio="none"
              role="img"
              aria-label={`${name} across ${series.length} runs`}
            >
              <polyline
                points={sparkline(series)}
                fill="none"
                stroke="currentColor"
                className="text-primary"
                strokeWidth="1.5"
              />
              {series.map((value, index) => (
                <circle
                  key={index}
                  cx={series.length > 1 ? (index / (series.length - 1)) * 200 : 100}
                  cy={40 - pointY(value, series)}
                  r="2"
                  className="fill-primary"
                />
              ))}
            </svg>
          </figure>
        ))
      )}
    </div>
  );
}

/** Where one value sits on the 40px-tall plot, matching `sparkline`'s scaling. */
function pointY(value: number, series: number[]): number {
  const min = Math.min(...series);
  const max = Math.max(...series);
  if (min === max) return 20;
  return 2 + ((value - min) / (max - min)) * (40 - 4);
}
