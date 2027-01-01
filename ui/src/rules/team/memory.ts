import { es, fill } from '../../copy/es';
import type { MemoryEntry, Piece } from '../../engine/bindings';

const NUMBERS = new Intl.NumberFormat('es-ES');

/** A count of characters, with the separator Spanish puts in a long number. */
export function characters(count: number): string {
  return NUMBERS.format(count);
}

/** The pieces the panel lists: those that exist, and in the space-only view, those that are not of a work. */
export function visiblePieces(pieces: readonly Piece[], space: boolean): Piece[] {
  return pieces.filter((piece) => !space || (piece.origin !== 'work'));
}

/** Whether the author edits this piece as plain text. */
export function editable(piece: Piece): 'identity' | 'author' | 'work' | null {
  return piece.id === 'identity' || piece.id === 'author' || piece.id === 'work' ? piece.id : null;
}

/** The memories of the layer the panel shows: the space's alone when no work is open. */
export function visibleMemories(memories: readonly MemoryEntry[], space: boolean): MemoryEntry[] {
  return memories.filter((memory) => !space || memory.layer === 'space');
}

/** «738 de 2.500 caracteres»: how long a piece is, against its cap. */
export function sizeLine(piece: Piece): string {
  return fill(es.memory.size, { size: characters(piece.size), cap: characters(piece.cap) });
}

/** What the panel says of a piece that was longer than its cap, and so went cut. */
export function cutLine(piece: Piece): string {
  return fill(es.memory.cut, { size: characters(piece.size), cap: characters(piece.cap) });
}
