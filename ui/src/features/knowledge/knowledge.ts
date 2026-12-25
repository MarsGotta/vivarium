import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, resource, signal } from '@angular/core';
import { KiButton, KiEmptyState, KiOption, KiSelect, KiSwitch } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { KnowsCell, KnowsPerson, KnowsSecret, WhoKnows } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { COLUMNS, episodes, initials, shortName } from '../../rules/who-knows';
import { ViewMemory } from '../../state/view-memory';
import { Wait } from '../../shared/wait';
import type { Chosen } from './chosen';
import { KnowledgeNotes } from './knowledge-notes';
import { KnowsCross } from './knows-cross';
import { KnowsDetail } from './knows-detail';

/** Where she stood in the view, kept for when she comes back with ⌘[. */
interface Stood {
  readonly through: string | null;
  readonly drafts: boolean;
  readonly cross: Cross | null;
}

interface Cross {
  readonly secret: string;
  readonly who: string;
}

/**
 * Raíces › Quién sabe qué (P22): secrets in rows and characters in columns, at the end of the part she chooses, computed from
 * the secrets' own files. Nothing is kept here: a change at the right changes the secret.
 */
@Component({
  selector: 'vv-who-knows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, KiOption, KiSelect, KiSwitch, KnowledgeNotes, KnowsCross, KnowsDetail, Wait],
  templateUrl: './knowledge.html',
  styleUrl: './knowledge.css',
})
export class WorkKnowledge {
  readonly workId = input.required<string>();
  private readonly engine = inject(Engine);
  private readonly memory = inject(ViewMemory);
  protected readonly copy = es.whoKnows;
  private readonly stood = this.memory.recall<Stood>('whoKnows');
  protected readonly through = signal(this.stood?.through ?? null);
  protected readonly drafts = signal(this.stood?.drafts ?? true);
  private readonly cross = signal<Cross | null>(this.stood?.cross ?? null);
  protected readonly view = resource({
    params: () => ({ work: this.workId(), through: this.through(), drafts: this.drafts() }),
    loader: ({ params }) => this.engine.whoKnows(params.work, params.through, params.drafts),
  });
  /** The table as last read: a change of moment keeps it on screen while the next one is computed. */
  protected readonly table = linkedSignal<WhoKnows | undefined, WhoKnows | null>({
    source: () => (this.view.hasValue() ? this.view.value() : undefined),
    computation: (found, before) => found ?? before?.value ?? null,
  });
  protected readonly episodes = computed(() => episodes(this.table()?.moments ?? [], this.table()?.moment ?? null));
  protected readonly all = signal(false);
  protected readonly people = computed(() => this.table()?.people ?? []);
  protected readonly columns = computed(() => (this.all() ? this.people() : this.people().slice(0, COLUMNS)));
  protected readonly more = computed(() => {
    const count = this.people().length - COLUMNS;
    if (count < 1) return '';
    if (this.all()) return this.copy.fewer;
    return count === 1 ? this.copy.more.one : fill(this.copy.more.many, { count: String(count) });
  });
  protected readonly grid = computed(() => `200px repeat(${Math.max(1, this.columns().length)}, minmax(64px, 1fr))`);
  protected readonly chosen = computed<Chosen | null>(() => {
    const cross = this.cross();
    const secret = this.table()?.secrets.find((one) => one.id === cross?.secret);
    const person = this.people().find((one) => one.id === cross?.who);
    const cell = secret?.cells.find((one) => one.who === cross?.who);
    return secret && person && cell ? { secret, person, cell } : null;
  });

  protected initials = initials;

  protected name(person: KnowsPerson): string {
    return shortName(person, this.people());
  }

  protected cellOf(secret: KnowsSecret, person: KnowsPerson): KnowsCell | undefined {
    return secret.cells.find((cell) => cell.who === person.id);
  }

  protected said(secret: KnowsSecret, person: KnowsPerson): string {
    const cell = this.cellOf(secret, person);
    const word = this.copy[cell?.state ?? 'unaware'];
    const since = cell && cell.state !== 'unaware' ? fill(this.copy.since, { state: word, since: cell.since ?? this.copy.always }) : word;
    return fill(this.copy.cell, { name: person.name, secret: secret.name, state: since.toLocaleLowerCase('es') });
  }

  protected atEnd(label: string): string {
    return fill(this.copy.atEnd, { label });
  }

  protected isOn(secret: string, who: string): boolean {
    return this.cross()?.secret === secret && this.cross()?.who === who;
  }

  protected choose(secret: string, who: string): void {
    this.cross.set({ secret, who });
    this.keep();
  }

  protected close(): void {
    this.cross.set(null);
    this.keep();
  }

  protected stand(event: Event): void {
    this.at((event.target as HTMLInputElement).value);
  }

  protected at(moment: string): void {
    this.through.set(moment);
    this.keep();
  }

  protected count(event: Event): void {
    this.drafts.set((event.target as HTMLInputElement).checked);
    this.keep();
  }

  protected keep(): void {
    this.memory.keep('whoKnows', { through: this.through(), drafts: this.drafts(), cross: this.cross() } satisfies Stood);
  }
}
