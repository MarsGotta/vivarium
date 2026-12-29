import { ChangeDetectionStrategy, Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { KiAlert, KiButton, KiDialog, KiIcon } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { SpeciesEdit, ViewKind } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { complete, type LevelDraft } from '../../rules/level-form';
import { chainOf } from '../../rules/level-words';
import { WorkViewsStore } from '../../state/work-views.store';
import { WorkStore } from '../../state/work.store';
import { Toast } from '../../shared/toast';
import { LevelRows } from '../levels';
import { Choice } from './choice';
import { type Question, aboveQuestion, dropQuestion, levelAbove, swapQuestion } from '../../rules/tree-questions';
import { viewReason } from '../../rules/view-reason';

/** How long «Deshacer» stands after a change. */
const UNDO = 8000;
const SPECIES = ['free', 'long-form-narrative'];
const ICONS: Readonly<Record<ViewKind, string>> = { chronology: 'milestone', discoveries: 'key-round', material: 'library', calendar: 'calendar-days' };

/** «Ajustes del árbol» (AjustesArbol): what the species of this work decides, each change saved at once. */
@Component({
  selector: 'vv-tree-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Choice, KiAlert, KiButton, KiDialog, KiIcon, LevelRows, Toast],
  templateUrl: './tree-settings.html',
  styleUrl: './tree-settings.css',
})
export class TreeSettings {
  private readonly store = inject(WorkStore);
  private readonly engine = inject(Engine);
  protected readonly views = inject(WorkViewsStore);
  protected readonly copy = es.treeSettings;
  protected readonly divisions = es.divisions;
  protected readonly icons = ICONS;
  protected readonly work = this.store.work;
  protected readonly species = this.store.species;
  protected readonly page = computed(() => {
    const [kind, tree] = [this.species(), this.work()];
    return kind && tree ? { kind, tree } : null;
  });
  private readonly levels = computed(() => {
    const species = this.species();
    const types = this.work()?.types ?? [];
    if (!species) return [];
    return species.own ? species.levels : chainOf(species.levels, types);
  });
  /** The rows as she types in them. */
  protected readonly drafts = linkedSignal<readonly LevelDraft[]>(() => this.levels().map((one) => ({ ...one, proposed: false })));
  protected readonly others = computed(() => SPECIES.filter((id) => id !== this.species()?.id));
  protected readonly unknown = computed(() => !SPECIES.includes(this.species()?.id ?? '') && this.species()?.own === true);
  protected readonly speciesName = computed(() => this.copy.names[this.species()?.id ?? ''] ?? this.species()?.title ?? '');
  protected readonly numberNote = computed(() => {
    if (this.species()?.numbers === 'none') return this.copy.unnumberedNote;
    const drafts = this.drafts();
    const [top] = drafts;
    const unit = drafts.at(-1);
    if (!top || !unit) return '';
    const note = drafts.length > 1 ? this.copy.numberedNote : this.copy.numberedOne;
    return fill(note, { top: top.singular, unit: unit.singular.toLocaleLowerCase('es') });
  });
  protected readonly question = signal<Question | null>(null);
  protected readonly choosing = signal(false);
  protected readonly naming = signal(false);
  protected readonly failed = signal('');
  protected readonly toast = signal<{ readonly text: string; readonly undo: (() => Promise<unknown>) | null } | null>(null);
  private timer: ReturnType<typeof setTimeout> | undefined;

  private async done(change: () => Promise<unknown>, failed: string = this.copy.failed): Promise<boolean> {
    this.failed.set('');
    this.question.set(null);
    this.choosing.set(false);
    try {
      await change();
      this.views.reload();
      return true;
    } catch {
      this.failed.set(failed);
      return false;
    }
  }

  private async save(edit: SpeciesEdit): Promise<void> {
    const work = this.work()?.id;
    if (!work) return;
    const saved = await this.store.retree(() => this.engine.setSpecies(work, edit));
    if (!saved) throw new Error('not saved');
    const name = this.species()?.outlineName;
    if (edit.outlineName !== undefined && name) await this.engine.outlineRenamed(work, name);
  }

  /** Saves a change and offers to take it back. */
  protected async change(edit: SpeciesEdit, back: SpeciesEdit, text: string = this.copy.saved): Promise<void> {
    if (!await this.done(() => this.save(edit))) return;
    this.offer(text, () => this.done(() => this.save(back)));
  }

  /** Says what changed, with «Deshacer» for a while. */
  private offer(text: string, undo: () => Promise<unknown>): void {
    clearTimeout(this.timer);
    this.toast.set({ text, undo });
    this.timer = setTimeout(() => this.toast.set(null), UNDO);
  }

  protected async undo(): Promise<void> {
    const back = this.toast()?.undo;
    this.toast.set(null);
    await back?.();
  }

  /** A level put on or taken away goes back as the engine remembers it, unless something was written since. */
  private undoLevel(work: string): Promise<unknown> {
    return this.done(async () => {
      if (!await this.store.retree(() => this.engine.undoLevel(work))) throw new Error('not undone');
    }, this.copy.written);
  }

  protected rename(): void {
    const next = this.drafts();
    const before = this.levels();
    if (!complete(next)) return;
    const strip = next.map(({ id, singular, plural, gender, numbered }) => ({ id, singular: singular.trim(), plural, gender, numbered }));
    if (JSON.stringify(strip) === JSON.stringify(before)) return;
    const renamed = strip.find((one, at) => one.singular !== before[at]?.singular);
    const text = renamed ? fill(this.copy.renamed, { plural: renamed.plural.toLocaleLowerCase('es') }) : this.copy.saved;
    void this.change({ levels: strip }, { levels: [...before] }, text);
  }

  protected setOutline(value: string): void {
    const before = this.species()?.outlineName ?? '';
    const name = value.trim();
    if (name && name !== before) void this.change({ outlineName: name }, { outlineName: before });
  }

  protected setMaterial(value: string): void {
    const before = this.views.materialName();
    const name = value.trim();
    this.naming.set(false);
    if (name && name !== before) void this.change({ materialName: name }, { materialName: before });
  }

  protected addLevel(): void {
    const work = this.work();
    if (!work) return;
    const over = levelAbove(this.drafts());
    const run = async (): Promise<unknown> => {
      const added = await this.done(async () => {
        if (!await this.store.retree(() => this.engine.addLevel(work.id, over))) throw new Error('not added');
      });
      if (added) this.offer(this.copy.added, () => this.undoLevel(work.id));
      return added;
    };
    const asked = aboveQuestion(this.drafts(), work.nodes, over);
    if (asked) this.question.set({ ...asked, run });
    else void run();
  }

  protected removeLevel(at: number): void {
    const work = this.work();
    const gone = this.drafts()[at];
    if (!work || !gone) return;
    const note = fill(agree(this.copy.drop.note, gone.gender === 'feminine' ? 'feminine' : 'masculine'), { plural: gone.plural.toLocaleLowerCase('es') });
    const run = async (): Promise<unknown> => {
      const removed = await this.done(async () => {
        if (!await this.store.retree(() => this.engine.removeLevel(work.id, gone.id, note))) throw new Error('not removed');
      }, this.copy.drop.refused);
      if (removed) this.offer(this.copy.removed, () => this.undoLevel(work.id));
      return removed;
    };
    const asked = dropQuestion(this.drafts(), work.nodes, at);
    if (asked) this.question.set({ ...asked, run });
    else void run();
  }

  protected async swap(species: string): Promise<void> {
    this.choosing.set(false);
    const options = await this.engine.newTreeOptions().catch(() => null);
    const known = options?.kits.find((kit) => kit.id === species);
    this.question.set({ ...swapQuestion(species, known), run: () => this.done(() => this.save({ species })) });
  }

  protected askSpecies(): void {
    const [only, more] = this.others();
    if (only && !more) void this.swap(only);
    else this.choosing.set(true);
  }

  /** Why a view is there, with how much it has to show. */
  protected reason(kind: ViewKind): string {
    return viewReason(kind, { datedRoots: this.views.datedRoots(), knowingRoots: this.views.knowingRoots(), materialCount: this.views.materialCount() });
  }
}
