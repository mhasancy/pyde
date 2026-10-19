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
import App from "./App";
import "./index.css";

// Apply the saved Catppuccin theme before the first paint.
applyTheme(resolveTheme(loadThemeChoice(), systemPrefersDark()));

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ThemeProvider>
      <TooltipProvider delayDuration={400}>
        <App />
        <Toaster position="bottom-right" />
      </TooltipProvider>
    </ThemeProvider>
  </StrictMode>,
);

// The window starts hidden (tauri.conf.json `visible: false`); show it once the themed UI has
// painted, so a light-theme learner never sees a dark flash. Rust shows it anyway after a few
// seconds if this never runs.
requestAnimationFrame(() => requestAnimationFrame(() => void backend.showWindow()));
