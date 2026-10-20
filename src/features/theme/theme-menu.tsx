import { Fragment } from "react";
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
  LIGHT_FLAVORS,
  MODES,
  MODE_LABELS,
  accentLabel,
  accentHex,
  colorHex,
  isDark,
  flavorLabel,
  type Accent,
  type Flavor,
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
            <Button variant="ghost" size="icon-sm" aria-label="Theme">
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
        {(
          [
            ["light", "Light theme", LIGHT_FLAVORS],
            ["dark", "Dark theme", DARK_FLAVORS],
          ] as const
        )
          // Only the palette the app is showing now; System follows the OS.
          .filter(([key]) => key === (isDark(theme.flavor) ? "dark" : "light"))
          .map(([key, label, list]) => (
            <Fragment key={key}>
              <DropdownMenuLabel>{label}</DropdownMenuLabel>
              <DropdownMenuRadioGroup
                value={choice[key]}
                onValueChange={(flavor) => setChoice({ ...choice, [key]: flavor as Flavor })}
              >
                {list.map((flavor) => (
                  <DropdownMenuRadioItem key={flavor} value={flavor}>
                    <span
                      aria-hidden
                      className="size-4 rounded-full border border-foreground/25"
                      style={{ background: colorHex(flavor, "base") }}
                    />
                    {flavorLabel(flavor)}
                  </DropdownMenuRadioItem>
                ))}
              </DropdownMenuRadioGroup>
              <DropdownMenuSeparator />
            </Fragment>
          ))}
        <DropdownMenuLabel>Accent · {accentLabel(theme.accent)}</DropdownMenuLabel>
        <div
          role="radiogroup"
          aria-label="Accent color"
          className="grid grid-cols-5 justify-items-center gap-2 px-2 pb-2"
          // Arrow keys move through the swatches; only the selected one is a Tab stop.
          onKeyDown={(event) => {
            const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
            if (!step) return;
            event.preventDefault();
            event.stopPropagation();
            const next =
              ACCENTS[(ACCENTS.indexOf(theme.accent) + step + ACCENTS.length) % ACCENTS.length];
            if (!next) return;
            setChoice({ ...choice, accent: next });
            event.currentTarget
              .querySelectorAll<HTMLElement>('[role="radio"]')
              [ACCENTS.indexOf(next)]?.focus();
          }}
        >
          {ACCENTS.map((accent: Accent) => {
            const selected = theme.accent === accent;
            return (
              <Tooltip key={accent}>
                <TooltipTrigger asChild>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={selected}
                    aria-label={accentLabel(accent)}
                    tabIndex={selected ? 0 : -1}
                    onClick={() => setChoice({ ...choice, accent })}
                    className={cn(
                      "flex size-7 items-center justify-center rounded-full outline-none transition-transform",
                      "hover:scale-110 outline-none focus-visible:bg-accent focus-visible:text-accent-foreground",
                      selected && "ring-2 ring-foreground/60 ring-offset-2 ring-offset-popover",
                    )}
                    style={{ background: accentHex(theme.flavor, accent) }}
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
