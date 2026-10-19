export const IS_MAC =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);

export function shortcutLabel(shortcut: string, mac = IS_MAC): string {
  if (!mac) return shortcut.replaceAll("CmdOrCtrl", "Ctrl").replaceAll("Cmd", "Ctrl");
  const parts = shortcut.split("+");
  const key = parts.pop() || (shortcut.endsWith("+") ? "+" : "");
  return `${parts.includes("Ctrl") ? "⌃" : ""}${parts.includes("Alt") ? "⌥" : ""}${parts.includes("Shift") ? "⇧" : ""}${parts.some((part) => part === "CmdOrCtrl" || part === "Cmd") ? "⌘" : ""}${key}`;
}
