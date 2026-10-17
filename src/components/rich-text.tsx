import { Fragment } from "react";
import { cn } from "@/lib/utils";

/** Render text where `backtick spans` become inline code. */
export function RichText({ text, className }: { text: string; className?: string }) {
  const parts = text.split(/(`[^`]+`)/g);
  return (
    <span className={className}>
      {parts.map((part, index) =>
        part.length > 2 && part.startsWith("`") && part.endsWith("`") ? (
          <code
            key={index}
            className={cn("rounded bg-muted px-1 py-px font-mono text-[0.92em] text-foreground")}
          >
            {part.slice(1, -1)}
          </code>
        ) : (
          <Fragment key={index}>{part}</Fragment>
        ),
      )}
    </span>
  );
}
