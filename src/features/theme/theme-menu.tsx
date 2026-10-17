import { CheckIcon, PaletteIcon } from "lucide-react";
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
  FLAVORS,
  accentLabel,
  colorHex,
  flavorLabel,
  type AccentName,
  type FlavorName,
} from "./themes";

export function ThemeMenu() {
  const { theme, setTheme } = useTheme();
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
        <DropdownMenuLabel>Catppuccin flavor</DropdownMenuLabel>
        <DropdownMenuRadioGroup
          value={theme.flavor}
          onValueChange={(flavor) => setTheme({ ...theme, flavor: flavor as FlavorName })}
        >
          {FLAVORS.map((flavor) => (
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
                    onClick={() => setTheme({ ...theme, accent })}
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
