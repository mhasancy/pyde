import { useEffect, useState } from "react";
import { backend } from "@/lib/backend";
import { useSettings } from "@/lib/use-settings";
import { PreferencesContent } from "./preferences-dialog";
import { WindowControls } from "./window-controls";

export function SettingsWindow() {
  const { settings, updateSettings } = useSettings();
  const [python, setPython] = useState<string | null>(null);
  useEffect(() => {
    void backend.detectPython(settings.pythonPath).then(
      (info) => setPython(info.version),
      () => setPython(null),
    );
  }, [settings.pythonPath]);
  useEffect(() => {
    const close = (event: KeyboardEvent) => {
      if (event.key === "Escape" || ((event.metaKey || event.ctrlKey) && event.key === "w")) {
        event.preventDefault();
        void backend.closeWindow();
      }
    };
    window.addEventListener("keydown", close);
    return () => window.removeEventListener("keydown", close);
  }, []);
  return (
    <main className="flex h-screen flex-col bg-background text-foreground">
      <header
        data-titlebar
        data-tauri-drag-region="deep"
        className="flex min-h-11 shrink-0 items-center gap-3 border-b bg-card px-4"
      >
        <WindowControls utility />
        <h1 data-tauri-drag-region="deep" className="flex-1 text-center text-sm font-semibold">
          Settings
        </h1>
        <span className="w-16" aria-hidden="true" />
      </header>
      <div className="min-h-0 flex-1 space-y-5 overflow-y-auto p-5 text-sm">
        <p className="text-muted-foreground">
          Changes take effect right away and stay for next time.
        </p>
        <PreferencesContent
          settings={settings}
          onChange={updateSettings}
          detectedPython={python}
          onClose={() => void backend.closeWindow()}
        />
      </div>
    </main>
  );
}
