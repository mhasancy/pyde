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
  const activeDef = openDefs.find((def) => def.id === active);
  return (
    <aside aria-label="Views" className="app-chrome flex h-full min-h-0 items-stretch">
      <Toolbar.Root
        orientation="vertical"
        loop
        aria-label="View buttons"
        className="flex w-8 shrink-0 flex-col items-center gap-1 border-r pt-1 pb-2"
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
              "flex size-6 items-center justify-center rounded-lg outline-none transition-colors focus-visible:bg-accent focus-visible:text-accent-foreground",
              def.id === active
                ? "bg-control text-primary shadow-(--shadow-control)"
                : "hover:bg-accent",
            )}
          >
            <def.icon className="size-4" aria-hidden="true" />
          </Toolbar.Button>
        ))}
      </Toolbar.Root>
      <div key={active} className="panel-reveal flex min-h-0 min-w-0 flex-1 flex-col">
        {activeDef && (
          <header className="flex h-8 shrink-0 items-center gap-2 border-b px-3">
            <activeDef.icon className="size-4 text-primary" aria-hidden="true" />
            <h2 className="text-sm font-medium">{activeDef.label}</h2>
          </header>
        )}
        <div className="flex min-h-0 flex-1 flex-col overflow-auto">{children}</div>
      </div>
    </aside>
  );
}
