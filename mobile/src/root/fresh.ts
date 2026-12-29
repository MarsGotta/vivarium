// The root she has just made: its page opens with what its template marks, empty (E134). Said once, to the first page that opens it.
const made = new Set<string>();
const key = (work: string, root: string): string => `${work}\n${root}`;

export function markFresh(work: string, root: string): void {
  made.add(key(work, root));
}

export function takeFresh(work: string, root: string): boolean {
  return made.delete(key(work, root));
}
