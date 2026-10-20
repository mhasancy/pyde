import { VIEW_DEFS } from "./view-defs";
import { cn } from "@/lib/utils";
import { Toolbar } from "radix-ui";
import type { ViewId } from "./hint";

/**
 * The dock where the right-side views live: a slim icon rail like Thonny's
 * view buttons, and beside it the one view that is "on top".
 */
export function ViewsDock({
  open,
  active,
  onActivate,
  children,
}: {
  open: ViewId[];
  active: ViewId | null;
  onActivate: (id: ViewId) => void;
  children: React.ReactNode;
}) {
  const openDefs = VIEW_DEFS.filter((def) => open.includes(def.id));
  return (
    <aside aria-label="Views" className="app-chrome flex h-full min-h-0 items-stretch">
      <Toolbar.Root
        orientation="vertical"
        loop
        aria-label="View buttons"
        className="flex w-10 shrink-0 flex-col items-center gap-1 border-r py-2"
      >
        {openDefs.map((def) => (
          <Toolbar.Button
            key={def.id}
            type="button"
            title={def.label}
            aria-label={def.label}
            aria-pressed={def.id === active}
            onClick={() => onActivate(def.id)}
            className={cn(
              "flex size-8 items-center justify-center rounded-lg outline-none transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:text-accent-foreground",
              def.id === active && "bg-control text-primary shadow-(--shadow-control)",
            )}
          >
            <def.icon className="size-4" aria-hidden="true" />
          </Toolbar.Button>
        ))}
      </Toolbar.Root>
      <div key={active} className="panel-reveal flex min-h-0 min-w-0 flex-1 flex-col">
        {children}
      </div>
    </aside>
  );
}
