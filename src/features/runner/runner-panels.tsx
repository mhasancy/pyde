import { EraserIcon, RotateCcwIcon, SquareIcon, TerminalIcon } from "lucide-react";
import type { RefObject } from "react";
import { Button } from "@/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { OutputPanel } from "./output-panel";
import type { useRunner } from "./use-runner";

export function RunnerPanels({
  runner,
  shell,
  tab,
  onTabChange,
  onRestartShell,
  inputRef,
  shellInputRef,
  fontSize,
}: {
  runner: ReturnType<typeof useRunner>;
  shell: ReturnType<typeof useRunner>;
  tab: "output" | "shell";
  onTabChange: (tab: "output" | "shell") => void;
  onRestartShell: () => void;
  inputRef: RefObject<HTMLInputElement | null>;
  shellInputRef: RefObject<HTMLInputElement | null>;
  fontSize: number;
}) {
  const active = tab === "shell" ? shell : runner;
  return (
    <Tabs
      value={tab}
      onValueChange={(value) => onTabChange(value === "shell" ? "shell" : "output")}
      className="h-full min-h-0 gap-0"
    >
      <header className="app-chrome flex h-8 shrink-0 items-center gap-2 border-b px-3">
        <TerminalIcon aria-hidden="true" className="size-4 shrink-0 text-muted-foreground" />
        <TabsList
          aria-label="Program output and Python shell"
          className="group-data-horizontal/tabs:h-6 gap-1 bg-transparent p-0 shadow-none"
        >
          <TabsTrigger
            value="output"
            className="h-full flex-none px-2.5 text-[13px] data-[state=inactive]:hover:bg-foreground/5 data-[state=active]:bg-control data-[state=active]:text-foreground"
          >
            Output
          </TabsTrigger>
          <TabsTrigger
            value="shell"
            className="h-full flex-none px-2.5 text-[13px] data-[state=inactive]:hover:bg-foreground/5 data-[state=active]:bg-control data-[state=active]:text-foreground"
          >
            Shell
          </TabsTrigger>
        </TabsList>
        {tab === "shell" && shell.busy && (
          <Button variant="ghost" size="sm" onClick={() => void shell.stop()}>
            <SquareIcon aria-hidden="true" /> Stop shell
          </Button>
        )}
        {tab === "shell" && !shell.busy && (
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label="Restart shell"
                onClick={onRestartShell}
              >
                <RotateCcwIcon />
              </Button>
            </TooltipTrigger>
            <TooltipContent>Restart shell</TooltipContent>
          </Tooltip>
        )}
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              className="ml-auto"
              variant="ghost"
              size="icon-sm"
              aria-label="Clear output"
              onClick={active.clear}
              disabled={!active.output.length}
            >
              <EraserIcon />
            </Button>
          </TooltipTrigger>
          <TooltipContent>Clear output</TooltipContent>
        </Tooltip>
      </header>
      <TabsContent value="output" forceMount className="min-h-0 data-[state=inactive]:hidden">
        <OutputPanel
          fontSize={fontSize}
          output={runner.output}
          truncated={runner.outputTruncated}
          state={runner.state}
          inputRef={inputRef}
          onSendLine={(line) => void runner.sendLine(line)}
          onCloseInput={() => void runner.closeInput()}
        />
      </TabsContent>
      <TabsContent value="shell" forceMount className="min-h-0 data-[state=inactive]:hidden">
        <OutputPanel
          fontSize={fontSize}
          output={shell.output}
          truncated={shell.outputTruncated}
          state={shell.state}
          inputRef={shellInputRef}
          onSendLine={(line) => void shell.sendLine(line)}
          onCloseInput={() => void shell.closeInput()}
          emptyHint={
            <p className="text-sm text-muted-foreground">
              Choose Restart shell to start Python and try a command.
            </p>
          }
        />
      </TabsContent>
    </Tabs>
  );
}
