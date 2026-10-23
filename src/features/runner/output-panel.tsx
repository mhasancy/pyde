import {
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
} from "react";
import { Kbd } from "@/components/ui/kbd";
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
  truncated: boolean;
  state: RunState;
  inputRef: RefObject<HTMLInputElement | null>;
  onSendLine: (line: string) => void;
  onCloseInput: () => void;
  /** Shown while nothing has been printed yet. */
  emptyHint?: ReactNode;
}

export function OutputPanel({
  fontSize,
  output,
  truncated,
  state,
  inputRef,
  onSendLine,
  onCloseInput,
  emptyHint,
}: OutputPanelProps) {
  const scroller = useRef<HTMLDivElement>(null);
  const stickToBottom = useRef(true);
  const [line, setLine] = useState("");
  // Up / Down bring back earlier lines, like a terminal (handy in the Shell).
  const history = useRef<string[]>([]);
  const back = useRef(0);
  const running = state === "running" || state === "starting";

  const stopFollowing = (el: HTMLDivElement) => {
    stickToBottom.current = false;
    el.scrollTo({ top: el.scrollTop, behavior: "instant" });
  };

  // Follow new output unless the learner scrolled up to read something.
  useLayoutEffect(() => {
    const el = scroller.current;
    if (el && stickToBottom.current) {
      el.scrollTo({
        top: el.scrollHeight,
        behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches
          ? "instant"
          : "smooth",
      });
    }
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
    <section aria-label="Program output" className="flex h-full min-h-0 flex-col bg-background">
      <div
        ref={scroller}
        onWheel={(event) => {
          if (event.deltaY < 0) stopFollowing(event.currentTarget);
        }}
        onPointerDown={(event) => stopFollowing(event.currentTarget)}
        onKeyDown={(event) => {
          if (event.target === inputRef.current) return;
          if (["PageUp", "Home", "ArrowUp"].includes(event.key)) stopFollowing(event.currentTarget);
        }}
        onScroll={(event) => {
          const el = event.currentTarget;
          if (!stickToBottom.current) {
            stickToBottom.current = el.scrollHeight - el.scrollTop - el.clientHeight < 24;
          }
        }}
        // Clicking anywhere in the output is how the learner gets back to typing.
        onClick={(event) => {
          const el = event.currentTarget;
          stickToBottom.current = el.scrollHeight - el.scrollTop - el.clientHeight < 24;
          inputRef.current?.focus();
        }}
        className="min-h-0 flex-1 cursor-text overflow-auto border-l-2 border-transparent px-3 py-2 outline-none focus-visible:border-primary"
        role="log"
        tabIndex={0}
        aria-label="Output. Use the arrow keys or Page Up and Page Down to scroll."
        aria-live="polite"
      >
        {truncated && (
          <p className="mb-2 text-sm text-muted-foreground">
            Older output is hidden to keep PyDE fast.
          </p>
        )}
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
              <span key={index} className={`output-segment ${SEGMENT_CLASS[segment.kind]}`}>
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
