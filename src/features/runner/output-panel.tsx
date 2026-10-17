import { CornerDownLeftIcon, EraserIcon, TerminalIcon } from "lucide-react";
import { useLayoutEffect, useRef, useState, type KeyboardEvent, type RefObject } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Kbd } from "@/components/ui/kbd";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";
import type { OutputSegment, SegmentKind } from "./output-buffer";
import type { RunState } from "./use-runner";

const SEGMENT_CLASS: Record<SegmentKind, string> = {
  stdout: "text-foreground",
  stderr: "text-ctp-red",
  system: "text-muted-foreground",
  input: "text-ctp-green font-semibold",
};

interface OutputPanelProps {
  output: OutputSegment[];
  state: RunState;
  inputRef: RefObject<HTMLInputElement | null>;
  onSendLine: (line: string) => void;
  onCloseInput: () => void;
  onClear: () => void;
}

export function OutputPanel({
  output,
  state,
  inputRef,
  onSendLine,
  onCloseInput,
  onClear,
}: OutputPanelProps) {
  const scroller = useRef<HTMLDivElement>(null);
  const stickToBottom = useRef(true);
  const [line, setLine] = useState("");
  const running = state === "running" || state === "starting";

  // Follow new output unless the learner scrolled up to read something.
  useLayoutEffect(() => {
    const el = scroller.current;
    if (el && stickToBottom.current) el.scrollTop = el.scrollHeight;
  }, [output]);

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter") {
      event.preventDefault();
      onSendLine(line);
      setLine("");
    } else if (event.key === "d" && (event.ctrlKey || event.metaKey) && line === "") {
      event.preventDefault();
      onCloseInput();
    }
  };

  return (
    <section aria-label="Program output" className="flex h-full min-h-0 flex-col bg-card">
      <header className="flex h-9 shrink-0 items-center gap-2 border-b px-3">
        <TerminalIcon className="size-4 text-muted-foreground" />
        <h2 className="text-sm font-medium">Output</h2>
        <div className="ml-auto">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label="Clear output"
                onClick={onClear}
                disabled={!output.length}
              >
                <EraserIcon />
              </Button>
            </TooltipTrigger>
            <TooltipContent>Clear output</TooltipContent>
          </Tooltip>
        </div>
      </header>

      <div
        ref={scroller}
        onScroll={(event) => {
          const el = event.currentTarget;
          stickToBottom.current = el.scrollHeight - el.scrollTop - el.clientHeight < 24;
        }}
        className="min-h-0 flex-1 overflow-auto px-3 py-2"
        role="log"
        aria-live="polite"
      >
        {output.length === 0 ? (
          <p className="text-sm text-muted-foreground">
            Press <Kbd>F5</Kbd> or <span className="font-medium text-foreground">Run</span> to start
            your program. Its output appears here.
          </p>
        ) : (
          <pre className="font-mono text-[13px] leading-relaxed break-words whitespace-pre-wrap">
            {output.map((segment, index) => (
              <span key={index} className={SEGMENT_CLASS[segment.kind]}>
                {segment.text}
              </span>
            ))}
          </pre>
        )}
      </div>

      <div className="flex shrink-0 items-center gap-2 border-t px-3 py-2">
        <Input
          ref={inputRef}
          value={running ? line : ""}
          onChange={(event) => setLine(event.target.value)}
          onKeyDown={onKeyDown}
          disabled={!running}
          placeholder={
            running
              ? "Type input for your program and press Enter"
              : "Input is available while a program runs"
          }
          aria-label="Program input"
          className={cn("h-8 font-mono text-[13px]", running && "border-primary/40")}
          spellCheck={false}
          autoComplete="off"
        />
        <Button
          size="sm"
          variant="secondary"
          disabled={!running}
          onClick={() => {
            onSendLine(line);
            setLine("");
          }}
        >
          <CornerDownLeftIcon /> Send
        </Button>
      </div>
    </section>
  );
}
