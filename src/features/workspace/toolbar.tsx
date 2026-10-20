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

/** Run/Stop and the theme button; they sit at the right end of the title bar (`MenuBar`). */
export function Toolbar({ runState, onRun, onStop }: ToolbarProps) {
  const busy = runState === "starting" || runState === "running";
  return (
    <>
      <ThemeMenu />
      <Tooltip>
        <TooltipTrigger asChild>
          <Button
            variant={busy ? "destructive" : "default"}
            onClick={busy ? onStop : onRun}
            className="h-7 min-w-18 px-3"
          >
            <span key={runState} className="status-change inline-flex items-center gap-1.5">
              {runState === "starting" ? (
                <Loader2Icon className="size-3.5 animate-spin" />
              ) : busy ? (
                <SquareIcon className="size-3 fill-current" />
              ) : (
                <PlayIcon className="size-3 fill-current" />
              )}
              {busy ? "Stop" : "Run"}
            </span>
          </Button>
        </TooltipTrigger>
        <TooltipContent className="flex items-center gap-2">
          {busy ? (
            "Stop the program"
          ) : (
            <>
              Run the program <Kbd>F5</Kbd>
            </>
          )}
        </TooltipContent>
      </Tooltip>
    </>
  );
}
