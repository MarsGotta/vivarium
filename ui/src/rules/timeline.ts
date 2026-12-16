// Where the chronology puts things. The events and the parts each sit on an axis that spans the same width, so a
// line from an event to a part that tells it leans left or right with the jump, and a flashback crosses the rest.
import type { Timeline, TimelineEvent, TimelinePart, TimelineScene, TimelineThread } from '../engine/bindings';

export const PAD = 64;
export const EVENT_Y = 92;
export const PART_Y = 276;
export const THREADS_Y = 420;
/** Where the scene lanes start under the parts, when the work has scenes to show. */
export const SCENES_Y = 400;
const SCENE_STEP = 42;
export const THREAD_STEP = 48;
const EVENT_STEP = 156;
const PART_STEP = 116;
/** The least room a part and an event get when the window is narrower than the whole telling: their words are cut, never the row. */
const PART_MIN = 72;
/**
 * What a part takes when the telling is too long to give each its words (PropCronologia's short axis): a pill 14 px wide and its air,
 * named in its title, so that 60 parts and more fit the centre without scrolling sideways.
 */
const PART_COMPACT = 17;
const EVENT_MIN = 96;
const NARROWEST = 720;

export interface PlacedEvent {
  readonly event: TimelineEvent;
  readonly x: number;
}

export interface PlacedPart {
  readonly part: TimelinePart;
  readonly x: number;
}

export interface Link {
  readonly id: string;
  readonly event: string;
  readonly part: string;
  /** The line, from the event down to the part. */
  readonly path: string;
}

export interface PlacedThread {
  readonly thread: TimelineThread;
  readonly y: number;
  /** Where its line starts and ends; an open one runs to the edge of the drawing. */
  readonly from: number;
  readonly to: number;
  /** The span ends in a part, closing there, rather than running on. */
  readonly closing: boolean;
}

export interface ChapterSpan {
  readonly label: string;
  readonly from: number;
  readonly to: number;
}

/** A scene under the part that tells it. */
export interface PlacedScene {
  readonly scene: TimelineScene;
  readonly part: string;
  /** The label of the part that tells it. */
  readonly partLabel: string;
  readonly x: number;
  readonly y: number;
}

/** The line that runs down from a part to its last scene. */
export interface SceneLane {
  readonly part: string;
  readonly x: number;
  readonly from: number;
  readonly to: number;
}

export interface TimelineLayout {
  /** The room each part and each event has on its axis. */
  readonly partStep: number;
  readonly eventStep: number;
  /** The parts are short pills with no words (named in their titles): the telling is too long to name each. */
  readonly compact: boolean;
  readonly lanes: SceneLane[];
  /** The scenes of the parts, in lanes under them; none when no part has scenes worth drawing. */
  readonly scenes: PlacedScene[];
  /** Where the scenes' caption sits, when there are scenes. */
  readonly scenesCaptionY: number | null;
  /** Where the threads begin and where their caption sits. */
  readonly threadsY: number;
  readonly threadsCaptionY: number;
  readonly width: number;
  readonly height: number;
  readonly events: PlacedEvent[];
  readonly parts: PlacedPart[];
  readonly links: Link[];
  readonly threads: PlacedThread[];
  /** Threads the telling has not named yet. */
  readonly unplanted: TimelineThread[];
  readonly chapters: ChapterSpan[];
}

function spread(count: number, from: number, width: number): number[] {
  return Array.from({ length: count }, (_, index) => from + ((index + 0.5) * width) / count);
}

/** The step an axis of `count` places takes: the usual one, or less when the window cannot hold them, down to a floor. */
function fitted(count: number, step: number, floor: number, room: number): number {
  return count === 0 ? step : Math.max(floor, Math.min(step, room / count));
}

/** The room each axis gets, and the width of the drawing inside its margins. */
function axes(view: Timeline, available: number): { partStep: number; eventStep: number; inner: number; compact: boolean } {
  const room = available > 0 ? Math.max(1, available - 2 * PAD) : Number.POSITIVE_INFINITY;
  const compact = view.parts.length * PART_MIN > room;
  const partStep = fitted(view.parts.length, PART_STEP, compact ? PART_COMPACT : PART_MIN, room);
  const eventStep = fitted(view.events.length, EVENT_STEP, EVENT_MIN, room);
  const inner = Math.max(Math.min(NARROWEST, room), view.events.length * eventStep, view.parts.length * partStep);
  return { partStep, eventStep, inner, compact };
}

/** The line that runs down from each event to every part that tells it. */
function linksOf(view: Timeline, events: readonly PlacedEvent[], partsX: readonly number[]): Link[] {
  const middle = (EVENT_Y + 28 + PART_Y - 22) / 2;
  return events.flatMap(({ event, x }) =>
    event.toldIn.map((at) => ({
      id: `${event.root.id}>${view.parts[at].id}`,
      event: event.root.id,
      part: view.parts[at].id,
      path: `M ${x} ${EVENT_Y + 28} C ${x} ${middle}, ${partsX[at]} ${middle}, ${partsX[at]} ${PART_Y - 22}`,
    })),
  );
}

/** `available` is the width of the drawing's window: the rows narrow to fit it before they would run past its right edge. */
export function timelineLayout(view: Timeline, available = 0): TimelineLayout {
  const { partStep, eventStep, inner, compact } = axes(view, available);
  const width = inner + 2 * PAD;
  const eventsX = spread(view.events.length, PAD, inner);
  const partsX = spread(view.parts.length, PAD, inner);
  const [events, parts] = [view.events.map((event, index) => ({ event, x: eventsX[index] })), view.parts.map((part, index) => ({ part, x: partsX[index] }))];
  const links = linksOf(view, events, partsX);
  const lanes = sceneLanes(view, partsX);
  const rows = lanes.reduce((most, lane) => Math.max(most, lane.row + 1), 0);
  const threadsY = rows > 0 ? SCENES_Y + rows * SCENE_STEP + 72 : THREADS_Y;
  const placed = view.threads.filter((thread) => thread.start !== null);
  const threads = placed.map((thread, row) => ({
    thread,
    y: threadsY + row * THREAD_STEP,
    from: thread.startsBefore ? PAD / 2 : partsX[thread.start ?? 0],
    to: thread.end === null || thread.continues ? width - PAD / 2 : partsX[thread.end],
    closing: thread.end !== null && !thread.continues,
  }));
  return {
    partStep,
    eventStep,
    compact,
    width,
    // The last thread's bar and a little air, and no empty band above the scrollbar (fix pass T6).
    height: threadsY + Math.max(placed.length - 1, 0) * THREAD_STEP + 48,
    scenes: lanes.map(({ scene, part, partLabel, x, row }) => ({ scene, part, partLabel, x, y: SCENES_Y + row * SCENE_STEP })),
    lanes: [...new Set(lanes.map((lane) => lane.part))].map((part) => {
      const mine = lanes.filter((lane) => lane.part === part);
      return { part, x: mine[0].x, from: PART_Y + 22, to: SCENES_Y + Math.max(...mine.map((lane) => lane.row)) * SCENE_STEP };
    }),
    scenesCaptionY: rows > 0 ? SCENES_Y - 52 : null,
    threadsY,
    threadsCaptionY: threadsY - 56,
    events,
    parts,
    links,
    threads,
    unplanted: view.threads.filter((thread) => thread.start === null),
    chapters: chapters(parts, inner / Math.max(view.parts.length, 1)),
  };
}

/**
 * The scenes of each part, one under another. A part is drawn with its scenes when it has more than one, or
 * when its one scene says something; a part with a single bare scene has nothing to show.
 */
function sceneLanes(view: Timeline, partsX: readonly number[]): { scene: TimelineScene; part: string; partLabel: string; x: number; row: number }[] {
  const shown = view.parts.map((_, at) => view.scenes.filter((scene) => scene.part === at));
  return shown.flatMap((scenes, at) => {
    const says = scenes.some((scene) => scene.when !== null || scene.place !== null || scene.present.length > 0);
    return scenes.length > 1 || says ? scenes.map((scene, row) => ({ scene, part: view.parts[at].id, partLabel: view.parts[at].label, x: partsX[at], row })) : [];
  });
}

/** The runs of parts that sit in the same chapter, as the stretch of the axis each takes. */
function chapters(parts: readonly PlacedPart[], step: number): ChapterSpan[] {
  const runs: { label: string; first: number; last: number }[] = [];
  for (const { part, x } of parts) {
    const label = part.groupLabel ?? '';
    const last = runs.at(-1);
    if (last && last.label === label) last.last = x;
    else runs.push({ label, first: x, last: x });
  }
  return runs.map(({ label, first, last }) => ({ label, from: first - step / 2 + 6, to: last + step / 2 - 6 }));
}

/**
 * The event a moved event goes before: the first of the others whose centre lies to the right of where it was dropped,
 * or none, which puts it after all of them.
 */
export function dropBefore(layout: TimelineLayout, moved: string, x: number): string | null {
  const next = layout.events.find((placed) => placed.event.root.id !== moved && placed.x > x);
  return next?.event.root.id ?? null;
}

/** The event to go before when the keyboard moves an event one place earlier (`-1`) or later (`1`). */
export function stepBefore(events: readonly TimelineEvent[], moved: string, direction: -1 | 1): { before: string | null } | null {
  const at = events.findIndex((event) => event.root.id === moved);
  if (at < 0) return null;
  if (direction === -1) return at === 0 ? null : { before: events[at - 1].root.id };
  if (at === events.length - 1) return null;
  return { before: events[at + 2]?.root.id ?? null };
}
