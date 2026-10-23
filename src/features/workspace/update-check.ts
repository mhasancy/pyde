import type { Update } from "@tauri-apps/plugin-updater";
import { toast } from "sonner";
import { APP } from "@/config/about";
import { backend } from "@/lib/backend";
import { errorText } from "@/lib/utils";

/**
 * Looks for a signed release (latest.json on GitHub) and, like VS Code, offers to install it
 * and restart. `quiet` (startup) says nothing unless there is an update.
 */
export async function checkForUpdates(quiet = false): Promise<void> {
  if (backend.kind !== "desktop") {
    if (!quiet) toast(`${APP.name} updates are available in the desktop app`);
    return;
  }
  try {
    const { check } = await import("@tauri-apps/plugin-updater");
    const update = await check();
    if (!update) {
      if (!quiet)
        toast.success(`${APP.name} is up to date`, {
          description: `Version ${await backend.appVersion()}`,
        });
      return;
    }
    toast(`${APP.name} ${update.version} is available`, {
      description: `You have ${update.currentVersion}.`,
      duration: Infinity,
      action: { label: "Install and restart", onClick: () => void install(update) },
    });
  } catch (error) {
    if (quiet) return;
    // A release without latest.json (older builds) reads as "valid release JSON" failing.
    if (/valid release JSON/i.test(errorText(error)))
      toast(`${APP.name} is up to date`, { description: "No newer release has been published." });
    else toast.error("Could not check for updates", { description: errorText(error) });
  }
}

async function install(update: Update) {
  const id = toast.loading("Downloading update…");
  try {
    await update.downloadAndInstall();
    toast.success("Update installed, restarting…", { id });
    const { relaunch } = await import("@tauri-apps/plugin-process");
    await relaunch();
  } catch (error) {
    toast.error("Update failed", { id, description: errorText(error) });
  }
}
