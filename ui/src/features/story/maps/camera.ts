import { afterNextRender, afterRenderEffect, computed, DestroyRef, ElementRef, inject, signal } from '@angular/core';
import { beside, boundsOf, cameraFor, crowds, kept, ORIGIN, packingRoom, roomOf, zoomed, type Box, type Camera, type Extent, type Rect, type Size } from '../../../rules/story/map-camera';
import type { MapLayout, PlacedNode } from '../../../rules/story/map-layout';

/** How long the window of the map may take to settle beside the panel, from the moment the panel starts to take its room. */
const HOLD_MS = 600;
const PANS = new Map([['ArrowLeft', [-40, 0]], ['ArrowRight', [40, 0]], ['ArrowUp', [0, -40]], ['ArrowDown', [0, 40]]]);

/** What the camera asks of the map it looks at. Each is read inside its effects, which therefore follow it. */
export interface Looked {
  /** What is drawn: the camera is fitted anew when this changes, not when a filter moves a node. */
  scope(): string;
  layout(): MapLayout | null;
  drawn(): MapLayout | null;
  /** «Alrededor de» fits whole; a crowded «Todo» or chapter opens readable and is reached by moving it. */
  fitsWhole(): boolean;
  chosen(): PlacedNode | undefined;
}

/**
 * The camera over the map's drawing: fitted when the map opens and when its scope changes, moved and zoomed by the author,
 * and held in place while the panel takes its room. It reads the sizes from the screen; `rules/story/map-camera` decides.
 * Made where the map is, and gone with it.
 */
export class MapCamera {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly at = signal(ORIGIN);
  private readonly usual = signal<Size | undefined>(undefined);
  /** The room the map has at its usual size, without its margins: «Todo» packs to fit it. */
  readonly room = this.usual.asReadonly();
  readonly transform = computed(() => {
    const { x, y, scale } = this.at();
    return `translate(${x}px, ${y}px) scale(${scale})`;
  });
  /** The size of the map's window now. */
  private frame: Size | null = null;
  /** The panel is opening for what the author chose: until then the map keeps its place, instead of being fitted again. */
  private holdingUntil = 0;
  private fitted = '';
  private extent: Extent | null = null;
  private drag: { pointer: number; x: number; y: number } | null = null;

  /** `left` is where the camera stood when the author left, put back once the map is drawn again. */
  constructor(private readonly looked: Looked, private left: Camera | null) {
    this.watchRoom();
    this.followScope();
    this.followReach();
  }

  /** Where the camera stands, to be put back another time. */
  place(): Camera {
    return this.at();
  }

  /** The author asked for something else than what she left: the map is fitted to it. */
  forget(): void {
    this.left = null;
  }

  reset(): void {
    this.at.set(ORIGIN);
  }

  /** The panel is about to open. However long it takes: on a busy computer it may be more than a moment. */
  awaitPanel(): void {
    this.holdingUntil = Infinity;
  }

  zoom(factor: number): void {
    this.at.update((camera) => kept(zoomed(camera, factor), this.extent));
  }

  /**
   * Puts the map in view, in the part the floating pieces leave free (the legend and the zoom below), never larger than it is
   * drawn. «Alrededor de» fits whole. «Todo» and «Un capítulo» open readable: when everything would be shrunk below legible,
   * they open at legible size from the top of the drawing (the people first), and the rest is reached by panning. The scale
   * is the whole map's, never its first block's alone, so that a map that fits at a legible size opens whole (fix pass T2).
   */
  fit(): void {
    const measured = this.measure();
    if (!measured) {
      this.reset();
      return;
    }
    const { nodes, extent, crowded } = measured;
    this.extent = extent;
    // A crowded map opens on its roots (the lines that bend far out are reached by moving it), so that none is cut at the sides.
    this.at.set(cameraFor(crowded ? nodes : extent.box, extent, crowded));
  }

  startPan(event: PointerEvent): void {
    if (event.button !== 0 || event.target !== event.currentTarget) return;
    const surface = event.currentTarget as HTMLElement;
    surface.setPointerCapture(event.pointerId);
    this.drag = { pointer: event.pointerId, x: event.clientX, y: event.clientY };
  }

  movePan(event: PointerEvent): void {
    const drag = this.drag;
    if (drag?.pointer !== event.pointerId) return;
    this.pan(event.clientX - drag.x, event.clientY - drag.y);
    this.drag = { pointer: drag.pointer, x: event.clientX, y: event.clientY };
  }

  stopPan(): void {
    this.drag = null;
  }

  keyboardPan(event: KeyboardEvent): void {
    const delta = PANS.get(event.key);
    if (!delta || event.target !== event.currentTarget) return;
    event.preventDefault();
    this.pan(delta[0], delta[1]);
  }

  /** Two fingers on the trackpad, or the wheel, move the drawing as dragging it does. */
  wheelPan(event: WheelEvent): void {
    if (event.ctrlKey) return;
    event.preventDefault();
    this.pan(-event.deltaX, -event.deltaY);
  }

  private pan(dx: number, dy: number): void {
    this.at.update((camera) => kept({ ...camera, x: camera.x + dx, y: camera.y + dy }, this.extent));
  }

  private watchRoom(): void {
    const watch = new ResizeObserver(([entry]) => this.resized(entry.contentRect));
    inject(DestroyRef).onDestroy(() => watch.disconnect());
    afterNextRender(() => {
      const map = this.host.nativeElement.querySelector<HTMLElement>('.map');
      if (map) watch.observe(map);
    });
  }

  private resized({ width, height }: Size): void {
    if (!width || !height) return;
    const before = this.frame;
    this.frame = { width, height };
    if (before && performance.now() < this.holdingUntil) {
      this.holdingUntil = Math.min(this.holdingUntil, performance.now() + HOLD_MS);
      this.hold(before);
    } else this.usual.set(packingRoom(this.frame));
  }

  /** The panel took part of the window: the drawing stays where it was on screen, or moves just enough to keep the chosen root in it. */
  private hold(before: Size): void {
    const now = this.frame ?? before;
    this.at.update((camera) => beside(camera, before, now, this.looked.chosen()?.x ?? null));
    // Written at once, in the frame the panel opens: a frame later the drawing would be seen to jump.
    this.host.nativeElement.querySelector<HTMLElement>('.graph')?.style.setProperty('transform', this.transform());
  }

  private followScope(): void {
    afterRenderEffect(() => {
      const nodes = this.looked.layout()?.nodes.length ?? 0;
      const room = this.room();
      const key = `${this.looked.scope()}|${room?.width}x${room?.height}`;
      if (!nodes || this.fitted === key) return;
      this.fitted = key;
      this.fit();
      if (this.left) this.at.set(this.left);
      this.left = null;
    });
  }

  /**
   * The part the camera may reach follows the drawing, not only the last fit: a type switched on, a root or a line added makes it larger
   * (or smaller), and the camera stays where it is. A map with nothing drawn keeps none.
   */
  private followReach(): void {
    afterRenderEffect(() => {
      this.looked.layout();
      this.looked.drawn();
      this.extent = this.measure()?.extent ?? null;
    });
  }

  /** What the drawing takes now and the room it has, or none when nothing is drawn. */
  private measure(): { nodes: Box; extent: Extent; crowded: boolean } | null {
    const root = this.host.nativeElement;
    const map = root.querySelector<HTMLElement>('.map');
    const graph = root.querySelector<HTMLElement>('.graph');
    const nodes = [...(graph?.querySelectorAll<HTMLElement>('.vv-node') ?? [])].map(rectOf);
    if (!map || !graph || !nodes.length) return null;
    const { width, height, bottom } = map.getBoundingClientRect();
    const room = roomOf({ width, height, bottom }, [...root.querySelectorAll('.legend, .zoom')].map((panel) => panel.getBoundingClientRect().top));
    const lines = [...graph.querySelectorAll<SVGPathElement>('svg path[data-from]')].map((line) => line.getBBox());
    const box = boundsOf([...nodes, ...lines]);
    const half = { width: graph.offsetWidth / 2, height: graph.offsetHeight / 2 };
    const crowded = !this.looked.fitsWhole() && crowds(box, room);
    return { nodes: boundsOf(nodes), extent: { box, room, frame: { width, height }, half }, crowded };
  }
}

/** Where a node is drawn in the graph: its style holds its middle. */
function rectOf(node: HTMLElement): Rect {
  const { offsetWidth: width, offsetHeight: height } = node;
  return { x: parseFloat(node.style.left) - width / 2, y: parseFloat(node.style.top) - height / 2, width, height };
}
