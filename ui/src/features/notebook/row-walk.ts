/** Where the arrows lead in a list of rows; none for any other key, or past either end. */
export function rowStep(key: string, at: number, count: number): number | null {
  if (key !== 'ArrowUp' && key !== 'ArrowDown') return null;
  const to = at + (key === 'ArrowUp' ? -1 : 1);
  return at < 0 || to < 0 || to >= count ? null : to;
}
