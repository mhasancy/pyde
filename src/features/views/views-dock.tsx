import { VIEW_DEFS } from "./view-defs";
import { cn } from "@/lib/utils";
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
    <aside aria-label="Views" className="flex h-full min-h-0 items-stretch bg-sidebar">
      <nav aria-label="View buttons" className="flex w-9 shrink-0 flex-col gap-0.5 border-r py-1">
        {openDefs.map((def) => (
          <button
            key={def.id}
            type="button"
            title={def.label}
            aria-label={def.label}
            aria-pressed={def.id === active}
            onClick={() => onActivate(def.id)}
            className={cn(
              "flex size-8 items-center justify-center rounded-md hover:bg-accent",
              def.id === active && "bg-accent text-primary",
            )}
          >
            <def.icon className="size-4" aria-hidden="true" />
          </button>
        ))}
      </nav>
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">{children}</div>
    </aside>
  );
}
