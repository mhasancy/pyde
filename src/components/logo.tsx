import { cn } from "@/lib/utils";

/** PyDE mark: a terminal prompt in a rounded tile, drawn with theme colors. */
export function Logo({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 64 64" aria-hidden className={cn("size-6", className)}>
      <rect width="64" height="64" rx="16" fill="var(--primary)" />
      <path
        d="M18 22l12 10-12 10"
        fill="none"
        stroke="var(--primary-foreground)"
        strokeWidth="6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M34 44h13"
        stroke="var(--primary-foreground)"
        strokeWidth="6"
        strokeLinecap="round"
      />
    </svg>
  );
}
