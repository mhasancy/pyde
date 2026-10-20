import "@fontsource-variable/jetbrains-mono";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { ThemeProvider } from "@/features/theme/theme-provider";
import {
  applyTheme,
  loadThemeChoice,
  resolveTheme,
  systemPrefersDark,
} from "@/features/theme/themes";
import { backend } from "@/lib/backend";
import { IS_MAC } from "@/lib/platform";
import { loadSettings } from "@/lib/settings";
import App from "./App";
import { SettingsWindow } from "@/features/workspace/settings-window";
import "./index.css";

// Apply the saved appearance before the first paint.
applyTheme(resolveTheme(loadThemeChoice(), systemPrefersDark()));
document.documentElement.dataset.platform = IS_MAC
  ? "macos"
  : /Win/.test(navigator.platform)
    ? "windows"
    : "linux";
document.documentElement.dataset.backend = backend.kind;
document.documentElement.style.fontSize = `${(loadSettings().uiScale / 100) * 16}px`;

// Hide the webview's browser menu (Back/Refresh/Save as/Print); keep it in text fields for copy/paste.
if (backend.kind === "desktop") {
  document.addEventListener("contextmenu", (e) => {
    if (!(e.target as Element).closest("input, textarea, [contenteditable], .cm-editor")) {
      e.preventDefault();
    }
  });
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ThemeProvider>
      <TooltipProvider delayDuration={400}>
        {new URLSearchParams(window.location.search).get("window") === "settings" ? (
          <SettingsWindow />
        ) : (
          <App />
        )}
        <Toaster position="bottom-right" />
      </TooltipProvider>
    </ThemeProvider>
  </StrictMode>,
);

// The window starts hidden (tauri.conf.json `visible: false`); show it once the themed UI has
// painted, so a light-theme learner never sees a dark flash. Rust shows it anyway after a few
// seconds if this never runs.
requestAnimationFrame(() => requestAnimationFrame(() => void backend.showWindow()));
