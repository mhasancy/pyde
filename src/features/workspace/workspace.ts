import { VIEW_DEFS } from "@/features/views/view-defs";
import type { ViewId } from "@/features/views/hint";

interface Workspace {
  outputOpen: boolean;
  openViews: ViewId[];
  activeView: ViewId | null;
  /** Output docks on the right and the views at the bottom. */
  swapped: boolean;
}
const DEFAULT_WORKSPACE: Workspace = {
  outputOpen: true,
  openViews: ["assistant"],
  activeView: "assistant",
  swapped: false,
};
const KEY = "pyde.workspace";

export function parseWorkspace(raw: unknown): Workspace {
  if (!raw || typeof raw !== "object") return DEFAULT_WORKSPACE;
  const value = raw as Record<string, unknown>;
  const savedViews = value.openViews;
  const openViews = Array.isArray(savedViews)
    ? VIEW_DEFS.filter((view) => savedViews.includes(view.id)).map((view) => view.id)
    : DEFAULT_WORKSPACE.openViews;
  return {
    outputOpen: typeof value.outputOpen === "boolean" ? value.outputOpen : true,
    openViews,
    activeView: openViews.find((id) => id === value.activeView) ?? openViews[0] ?? null,
    swapped: value.swapped === true,
  };
}

export function loadWorkspace(): Workspace {
  try {
    return parseWorkspace(JSON.parse(localStorage.getItem(KEY) ?? "null"));
  } catch {
    return DEFAULT_WORKSPACE;
  }
}

export function saveWorkspace(value: Workspace): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(value));
  } catch {
    /* The current workspace still works when storage is unavailable. */
  }
}

export const layoutStorage = {
  getItem(key: string) {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  },
  setItem(key: string, value: string) {
    try {
      localStorage.setItem(key, value);
    } catch {
      /* Keep resizing without storage. */
    }
  },
};
