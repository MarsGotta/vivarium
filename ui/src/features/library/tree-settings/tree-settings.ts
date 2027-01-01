import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, linkedSignal, signal, untracked } from '@angular/core';
import { KiAlert, KiButton, KiDialog, KiIcon } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { SpeciesEdit, ViewKind } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { complete, type LevelDraft } from '../../../rules/tree/level-form';
import { chainOf } from '../../../rules/tree/level-words';
import { CentreStore } from '../../../state/shell/centre.store';
import { WorkViewsStore } from '../../../state/story/work-views.store';
import { EngineWritesStore } from '../../../state/writing/engine-writes.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { type Notice, Notices } from '../../../state/base/notices.store';
import { LevelRows } from '../../tree';
import { Choice } from './choice';
import { type Question, aboveQuestion, dropQuestion, levelAbove, swapQuestion } from '../../../rules/tree/tree-questions';
import { viewReason } from '../../../rules/tree/view-reason';
import { QuestionDialog } from '../../../shared/question-dialog';

const ICONS: Readonly<Record<ViewKind, string>> = { chronology: 'milestone', discoveries: 'key-round', material: 'library', calendar: 'calendar-days' };

/** «Ajustes del árbol» (AjustesArbol): what the species of this work decides, each change saved at once. */
@Component({
  selector: 'vv-tree-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Choice, KiAlert, KiButton, KiDialog, KiIcon, LevelRows, QuestionDialog],
  templateUrl: './tree-settings.html',
  styleUrl: './tree-settings.css',
})
export class TreeSettings {
  private readonly writes = inject(EngineWritesStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  protected readonly views = inject(WorkViewsStore);
  protected readonly copy = es.treeSettings;
  protected readonly divisions = es.divisions;
  protected readonly icons = ICONS;
  protected readonly work = this.openWork.work;
  protected readonly species = this.openWork.species;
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
  private readonly chosen = computed(() => this.species()?.choices.find((one) => one.id === this.species()?.id));
  protected readonly others = computed(() => this.species()?.choices.filter((one) => one.id !== this.species()?.id) ?? []);
  protected readonly unknown = computed(() => !this.chosen() && this.species()?.own === true);
  protected readonly speciesName = computed(() => this.chosen()?.name ?? this.species()?.title ?? '');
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
  private readonly notices = inject(Notices);
  private readonly centre = inject(CentreStore);
  /** The notice of the last change, which goes with the settings: its «Deshacer» is theirs. */
  private told: Notice | null = null;

  constructor() {
    inject(DestroyRef).onDestroy(() => this.notices.drop(this.told));
    // The page stays after she leaves it, hidden: what it offers goes then too.
    effect(() => {
      if (this.centre.view() !== 'tree-settings') untracked(() => this.notices.drop(this.told));
    });
  }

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
    const saved = await this.writes.setSpecies(work, edit);
    if (!saved) throw new Error('not saved');
    const name = this.species()?.outlineName;
    if (edit.outlineName !== undefined && name) await this.engine.outlineRenamed(work, name);
  }

  /** Saves a change and offers to take it back. */
  protected async change(edit: SpeciesEdit, back: SpeciesEdit, text: string = this.copy.saved): Promise<void> {
    if (!await this.done(() => this.save(edit))) return;
    this.offer(text, () => this.done(() => this.save(back)));
  }

  /** Says what changed, with «Deshacer» for a while; nothing when she left while it was being saved. */
  private offer(text: string, undo: () => Promise<unknown>): void {
    if (this.centre.view() !== 'tree-settings') return;
    this.told = this.notices.say({ text, icon: 'check', action: { label: this.copy.undo, run: () => void undo() } });
  }

  /** A level put on or taken away goes back as the engine remembers it, unless something was written since. */
  private undoLevel(work: string): Promise<unknown> {
    return this.done(async () => {
      if (!await this.writes.undoLevel(work)) throw new Error('not undone');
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
        if (!await this.writes.addLevel(work.id, over)) throw new Error('not added');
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
        if (!await this.writes.removeLevel(work.id, gone.id, note)) throw new Error('not removed');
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
    if (only && !more) void this.swap(only.id);
    else this.choosing.set(true);
  }

  /** Why a view is there, with how much it has to show. */
  protected reason(kind: ViewKind): string {
    return viewReason(kind, { datedRoots: this.views.datedRoots(), knowingRoots: this.views.knowingRoots(), materialCount: this.views.materialCount() });
  }
}
