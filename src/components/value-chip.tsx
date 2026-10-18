import type { ValueInfo } from "@/features/assistant/explain/types";

/** A `name = repr` pill for one program value; shared by the debug bar and the bird's-eye trace. */
export function ValueChip({ value }: { value: ValueInfo }) {
  return (
    <code
      className="shrink-0 rounded bg-muted px-1.5 text-xs"
      aria-label={`${value.name} is ${value.repr}`}
    >
      {value.name} = {value.repr}
    </code>
  );
}
