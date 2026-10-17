import { isTauri } from "@tauri-apps/api/core";
import { browserBackend } from "./browser";
import { desktopBackend } from "./desktop";

export type * from "./types";

/** The desktop (Tauri) backend, or a stand-in when the UI runs in a plain browser. */
export const backend = isTauri() ? desktopBackend : browserBackend;
