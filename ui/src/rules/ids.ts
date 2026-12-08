// Plain TypeScript, no framework: ids for blocks the engine does not know yet.

/** A fresh id for a paragraph, unique in the document and never one of the engine's own ("b0", "b1"…). */
export function newBlockId(): string {
  const source = globalThis.crypto;
  if (typeof source.randomUUID === 'function') return source.randomUUID();
  const bytes = source.getRandomValues(new Uint8Array(16));
  return `n${Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('')}`;
}
