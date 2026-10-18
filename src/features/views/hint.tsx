import type { LucideIcon } from "lucide-react";

/** The quiet note a view shows when it has nothing yet. Plain words only. */
export function Hint({ children }: { children: React.ReactNode }) {
  return <p className="p-2 text-sm text-muted-foreground">{children}</p>;
}

export interface ViewDef {
  id: ViewId;
  label: string;
  icon: LucideIcon;
}

export type ViewId =
  | "assistant"
  | "files"
  | "heap"
  | "notes"
  | "birdseye"
  | "inspector"
  | "outline"
  | "tree"
  | "todo"
  | "exception"
  | "stack"
  | "variables"
  | "args"
  | "plotter";
