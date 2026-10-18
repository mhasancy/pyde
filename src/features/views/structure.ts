/** Trees of things the learner wrote: Outline (defs/classes), TODOs, Program tree. */

/** One indent level per 4 spaces or one tab. */
function indentOf(raw: string): number {
  const width = raw.replace(/\t/g, "    ").length - raw.trimStart().length;
  return Math.floor(width / 4);
}

export interface OutlineItem {
  level: number;
  name: string;
  kind: "class" | "def";
  line: number;
}

/**
 * The defs and classes of one file, in order, nested by their indentation.
 * Depth is directly the file's indent, clamped so odd indents never skip a level.
 */
export function outlineOf(text: string): OutlineItem[] {
  const items: OutlineItem[] = [];
  const re = /^[ \t]*(?:async[ \t]+)?(def|class)[ \t]+([A-Za-z_]\w*)/y;
  let level = -1;
  for (const [index, raw] of text.split("\n").entries()) {
    re.lastIndex = 0;
    const match = re.exec(raw);
    if (!match) continue;
    const next = Math.min(level + 1, indentOf(raw));
    level = next;
    items.push({
      level: next,
      name: match[2] ?? "",
      kind: match[1] as "class" | "def",
      line: index + 1,
    });
  }
  return items;
}

export interface TodoItem {
  line: number;
  text: string;
}

/** The TODO and FIXME comments of one file, in file order. */
export function todosOf(text: string): TodoItem[] {
  const items: TodoItem[] = [];
  for (const [index, raw] of text.split("\n").entries()) {
    const match = raw.match(/#\s*(.*?\b(?:TODO|FIXME)\b.*)/i);
    if (match) items.push({ line: index + 1, text: match[1]!.trim() });
  }
  return items;
}

export interface TreeNode {
  depth: number;
  /** Short label of the statement kind, e.g. "def", "for", "x = 1". */
  label: string;
  line: number;
}

const BLOCK =
  /^(?:async[ \t]+)?(?:def|class|if|elif|else|while|for|try|except|finally|with|match|case)\b/;

/**
 * Every statement of one file as a small tree, in file order. Python's nesting
 * is indentation, so depth comes from the leading spaces (4 or a tab per level).
 */
export function treeOf(text: string): TreeNode[] {
  const nodes: TreeNode[] = [];
  let previous = -1;
  for (const [index, raw] of text.split("\n").entries()) {
    const trimmed = raw.trimEnd();
    if (!trimmed.trim() || trimmed.trimStart().startsWith("#")) continue;
    const depth = Math.min(previous + 1, indentOf(raw));
    previous = depth;
    const code = trimmed.trim();
    const keyword = BLOCK.test(code) ? code.match(/^(?:async[ \t]+)?\w+/)?.[0] : null;
    nodes.push({
      depth,
      label: keyword ? keyword : `${code.slice(0, 50)}${code.length > 50 ? "…" : ""}`,
      line: index + 1,
    });
  }
  return nodes;
}
