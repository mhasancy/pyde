/** Last part of a Unix or Windows path. */
export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

/** Add `.py` unless the path already ends in `.py` or `.pyw`. */
export function withPyExtension(path: string): string {
  return /\.pyw?$/i.test(path) ? path : `${path}.py`;
}
