/** One gap of a skeleton: a line, or a round, square or title-like piece, with the size of what comes in its place. */
export interface Bone {
  readonly width: string;
  readonly height: number;
  readonly kind?: 'serif' | 'box' | 'dot';
  /** The corners, when they are not those of its kind. */
  readonly radius?: number;
  readonly top?: number;
  /** Where it stands, for the pieces of a drawing that has no rows (the map). */
  readonly at?: { readonly left: string; readonly top: string };
}

/** Pieces laid out together, as the screen lays out what they stand for. */
export interface BoneGroup {
  /** `split` is a screen with a column beside it, `side` that column at the right (the app's panel) and `rail` at the left. */
  readonly lay: 'row' | 'column' | 'card' | 'days' | 'bar' | 'lanes' | 'slip' | 'split' | 'vv-side' | 'rail' | 'bars';
  readonly gap?: number;
  readonly top?: number;
  /** The room around what it holds, where the group stands in place of a whole screen. */
  readonly pad?: string;
  /** Takes the room its neighbours leave. */
  readonly grow?: boolean;
  /** Its pieces in the middle of the row, or at its end. */
  readonly centre?: boolean;
  readonly end?: boolean;
  readonly of: readonly BonePiece[];
}

export type BonePiece = Bone | BoneGroup;

export const isGroup = (piece: BonePiece): piece is BoneGroup => 'lay' in piece;

const line = (width: string, height = 12, top?: number): Bone => ({ width, height, top });
const title = (width: string, height = 28, top?: number): Bone => ({ width, height, top, kind: 'serif' });
const box = (width: string, height: number, radius?: number, top?: number): Bone => ({ width, height, radius, top, kind: 'box' });
const dot = (size: number): Bone => ({ width: `${size}px`, height: size, kind: 'dot' });
const row = (of: readonly BonePiece[], gap = 14, top?: number): BoneGroup => ({ lay: 'row', of, gap, top });
const column = (of: readonly BonePiece[], gap = 12, top?: number): BoneGroup => ({ lay: 'column', of, gap, top });
const card = (of: readonly BonePiece[], top?: number, grow = false): BoneGroup => ({ lay: 'card', of, gap: 12, top, grow });
const split = (...of: readonly BonePiece[]): BoneGroup => ({ lay: 'split', of });
const side = (of: readonly BonePiece[]): BoneGroup => ({ lay: 'vv-side', of });
const page = (pad: string, of: readonly BonePiece[]): BoneGroup => ({ lay: 'column', of, grow: true, pad });

/** A title and a short line under it, as many times as there are widths. */
const entries = (widths: readonly string[]): BoneGroup => column(widths.map((width) => column([line(width, 14), line('150px', 11)], 10)), 20, 24);
/** A line and the one under it: what changed and where, or a note and how it begins. */
const change = (width: string, under: string): BoneGroup => column([line(width, 14), line(under, 11)], 8);
/** The names of the rows of «La historia» and the bar each has beside it, at the other end. */
const PEOPLE = column(['96px', '108px', '84px', '116px', '70px', '90px', '120px'].map((width) => row([{ ...column([line(width)]), grow: true }, line('640px', 16)], 14)), 22, 34);
/** The length of each part, as the bars of «La escritura» draw them. */
const LENGTHS = [60, 40, 30, 96, 80, 34, 26, 56, 110, 84, 40, 30, 70, 50];
const ENTRIES = entries(['430px', '340px', '470px', '390px', '300px']);

const DAYS = 7;
const WEEKS = 5;
/** The days the board draws with something in them, by their place in the month. */
const FULL_DAYS = new Set([9, 10, 11, 12, 13, 14, 15, 16, 19, 23]);
const day = (index: number): BoneGroup => ({ lay: 'days', gap: 6, of: [line('16px', 10), ...(FULL_DAYS.has(index) ? [box(index % 2 ? '84%' : '76%', 22, 6)] : [])] });

/** A card of the Tablero: its name and two lines of what happens in it. */
const slip: BoneGroup = { lay: 'slip', of: [line('70px', 11), line('100%', 10, 10), line('70%', 10, 7)] };

/** What each screen shows while it waits, with the shape of what is about to come (CargaPantallas, and each page's own board). */
export const SKELETONS = {
  library: [title('220px', 28), row(['1', '2', '3'].map(() => card([box('100%', 116, 6), line('70%', 14), line('45%', 11)], undefined, true)), 16, 28)],
  part: [title('180px', 32), column([line('100%', 14), line('94%', 14), line('98%', 14), line('60%', 14)], 18, 26), column([line('100%', 14), line('88%', 14), line('40%', 14)], 18, 36)],
  root: [row([dot(92), column([title('220px', 28), line('140px', 13)], 14)], 20), column(['300px', '240px', '340px', '180px'].map((width) => row([line('120px'), line(width)], 20)), 24, 36)],
  map: [
    { ...dot(44), at: { left: '22%', top: '30%' } }, { ...dot(34), at: { left: '36%', top: '18%' } }, { ...dot(76), at: { left: '43%', top: '44%' } },
    { ...dot(52), at: { left: '62%', top: '26%' } }, { ...dot(48), at: { left: '30%', top: '68%' } }, { ...dot(40), at: { left: '66%', top: '64%' } },
  ],
  grid: [column(['1', '2', '3', '4', '5', '6'].map(() => row([line('128px', 14), ...['1', '2', '3', '4', '5'].map(() => box('52px', 30, 8))], 18)), 16)],
  today: [title('240px', 32), card([line('120px'), title('260px', 24), line('80%', 14)], 24), row(Array.from({ length: DAYS }, () => box('48px', 48, 10)), 12, 24), column([line('80%', 14), line('64%', 14)], 16, 28)],
  document: [title('180px', 32), card([title('60%', 24), line('100%', 14), line('74%', 14)], 24), row([card([line('60%', 14), line('90%', 11)], undefined, true), card([line('60%', 14), line('90%', 11)], undefined, true)], 16, 16), column([line('88%', 14), line('70%', 14)], 16, 28)],
  entries: [ENTRIES],
  // Decisiones and Revisiones: where a new entry is written, over the list (their boards, while they load).
  notebook: [box('100%', 44), { ...ENTRIES, top: 20 }],
  log: [column(['70%', '54%', '76%', '62%', '48%'].map((width) => row([dot(16), line(width, 14)], 14)), 22)],
  changes: [column([change('46%', '70%'), change('58%', '62%'), change('40%', '78%')], 20, 16)],
  results: [column(['90%', '76%', '84%'].map((width) => column([line('130px', 11), line(width, 14)], 10)), 24)],
  story: [split(
    page('30px 32px', [title('210px', 26), line('430px', 12, 14), box('100%', 132, undefined, 26), PEOPLE]),
    side([line('120px', 14), line('100%'), line('86%'), line('64%')]),
  )],
  writing: [split(
    { lay: 'rail', gap: 28, of: ['150px', '170px', '130px', '160px', '140px'].map((width) => line(width, 14)) },
    page('30px 40px', [title('210px', 26), line('360px', 12, 14), { lay: 'bars', gap: 10, top: 40, of: LENGTHS.map((height) => box('26px', height, 4)) }, line('100%', 16, 60)]),
  )],
  // Entregas, whose panel stands from the first moment.
  calendar: [split(
    page('26px 28px 24px 32px', [title('160px', 28), line('400px', 12, 14), column(Array.from({ length: WEEKS }, (_, week) => ({ lay: 'row', gap: 6, of: Array.from({ length: DAYS }, (_day, at) => day(week * DAYS + at)) }) as const), 6, 62)]),
    side([line('90px'), line('150px', 16), line('100%'), line('72%'), box('100%', 120)]),
  )],
  // The list of Notas is narrow: its lines are shares of it (NotasEstados).
  notes: [column([change('58%', '84%'), change('46%', '70%'), change('66%', '78%')], 20)],
  board: [
    { lay: 'bar', gap: 10, of: [title('110px', 22), line('300px')] },
    { lay: 'lanes', gap: 12, of: [3, 4, 5, 5, 4].map((slips) => column([line('150px', 14), ...Array.from({ length: slips }, () => slip)], 8)) },
  ],
  outline: [title('150px', 30), line('460px', 14, 14), card([line('80px', 14), ...[0, 1, 2].map((which) => row([line('84px'), { ...row(Array.from({ length: 9 }, () => (which === 0 ? dot(18) : line('64px'))), 28), grow: true, centre: true }], 40, 12))], 24)],
  lateral: [column(['60%', '84%', '72%', '90%', '66%', '78%', '54%'].map((width) => line(width)), 20)],
  conversation: [{ ...row([box('180px', 34)]), end: true }, column([line('100%', 11), line('94%', 11), line('70%', 11)], 11, 20)],
  comment: [column([line('90px', 11), line('100%', 11), line('76%', 11)], 10)],
  lines: [column([line('100%'), line('86%'), line('64%')], 12)],
} as const satisfies Record<string, readonly BonePiece[]>;

export type SkeletonShape = keyof typeof SKELETONS;
