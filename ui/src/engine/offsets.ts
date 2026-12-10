// The one helper that turns the engine's offsets into ProseMirror positions. The engine places a
// slip in UTF-16 code units of a block's shown text — the unit JavaScript strings use — and a
// ProseMirror text position counts the same units, so an offset adds straight onto the block's start.
// Never convert ad hoc anywhere else.

/** A ProseMirror position: a block's start, one for its opening token, plus a UTF-16 text offset. */
export function textPosition(blockPos: number, utf16Offset: number): number {
  return blockPos + 1 + utf16Offset;
}

/** Inverse of textPosition, for selections made in the editor. */
export function textOffset(blockPos: number, position: number): number {
  return position - textPosition(blockPos, 0);
}
