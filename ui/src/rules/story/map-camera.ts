// Where the map's camera stands: how the drawing is fitted to its window, how far it can be moved and where it goes when
// the window narrows. Plain numbers: the screen measures, these decide.
import { OPEN_SCALE } from './map-layout';

export interface Camera {
  readonly x: number;
  readonly y: number;
  readonly scale: number;
}

export interface Size {
  readonly width: number;
  readonly height: number;
}

/** Something drawn, by its top left corner. */
export interface Rect extends Size {
  readonly x: number;
  readonly y: number;
}

/** The box several things take together, in the graph's own coordinates. */
export interface Box extends Size {
  readonly left: number;
  readonly right: number;
  readonly top: number;
  readonly bottom: number;
}

/** The part of the map's window the floating pieces leave free. */
export interface Room extends Size {
  readonly left: number;
  readonly top: number;
}

/** What the camera was last fitted to, so that moving it never takes the drawing out of reach. */
export interface Extent {
  readonly box: Box;
  readonly room: Room;
  /** The window of the map. */
  readonly frame: Size;
  /** Half the graph, which the camera turns around. */
  readonly half: Size;
}

export const ORIGIN: Camera = { x: 0, y: 0, scale: 1 };
/** How far the map may be zoomed out: a whole space's roots fit in the window before the nodes are unreadable. */
const MIN_SCALE = 0.2;
const MAX_SCALE = 3;
/** The least «Todo» and «Un capítulo» are shrunk to when they open: names stay about 11 px, and the rest is reached by panning. */
const FIT_MIN = OPEN_SCALE;
/** The air kept between the nodes and the edges of the map, and around the panels that float over it. */
const MARGIN = 24;
/** Half a node and its margin: what must be left at the right of a chosen root for it to be whole. */
const NODE_ROOM = 110;
/** The size the graph is drawn at before the camera moves and scales it (see work-map.css). */
const GRAPH = { width: 1440, height: 816 };

/** The room the map has at its usual size, without its margins: «Todo» packs to fit it. The legend and the zoom have their own band below. */
export function packingRoom(frame: Size): Size {
  return { width: Math.round(frame.width - 2 * MARGIN), height: Math.round(frame.height - MARGIN) };
}

/** The part of the window the floating pieces leave free (the legend and the zoom below, by their tops), inside a margin. */
export function roomOf(frame: Size & { readonly bottom: number }, panelTops: readonly number[]): Room {
  const bottom = Math.max(MARGIN, ...panelTops.map((top) => frame.bottom - top + MARGIN));
  return { left: MARGIN, top: MARGIN, width: Math.max(1, frame.width - 2 * MARGIN), height: Math.max(1, frame.height - MARGIN - bottom) };
}

/** The box that holds them all: the nodes, and the lines that bend past them, so that none leaves the view. */
export function boundsOf(rects: readonly Rect[]): Box {
  const [left, right] = [Math.min(...rects.map((rect) => rect.x)), Math.max(...rects.map((rect) => rect.x + rect.width))];
  const [top, bottom] = [Math.min(...rects.map((rect) => rect.y)), Math.max(...rects.map((rect) => rect.y + rect.height))];
  return { left, right, top, bottom, width: Math.max(1, right - left), height: Math.max(1, bottom - top) };
}

/** Whether the box would have to be shrunk below what can be read to be seen whole. */
export function crowds(box: Box, room: Room): boolean {
  return Math.min(room.width / box.width, room.height / box.height) < FIT_MIN;
}

/**
 * Where the camera puts a box of the graph: a box that fits at its size keeps it, a larger one is shrunk to fit (never
 * below legible when the map is crowded). A crowded map starts at the top of the drawing; any other is centred.
 */
export function cameraFor(box: Box, extent: Extent, crowded: boolean): Camera {
  const { room, frame, half } = extent;
  const fits = Math.min(room.width / box.width, room.height / box.height);
  // A crowded map opens as wide as the room holds it (never smaller than legible), and is reached downward by moving it.
  const scale = fits >= 1 ? 1 : crowded ? Math.max(FIT_MIN, Math.min(1, room.width / box.width)) : Math.max(MIN_SCALE, fits);
  const [centreX, centreY] = [(box.left + box.right) / 2 - half.width, (box.top + box.bottom) / 2 - half.height];
  const x = room.left + room.width / 2 - frame.width / 2 - scale * centreX;
  const y = crowded
    ? room.top - frame.height / 2 - scale * (box.top - half.height)
    : room.top + room.height / 2 - frame.height / 2 - scale * centreY;
  return { x, y, scale };
}

export function zoomed(camera: Camera, factor: number): Camera {
  return { ...camera, scale: Math.max(MIN_SCALE, Math.min(MAX_SCALE, camera.scale * factor)) };
}

/**
 * The camera kept where the drawing can be seen: a drawing larger than the room (a crowded chapter) can be moved until its last
 * row stands whole above the band under the map and its first below the top; a smaller one stays inside the room.
 */
export function kept(camera: Camera, extent: Extent | null): Camera {
  if (!extent) return camera;
  const { box, room, frame, half } = extent;
  const scale = camera.scale;
  return {
    ...camera,
    x: keptAlong({ start: box.left - half.width, end: box.right - half.width }, { start: room.left, size: room.width }, { centre: frame.width / 2, offset: camera.x, scale }),
    y: keptAlong({ start: box.top - half.height, end: box.bottom - half.height }, { start: room.top, size: room.height }, { centre: frame.height / 2, offset: camera.y, scale }),
  };
}

/**
 * Where the camera may stand along one axis: a drawing longer than the room is moved until its far edge stands on the room's end and
 * its near edge on the room's start; a shorter one stays inside the room.
 */
function keptAlong(drawing: { start: number; end: number }, room: { start: number; size: number }, camera: { centre: number; offset: number; scale: number }): number {
  const [near, far] = [camera.centre + camera.offset + camera.scale * drawing.start, camera.centre + camera.offset + camera.scale * drawing.end];
  // The offsets that put the near edge on the room's start and the far edge on its end.
  const [atStart, atEnd] = [camera.offset + (room.start - near), camera.offset + (room.start + room.size - far)];
  return far - near > room.size ? Math.min(atStart, Math.max(atEnd, camera.offset)) : Math.min(atEnd, Math.max(atStart, camera.offset));
}

/**
 * The window narrowed or widened under the drawing: it stays where it was on screen, or moves just enough to keep in it
 * the chosen root, which stands at `chosen` across the graph.
 */
export function beside(camera: Camera, before: Size, now: Size, chosen: number | null): Camera {
  const [x, y] = [camera.x + (before.width - now.width) / 2, camera.y + (before.height - now.height) / 2];
  const at = chosen === null ? 0 : now.width / 2 + x + camera.scale * (chosen - GRAPH.width / 2);
  return { ...camera, x: x - Math.max(0, at + NODE_ROOM - now.width), y };
}
