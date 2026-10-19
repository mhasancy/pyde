/** Last part of a Unix or Windows path. */
export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

/** Windows paths ignore case and accept either separator; Unix paths retain case. */
export function sameFilePath(left: string, right: string): boolean {
  const normalize = (path: string) =>
    /^(?:[a-z]:[/\\]|\\\\)/i.test(path) ? path.replace(/\\/g, "/").toLowerCase() : path;
  return normalize(left) === normalize(right);
}

/** Add `.py` unless the path already ends in `.py` or `.pyw`. */
export function withPyExtension(path: string): string {
  return /\.pyw?$/i.test(path) ? path : `${path}.py`;
}
