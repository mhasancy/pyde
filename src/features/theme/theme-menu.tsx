import { CheckIcon, MonitorIcon, MoonIcon, PaletteIcon, SunIcon } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";
import { useTheme } from "./theme-context";
import {
  ACCENTS,
  DARK_FLAVORS,
  MODES,
  MODE_LABELS,
  accentLabel,
  colorHex,
  flavorLabel,
  type AccentName,
  type FlavorName,
  type ThemeMode,
} from "./themes";

const MODE_ICONS = { light: SunIcon, dark: MoonIcon, system: MonitorIcon } as const;

export function ThemeMenu() {
  const { theme, choice, setChoice } = useTheme();
  return (
    <DropdownMenu>
      <Tooltip>
        <TooltipTrigger asChild>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" size="icon" aria-label="Theme">
              <PaletteIcon />
            </Button>
          </DropdownMenuTrigger>
        </TooltipTrigger>
        <TooltipContent>Theme</TooltipContent>
      </Tooltip>
      <DropdownMenuContent align="end" className="w-64">
        <DropdownMenuLabel>Mode</DropdownMenuLabel>
        <DropdownMenuRadioGroup
          value={choice.mode}
          onValueChange={(mode) => setChoice({ ...choice, mode: mode as ThemeMode })}
        >
          {MODES.map((mode) => {
            const Icon = MODE_ICONS[mode];
            return (
              <DropdownMenuRadioItem key={mode} value={mode}>
                <Icon aria-hidden />
                {MODE_LABELS[mode]}
              </DropdownMenuRadioItem>
            );
          })}
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuLabel>Dark colors</DropdownMenuLabel>
        <DropdownMenuRadioGroup
          value={choice.dark}
          onValueChange={(dark) => setChoice({ ...choice, dark: dark as FlavorName })}
        >
          {DARK_FLAVORS.map((flavor) => (
            <DropdownMenuRadioItem key={flavor} value={flavor}>
              <span
                aria-hidden
                className="size-3.5 rounded-full border border-border"
                style={{ background: colorHex(flavor, "base") }}
              />
              {flavorLabel(flavor)}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuLabel>Accent</DropdownMenuLabel>
        <div
          role="radiogroup"
          aria-label="Accent color"
          className="grid grid-cols-7 gap-1.5 px-2 pb-2"
        >
          {ACCENTS.map((accent: AccentName) => {
            const selected = theme.accent === accent;
            return (
              <Tooltip key={accent}>
                <TooltipTrigger asChild>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={selected}
                    aria-label={accentLabel(accent)}
                    onClick={() => setChoice({ ...choice, accent })}
                    className={cn(
                      "flex size-6 items-center justify-center rounded-full outline-none transition-transform",
                      "hover:scale-110 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-popover",
                      selected && "ring-2 ring-foreground/60 ring-offset-2 ring-offset-popover",
                    )}
                    style={{ background: colorHex(theme.flavor, accent) }}
                  >
                    {selected && <CheckIcon className="size-3.5 text-primary-foreground" />}
                  </button>
                </TooltipTrigger>
                <TooltipContent>{accentLabel(accent)}</TooltipContent>
              </Tooltip>
            );
          })}
        </div>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
