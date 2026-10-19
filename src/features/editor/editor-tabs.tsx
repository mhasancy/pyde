import { FileCodeIcon, XIcon } from "lucide-react";
import { useRef, type KeyboardEvent } from "react";
import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";
import { tabIndexForKey } from "./tab-navigation";

export interface EditorTab {
  id: number;
  name: string;
  dirty: boolean;
}

interface EditorTabsProps {
  tabs: EditorTab[];
  activeId: number;
  onSelect: (id: number) => void;
  onClose: (id: number) => void;
}

/** Thonny-style tab strip: one tab per open file, the active one attached to the editor. */
export function EditorTabs({ tabs, activeId, onSelect, onClose }: EditorTabsProps) {
  const listRef = useRef<HTMLDivElement>(null);

  // Left/Right move between tabs like in browsers, wrapping around. Only the selected tab and
  // its close button are stops in the tab order.
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const index = tabs.findIndex((tab) => tab.id === activeId);
    const nextIndex = tabIndexForKey(event.key, index, tabs.length);
    if (nextIndex === null || (event.target as HTMLElement).getAttribute("role") !== "tab") return;
    event.preventDefault();
    const next = tabs[nextIndex]!;
    onSelect(next.id);
    listRef.current?.querySelector<HTMLElement>(`[data-tab-id="${next.id}"]`)?.focus();
  };

  return (
    <div
      ref={listRef}
      role="tablist"
      aria-label="Open files"
      onKeyDown={onKeyDown}
      className="flex h-9 shrink-0 items-center gap-1 overflow-x-auto border-b bg-card px-2"
    >
      {tabs.map((tab) => {
        const selected = tab.id === activeId;
        return (
          <div
            key={tab.id}
            className={cn(
              "flex h-7 max-w-64 min-w-0 shrink-0 items-center rounded-md pr-0.5 pl-1 text-sm",
              selected
                ? "bg-background shadow-xs ring-1 ring-foreground/10"
                : "hover:bg-foreground/5",
            )}
          >
            <button
              type="button"
              role="tab"
              aria-selected={selected}
              aria-controls={`editor-panel-${tab.id}`}
              id={`editor-tab-${tab.id}`}
              aria-label={`${tab.name}${tab.dirty ? ", unsaved changes" : ""}`}
              tabIndex={selected ? 0 : -1}
              data-tab-id={tab.id}
              onClick={(event) => {
                onSelect(tab.id);
                // A real mouse click releases focus so the editor can take it (typing starts right
                // away); keyboard activation (detail 0) keeps focus on the tab for arrow keys.
                if (event.detail > 0) event.currentTarget.blur();
              }}
              className={cn(
                "flex h-full min-w-0 items-center gap-2 py-1 pl-2 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring/50",
                !selected && "text-muted-foreground",
              )}
            >
              <FileCodeIcon aria-hidden="true" className="size-3.5 shrink-0" />
              <span className="truncate" title={tab.name}>
                {tab.name}
              </span>
              {tab.dirty && (
                <span
                  aria-label="Unsaved changes"
                  title="Unsaved changes"
                  className="size-1.5 shrink-0 rounded-full bg-primary"
                />
              )}
            </button>
            {selected && (
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button
                    variant="ghost"
                    size="icon-xs"
                    aria-label={`Close ${tab.name}`}
                    onClick={() => onClose(tab.id)}
                  >
                    <XIcon />
                  </Button>
                </TooltipTrigger>
                <TooltipContent>Close file</TooltipContent>
              </Tooltip>
            )}
          </div>
        );
      })}
    </div>
  );
}
