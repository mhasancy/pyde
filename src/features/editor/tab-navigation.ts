export function tabIndexForKey(key: string, index: number, count: number): number | null {
  if (count === 0 || index < 0) return null;
  if (key === "Home") return 0;
  if (key === "End") return count - 1;
  if (key === "ArrowLeft") return (index - 1 + count) % count;
  if (key === "ArrowRight") return (index + 1) % count;
  return null;
}
