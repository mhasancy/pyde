import { Loader2Icon, PlayIcon, SquareIcon } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { ThemeMenu } from "@/features/theme/theme-menu";
import type { RunState } from "@/features/runner/use-runner";

interface ToolbarProps {
  runState: RunState;
  onRun: () => void;
  onStop: () => void;
}

const MOD =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform) ? "⌘" : "Ctrl";

/** Run/Stop and the theme button; they sit at the right end of the title bar (`MenuBar`). */
export function Toolbar({ runState, onRun, onStop }: ToolbarProps) {
  const busy = runState === "starting" || runState === "running";
  return (
    <>
      <ThemeMenu />
      {busy ? (
        <Tooltip>
          <TooltipTrigger asChild>
            <Button variant="destructive" onClick={onStop} className="h-7 min-w-18 px-3">
              {runState === "starting" ? (
                <Loader2Icon className="size-3.5 animate-spin" />
              ) : (
                <SquareIcon className="size-3 fill-current" />
              )}
              Stop
            </Button>
          </TooltipTrigger>
          <TooltipContent className="flex items-center gap-2">
            Stop the program <Kbd>{`${MOD}+F2`}</Kbd>
          </TooltipContent>
        </Tooltip>
      ) : (
        <Tooltip>
          <TooltipTrigger asChild>
            <Button onClick={onRun} className="h-7 min-w-18 px-3">
              <PlayIcon className="size-3 fill-current" /> Run
            </Button>
          </TooltipTrigger>
          <TooltipContent className="flex items-center gap-2">
            Run the program <Kbd>F5</Kbd>
          </TooltipContent>
        </Tooltip>
      )}
    </>
  );
}
