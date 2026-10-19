import { cn } from "@/lib/utils";

/** PyDE mark: the app icon (`assets/app-icon.svg`, copied to `public/pyde.svg`). */
export function Logo({ className }: { className?: string }) {
  return <img src="/pyde.svg" alt="" aria-hidden className={cn("size-6", className)} />;
}
