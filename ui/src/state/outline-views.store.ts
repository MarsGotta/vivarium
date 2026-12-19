import { Injectable, inject, signal } from '@angular/core';
import { Engine } from '../engine/engine.service';
import { WorkStore } from './work.store';

/** Which of the Escaleta's two views stands in its Vista (P19): the Recorrido or the Tablero. */
export type OutlineMode = 'recorrido' | 'tablero';

/** What the Tablero's cards are coloured by. */
export type CardColour = 'pov' | 'line';

/**
 * What the author chose in the Escaleta's views while the app runs, work by work: the view, the station whose parts the
 * Recorrido opens below it, the lines it draws, how the Tablero colours its cards and whether it hides what is published.
 * The engine holds none of it. It also follows the name the author gives the outline in Ajustes, which another window writes.
 */
@Injectable({ providedIn: 'root' })
export class OutlineViewsStore {
  private readonly work = inject(WorkStore);
  private readonly modes = signal<ReadonlyMap<string, OutlineMode>>(new Map());
  private readonly stations = signal<ReadonlyMap<string, string>>(new Map());
  private readonly lines = signal<ReadonlyMap<string, readonly string[]>>(new Map());
  readonly colour = signal<CardColour>('pov');
  readonly hidePublished = signal(false);
  readonly rulesOpen = signal(false);

  constructor() {
    void inject(Engine)
      .onOutlineRenamed(({ workId, name }) => this.renamed(workId, name))
      .catch(() => undefined);
  }

  mode(workId: string): OutlineMode {
    return this.modes().get(workId) ?? 'recorrido';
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

  /** The outline of an open work has a new name: every place that names it reads it from the work. */
  private renamed(workId: string, name: string): void {
    this.work.work.update((work) =>
      work && work.id === workId
        ? { ...work, documents: work.documents.map((document) => (document.kind === 'outline' ? { ...document, name } : document)) }
        : work,
    );
  }
}
