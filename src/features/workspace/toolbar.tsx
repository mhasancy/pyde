import {
  FilePlusIcon,
  FolderOpenIcon,
  InfoIcon,
  Loader2Icon,
  PlayIcon,
  SaveIcon,
  SquareIcon,
} from "lucide-react";
import type { ReactNode } from "react";
import { Logo } from "@/components/logo";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { Separator } from "@/components/ui/separator";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { ThemeMenu } from "@/features/theme/theme-menu";
import type { RunState } from "@/features/runner/use-runner";

interface ToolbarProps {
  fileName: string;
  dirty: boolean;
  runState: RunState;
  onNew: () => void;
  onOpen: () => void;
  onSave: () => void;
  onRun: () => void;
  onStop: () => void;
  onAbout: () => void;
}

const MOD =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform) ? "⌘" : "Ctrl";

function IconAction({
  label,
  shortcut,
  onClick,
  children,
}: {
  label: string;
  shortcut?: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button variant="ghost" size="icon" aria-label={label} onClick={onClick}>
          {children}
        </Button>
      </TooltipTrigger>
      <TooltipContent className="flex items-center gap-2">
        {label}
        {shortcut && <Kbd>{shortcut}</Kbd>}
      </TooltipContent>
    </Tooltip>
  );
}

export function Toolbar({
  fileName,
  dirty,
  runState,
  onNew,
  onOpen,
  onSave,
  onRun,
  onStop,
  onAbout,
}: ToolbarProps) {
  const busy = runState === "starting" || runState === "running";
  return (
    <header className="flex h-12 shrink-0 items-center gap-1 border-b bg-card px-2">
      <div className="flex items-center gap-2 pr-2 pl-1">
        <Logo />
        <span className="font-semibold tracking-tight">PyDE</span>
      </div>
      <Separator
        orientation="vertical"
        className="mx-1 data-vertical:h-5 data-vertical:self-center"
      />
      <IconAction label="New file" shortcut={`${MOD}+N`} onClick={onNew}>
        <FilePlusIcon />
      </IconAction>
      <IconAction label="Open…" shortcut={`${MOD}+O`} onClick={onOpen}>
        <FolderOpenIcon />
      </IconAction>
      <IconAction label="Save" shortcut={`${MOD}+S`} onClick={onSave}>
        <SaveIcon />
      </IconAction>
      <Separator
        orientation="vertical"
        className="mx-1 data-vertical:h-5 data-vertical:self-center"
      />
      {busy ? (
        <Tooltip>
          <TooltipTrigger asChild>
            <Button variant="destructive" onClick={onStop} className="min-w-20">
              {runState === "starting" ? (
                <Loader2Icon className="animate-spin" />
              ) : (
                <SquareIcon className="fill-current" />
              )}
              Stop
            </Button>
          </TooltipTrigger>
          <TooltipContent className="flex items-center gap-2">
            Stop the program <Kbd>Shift+F5</Kbd>
          </TooltipContent>
        </Tooltip>
      ) : (
        <Tooltip>
          <TooltipTrigger asChild>
            <Button onClick={onRun} className="min-w-20">
              <PlayIcon className="fill-current" /> Run
            </Button>
          </TooltipTrigger>
          <TooltipContent className="flex items-center gap-2">
            Run the program <Kbd>F5</Kbd>
          </TooltipContent>
        </Tooltip>
      )}

      <div className="mx-auto flex min-w-0 items-center gap-1.5 px-4 text-sm text-muted-foreground">
        <span className="truncate" title={fileName}>
          {fileName}
        </span>
        {dirty && (
          <span
            aria-label="Unsaved changes"
            title="Unsaved changes"
            className="size-2 rounded-full bg-primary"
          />
        )}
      </div>

      <ThemeMenu />
      <IconAction label="About PyDE" onClick={onAbout}>
        <InfoIcon />
      </IconAction>
    </header>
  );
}
