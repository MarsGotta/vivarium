// Plain TypeScript, no framework: the rules of the mark «Copa», as LogoCopaTamanos and LogoCopaEstados draw it.

export type CopaState = 'rest' | 'working' | 'off' | 'attention' | 'opening';

/** The nine pieces need this much room; below it the mark is the three-line drawing. */
export const FULL_MARK_FROM = 32;

/** One rounded line of the mark, in the drawing's 100-point square. */
export interface CopaPiece {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
  /** The light word, the one being written. */
  readonly light?: true;
}

const word = (x: number, y: number, width: number): CopaPiece => ({ x, y, width, height: 9.5 });
const line = (x: number, y: number, width: number): CopaPiece => ({ x, y, width, height: 14 });

/** The words in the order the paragraph is written; the trunk is apart, it never moves. */
export const FULL_WORDS: readonly CopaPiece[] = [
  word(37, 9, 26),
  word(22, 23, 17),
  word(43, 23, 33),
  { ...word(10, 37, 32), light: true },
  word(46, 37, 14),
  word(64, 37, 26),
  word(19, 51, 21),
  word(45.2, 51, 35),
];
export const FULL_TRUNK: CopaPiece = { x: 45.2, y: 51, width: 9.5, height: 42 };

export const SIMPLE_LINES: readonly CopaPiece[] = [line(30, 5, 44), { ...line(6, 26, 84), light: true }, line(24, 47, 64)];
export const SIMPLE_TRUNK: CopaPiece = { x: 43, y: 47, width: 14, height: 48 };
/** Without AI the small mark's light line is a thinner outline, so that it stays inside the same place. */
export const SIMPLE_OUTLINE: CopaPiece = { x: 9, y: 28.5, width: 78, height: 10, light: true };

export function isFullMark(size: number): boolean {
  return size >= FULL_MARK_FROM;
}

export function copaPieces(size: number, state: CopaState): readonly CopaPiece[] {
  if (isFullMark(size)) return FULL_WORDS;
  return state === 'off' ? SIMPLE_LINES.map((piece) => (piece.light ? SIMPLE_OUTLINE : piece)) : SIMPLE_LINES;
}

export function copaTrunk(size: number): CopaPiece {
  return isFullMark(size) ? FULL_TRUNK : SIMPLE_TRUNK;
}

/** «Abriendo» writes a word every 100 ms; while the AI works the light passes over all eight in 1,8 s. */
const OPENING_STEP = 100;
const WORKING_CYCLE = 1800;

/** When a word of the full mark starts its animation, in ms; the small mark keeps the delays of its style. */
export function pieceDelay(size: number, state: CopaState, index: number): number | null {
  if (state === 'opening') return index * OPENING_STEP;
  // A negative delay starts the cycle already running, so no word waits in the light's colour.
  if (state === 'working' && isFullMark(size)) return (index * WORKING_CYCLE) / FULL_WORDS.length - WORKING_CYCLE;
  return null;
}

/** The mark beside a line of the status bar, from the tone that line has. */
export function copaForTone(tone: 'info' | 'success' | 'warning' | 'neutral'): CopaState {
  if (tone === 'info') return 'working';
  return tone === 'warning' ? 'attention' : 'rest';
}
