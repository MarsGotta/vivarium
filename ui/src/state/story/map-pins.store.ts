import { Injectable, computed, inject, linkedSignal, resource, signal } from '@angular/core';
import type { MapPin } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { broughtBack, putBack, type Pins } from '../../rules/story/map-pins';

/**
 * The nodes of a map the author put in place, by root: her own choice, which the engine keeps. Also the node she is
 * moving, drawn where the pointer holds it before it is kept. Each map has its own.
 */
@Injectable()
export class MapPinsStore {
  private readonly engine = inject(Engine);
  private readonly work = signal<() => string>(() => '');
  private readonly saved = resource({
    params: () => {
      const work = this.work()();
      return work ? { work } : undefined;
    },
    loader: ({ params }) => this.engine.mapPins(params.work).catch(() => []),
  });
  private readonly kept = linkedSignal<Pins>(() => new Map((this.saved.hasValue() ? this.saved.value() : []).map((pin) => [pin.root, { x: pin.x, y: pin.y }] as const)));
  private readonly held = signal<MapPin | null>(null);
  /** The pins the map is drawn with: the kept ones, and the node being moved over them. */
  readonly drawn = computed(() => {
    const moving = this.held();
    return moving ? new Map(this.kept()).set(moving.root, { x: moving.x, y: moving.y }) : this.kept();
  });
  /** Whether the author has put some node in place. */
  readonly any = computed(() => this.kept().size > 0);

  /** The work whose map this is: the map says it where it is made. */
  follow(work: () => string): void {
    this.work.set(work);
  }

  move(at: MapPin): void {
    this.held.set(at);
  }

  /** The move was given up: the node goes back where it was. */
  release(): void {
    this.held.set(null);
  }

  /** The node was put down: it stays there. A failed write leaves it, and it alone, where it was. */
  put(at: MapPin): void {
    this.release();
    const before = this.kept();
    const placed = { x: at.x, y: at.y };
    this.kept.set(new Map(before).set(at.root, placed));
    void this.engine.pinMapNode(this.work()(), at.root, at.x, at.y).catch(() => this.kept.update((now) => putBack(now, before, at.root, placed)));
  }

  /** «Reordenar»: the links place every node again. */
  clear(): void {
    const before = this.kept();
    this.kept.set(new Map());
    void this.engine.clearMapPins(this.work()()).catch(() => this.kept.update((now) => broughtBack(now, before)));
  }
}
