import { Injectable, inject, signal } from '@angular/core';
import { Engine } from '../engine/engine.service';
import { WorkStore } from './work.store';

/** How long what another hand changed stays marked. */
const MARK_MS = 2600;

/** Which of the Escaleta's two views stands in its Vista (P19): the Recorrido or the Tablero. */
export type OutlineMode = 'recorrido' | 'tablero';

/**
 * What the author chose in the Escaleta's views while the app runs, work by work: the view, the station whose parts the
 * Recorrido opens below it, the lines it draws, whether the Tablero hides what is published and what the units said the last
 * time she looked, so that what another hand changes is marked for a moment.
 * The engine holds none of it. It also follows the name the author gives the outline in Ajustes, which another window writes.
 */
@Injectable({ providedIn: 'root' })
export class OutlineViewsStore {
  private readonly work = inject(WorkStore);
  private readonly modes = signal<ReadonlyMap<string, OutlineMode>>(new Map());
  private readonly stations = signal<ReadonlyMap<string, string>>(new Map());
  private readonly lines = signal<ReadonlyMap<string, readonly string[]>>(new Map());
  private readonly cardsOnly = signal<ReadonlySet<string>>(new Set());
  readonly hidePublished = signal(false);
  readonly rulesOpen = signal(false);
  /** The units marked as just changed. */
  readonly marked = signal<ReadonlySet<string>>(new Set());
  private readonly said = new Map<string, ReadonlyMap<string, string>>();

  constructor() {
    void inject(Engine)
      .onOutlineRenamed(({ workId, name }) => this.renamed(workId, name))
      .catch(() => undefined);
  }

  mode(workId: string): OutlineMode {
    return this.modes().get(workId) ?? 'recorrido';
  }

  /** Whether the outline of a work has its two views: a kit with no outline shows its paragraphs as cards instead. */
  drawn(workId: string): boolean {
    return !this.cardsOnly().has(workId);
  }

  setDrawn(workId: string, drawn: boolean): void {
    if (this.drawn(workId) === drawn) return;
    this.cardsOnly.update((works) => new Set(drawn ? [...works].filter((id) => id !== workId) : [...works, workId]));
  }

  choose(workId: string, mode: OutlineMode): void {
    this.modes.update((modes) => new Map(modes).set(workId, mode));
  }

  /** The station the author opened below the Recorrido, when she opened one. */
  station(workId: string): string | null {
    return this.stations().get(workId) ?? null;
  }

  openStation(workId: string, id: string): void {
    this.stations.update((stations) => new Map(stations).set(workId, id));
  }

  /** The lines the author chose to draw, or null while she has not chosen. */
  chosenLines(workId: string): readonly string[] | null {
    return this.lines().get(workId) ?? null;
  }

  /** Draws a line or stops drawing it, starting from what is drawn now. */
  toggleLine(workId: string, root: string, drawn: readonly string[]): void {
    const next = drawn.includes(root) ? drawn.filter((id) => id !== root) : [...drawn, root];
    this.lines.update((lines) => new Map(lines).set(workId, next));
  }

  private readonly nouns = signal<ReadonlyMap<string, string>>(new Map());

  /** What the work's kit calls a station, once its outline was read. */
  stationNoun(workId: string): string | null {
    return this.nouns().get(workId) ?? null;
  }

  setStationNoun(workId: string, noun: string): void {
    this.nouns.update((nouns) => new Map(nouns).set(workId, noun));
  }

  seen(workId: string): ReadonlyMap<string, string> | null {
    return this.said.get(workId) ?? null;
  }

  remember(workId: string, units: ReadonlyMap<string, string>): void {
    this.said.set(workId, units);
  }

  /** Marks units for a moment; the mark goes away by itself. */
  mark(units: readonly string[]): void {
    if (!units.length) return;
    this.marked.update((marked) => new Set([...marked, ...units]));
    setTimeout(() => this.marked.update((marked) => new Set([...marked].filter((unit) => !units.includes(unit)))), MARK_MS);
  }

  /** The outline of an open work has a new name: every place that names it reads it from the work. */
  private renamed(workId: string, name: string): void {
    this.work.work.update((work) =>
      work && work.id === workId
        ? { ...work, documents: work.documents.map((document) => (document.kind === 'outline' ? { ...document, name } : document)) }
        : work,
    );
  }
}
