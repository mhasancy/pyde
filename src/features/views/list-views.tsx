import { Hint } from "./hint";
import type { JumpableProps } from "./stack-view";
import { outlineOf, todosOf, treeOf } from "./structure";

/** CodeMirror-like jump rows shared by Outline, Program tree and TODO views. */
function JumpRow({
  depth,
  children,
  line,
  onJump,
}: {
  depth: number;
  children: React.ReactNode;
  line: number;
  onJump: JumpableProps["onJump"];
}) {
  return (
    <div style={{ paddingLeft: `${depth * 16}px` }}>
      <button
        type="button"
        disabled={!onJump}
        onClick={() => onJump?.(line)}
        className="w-full rounded px-2 py-0.5 text-left hover:bg-accent disabled:cursor-default"
        title={onJump ? `Go to line ${line}` : `Line ${line}`}
      >
        {children}
        <span className="ml-2 font-mono text-xs text-muted-foreground">{line}</span>
      </button>
    </div>
  );
}

/** Thonny's Outline view: the defs and classes of the open file, clickable. */
export function OutlineView({ text, onJump }: { text: string; onJump: JumpableProps["onJump"] }) {
  const items = outlineOf(text);
  return (
    <div aria-label="Outline" className="min-h-0 flex-1 overflow-auto p-2">
      {items.length === 0 ? (
        <Hint>No def or class in this file yet. Add one and it appears here.</Hint>
      ) : (
        items.map((item) => (
          <JumpRow
            key={`${item.line}-${item.name}`}
            depth={item.level}
            line={item.line}
            onJump={onJump}
          >
            <span className="rounded-sm bg-muted px-1 font-mono text-xs">{item.kind}</span>{" "}
            <span className="font-mono text-sm">{item.name}</span>
          </JumpRow>
        ))
      )}
    </div>
  );
}

/** Thonny's Program tree: every statement of the open file, nested by indentation. */
export function TreeView({ text, onJump }: { text: string; onJump: JumpableProps["onJump"] }) {
  const nodes = treeOf(text);
  return (
    <div aria-label="Program tree" className="min-h-0 flex-1 overflow-auto p-2">
      {nodes.length === 0 ? (
        <Hint>Write a line of code and the tree grows here.</Hint>
      ) : (
        nodes.map((node) => (
          <JumpRow key={node.line} depth={node.depth} line={node.line} onJump={onJump}>
            <code className={/^\w+$/.test(node.label) ? "text-primary" : "text-foreground"}>
              {node.label}
            </code>
          </JumpRow>
        ))
      )}
    </div>
  );
}

/** Thonny's TODO view: the TODO and FIXME comments of the open file. */
export function TodoView({ text, onJump }: { text: string; onJump: JumpableProps["onJump"] }) {
  const items = todosOf(text);
  return (
    <div aria-label="TODO" className="min-h-0 flex-1 overflow-auto p-2">
      {items.length === 0 ? (
        <Hint>Write a comment with TODO in it, and this lists what you still want to do.</Hint>
      ) : (
        items.map((item) => (
          <JumpRow key={item.line} depth={0} line={item.line} onJump={onJump}>
            <span className="font-mono text-sm">{item.text}</span>
          </JumpRow>
        ))
      )}
    </div>
  );
}
