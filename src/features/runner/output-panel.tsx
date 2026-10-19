import { EraserIcon, TerminalIcon } from "lucide-react";
import {
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
} from "react";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { OutputSegment, SegmentKind } from "./output-buffer";
import type { RunState } from "./use-runner";

const SEGMENT_CLASS: Record<SegmentKind, string> = {
  stdout: "text-foreground",
  stderr: "text-ctp-red",
  system: "text-muted-foreground",
  input: "text-ctp-green font-semibold",
};

interface OutputPanelProps {
  fontSize: number;
  output: OutputSegment[];
  state: RunState;
  inputRef: RefObject<HTMLInputElement | null>;
  onSendLine: (line: string) => void;
  onCloseInput: () => void;
  onClear: () => void;
  /** Header content (the Output / Shell tabs). */
  title?: ReactNode;
  /** Shown while nothing has been printed yet. */
  emptyHint?: ReactNode;
}

export function OutputPanel({
  fontSize,
  output,
  state,
  inputRef,
  onSendLine,
  onCloseInput,
  onClear,
  title,
  emptyHint,
}: OutputPanelProps) {
  const scroller = useRef<HTMLDivElement>(null);
  const stickToBottom = useRef(true);
  const [line, setLine] = useState("");
  // Up / Down bring back earlier lines, like a terminal (handy in the Shell).
  const history = useRef<string[]>([]);
  const back = useRef(0);
  const running = state === "running" || state === "starting";

  // Follow new output unless the learner scrolled up to read something.
  useLayoutEffect(() => {
    const el = scroller.current;
    if (el && stickToBottom.current) el.scrollTop = el.scrollHeight;
  }, [output, line]);

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter") {
      event.preventDefault();
      onSendLine(line);
      if (line.trim()) history.current = [...history.current.slice(-99), line];
      back.current = 0;
      setLine("");
    } else if ((event.key === "ArrowUp" || event.key === "ArrowDown") && history.current.length) {
      event.preventDefault();
      const size = history.current.length;
      back.current = Math.min(size, Math.max(0, back.current + (event.key === "ArrowUp" ? 1 : -1)));
      setLine(back.current === 0 ? "" : history.current[size - back.current]!);
    } else if (event.key === "d" && (event.ctrlKey || event.metaKey) && line === "") {
      event.preventDefault();
      onCloseInput();
    }
  };

  return (
    <section aria-label="Program output" className="flex h-full min-h-0 flex-col bg-card">
      <header className="flex h-9 shrink-0 items-center gap-2 border-b px-3">
        <TerminalIcon className="size-4 text-muted-foreground" />
        {title ?? <h2 className="text-sm font-medium">Output</h2>}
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
        // Clicking anywhere in the output is how the learner gets back to typing.
        onClick={() => inputRef.current?.focus()}
        className="min-h-0 flex-1 cursor-text overflow-auto px-3 py-2"
        role="log"
        aria-live="polite"
      >
        {output.length === 0 && !running ? (
          (emptyHint ?? (
            <p className="text-sm text-muted-foreground">
              Press <Kbd>F5</Kbd> or <span className="font-medium text-foreground">Run</span> to
              start your program. Its output appears here, and you type your answers right in it.
            </p>
          ))
        ) : (
          <pre
            style={{ fontSize }}
            className="font-mono leading-relaxed break-words whitespace-pre-wrap"
          >
            {output.map((segment, index) => (
              <span key={index} className={SEGMENT_CLASS[segment.kind]}>
                {segment.text}
              </span>
            ))}
            {/* Typing happens where the prompt is, like in Thonny. */}
            {running && (
              <input
                ref={inputRef}
                value={line}
                onChange={(event) => setLine(event.target.value)}
                onKeyDown={onKeyDown}
                aria-label="Type your answer for the program"
                title="Type your answer, then press Enter"
                spellCheck={false}
                autoComplete="off"
                style={{ width: `${Math.max(1, line.length + 1)}ch` }}
                className="max-w-full border-0 bg-transparent p-0 align-baseline font-mono text-[length:inherit] leading-[inherit] font-semibold text-ctp-green caret-primary outline-none"
              />
            )}
          </pre>
        )}
      </div>
    </section>
  );
}
