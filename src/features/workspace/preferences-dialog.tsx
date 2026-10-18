import { CheckIcon } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { accentLabel, flavorLabel } from "@/features/theme/themes";
import { ACCENTS, FLAVORS, type AccentName, type FlavorName } from "@/features/theme/themes";
import { useTheme } from "@/features/theme/theme-context";
import { FONT_SIZES } from "@/lib/settings";

const FLAVOR_NOTES: Record<FlavorName, string> = {
  latte: "light",
  frappe: "dim",
  macchiato: "dark",
  mocha: "darkest",
};

/**
 * Tools > Preferences…. Changes apply immediately (they are real settings, not
 * a form), like Thonny's Options dialog. All Catppuccin flavors check both
 * light and dark, so the learner cannot pick a broken combination.
 */
export function PreferencesDialog({
  open,
  onOpenChange,
  fontSize,
  onFontSize,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  fontSize: number;
  onFontSize: (size: number) => void;
}) {
  const { theme, setTheme } = useTheme();
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Preferences</DialogTitle>
          <DialogDescription>
            Changes take effect right away and stay for next time.
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-3">
          <div>
            <p className="mb-1 text-xs text-muted-foreground">Colors, light to dark</p>
            <div className="grid grid-cols-2 gap-1">
              {FLAVORS.map((flavor) => (
                <button
                  key={flavor}
                  type="button"
                  onClick={() => setTheme({ ...theme, flavor })}
                  aria-pressed={theme.flavor === flavor}
                  className="flex items-center justify-between rounded px-2 py-1.5 text-sm hover:bg-accent"
                >
                  <span>
                    {flavorLabel(flavor)}
                    <span className="ml-1 text-xs text-muted-foreground">
                      {FLAVOR_NOTES[flavor]}
                    </span>
                  </span>
                  {theme.flavor === flavor && <CheckIcon className="size-4" />}
                </button>
              ))}
            </div>
          </div>

          <div>
            <p className="mb-1 text-xs text-muted-foreground">Accent color</p>
            <div className="flex flex-wrap gap-1">
              {ACCENTS.map((accent: AccentName) => (
                <button
                  key={accent}
                  type="button"
                  onClick={() => setTheme({ flavor: theme.flavor, accent })}
                  aria-label={`${accentLabel(accent)} accent`}
                  aria-pressed={theme.accent === accent}
                  className={`rounded px-2 py-1 text-xs hover:bg-accent ${
                    theme.accent === accent ? "ring-2 ring-ring" : ""
                  }`}
                >
                  {accentLabel(accent)}
                </button>
              ))}
            </div>
          </div>

          <div>
            <p className="mb-1 text-xs text-muted-foreground">Text size in the editor</p>
            <div className="flex items-center gap-3">
              <Button
                size="sm"
                variant="ghost"
                disabled={fontSize <= FONT_SIZES.min}
                aria-label="Smaller text"
                onClick={() => onFontSize(fontSize - 1)}
              >
                −
              </Button>
              <span className="w-12 text-center tabular-nums">{fontSize}px</span>
              <Button
                size="sm"
                variant="ghost"
                disabled={fontSize >= FONT_SIZES.max}
                aria-label="Bigger text"
                onClick={() => onFontSize(fontSize + 1)}
              >
                +
              </Button>
            </div>
          </div>
        </div>

        <div className="flex justify-end">
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Close
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
