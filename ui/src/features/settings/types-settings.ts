import { ChangeDetectionStrategy, Component, computed, inject, resource, signal } from '@angular/core';
import { KiButton, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TypeInfo, WorkType, WorkTypes } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { WorkTypesStore } from '../../state/tree/work-types.store';
import { OutlineNameSetting } from './outline-name-setting';
import { TypeForm } from './type-form';
import { Waits } from '../../shared/waits';
import { Wait } from '../../shared/wait';

/** A type as the form edits it. */
type Draft = TypeInfo;

const BLANK: Draft = {
  id: '', label: '', noun: '', plural: '', gender: 'feminine', numbering: 'none', numerals: 'arabic',
  publishable: false, holdsPlan: false, spansDays: false, groups: false, hasScenes: false, verse: false, children: [],
};

/**
 * The «Tipos» panel of Ajustes: the types a work's branches may have. The kit only suggests them; here
 * the author adds her own, changes the kit's for this work and says what each does.
 */
@Component({
  selector: 'vv-types-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiOption, KiSelect, OutlineNameSetting, TypeForm, Waits, Wait],
  templateUrl: './types-settings.html',
  styleUrl: './types-settings.css',
})
export class TypesSettings {
  private readonly engine = inject(Engine);
  private readonly own = inject(WorkTypesStore);
  protected readonly copy = es.types;
  protected readonly changed = signal(0);
  protected readonly chosen = signal<string | null>(null);
  protected readonly editing = signal<Draft | null>(null);
  protected readonly problem = signal<string | null>(null);
  protected readonly busy = signal(false);

  protected readonly works = resource({
    params: () => this.changed(),
    loader: async () => {
      const status = await this.engine.spaceStatus();
      return status.kind === 'space' ? status.works.filter((work) => !work.missing) : [];
    },
  });
  /** The work open in the main window when Ajustes was opened: the list starts there. */
  private readonly opened = resource({ loader: () => this.engine.openWorkId().catch(() => null) });
  protected readonly work = computed(() => {
    const works = this.works.value() ?? [];
    const opened = this.opened.value();
    return this.chosen() ?? works.find((work) => work.id === opened)?.id ?? works[0]?.id ?? null;
  });
  protected readonly types = resource({
    params: () => ({ work: this.work(), changed: this.changed() }),
    loader: async ({ params }): Promise<WorkTypes | null> => (params.work ? this.engine.workTypes(params.work) : null),
  });
  protected readonly list = computed(() => this.types.value()?.types ?? []);
  protected readonly others = computed(() => this.list().filter((entry) => entry.info.id !== this.editing()?.id));

  protected pick(event: Event): void {
    this.chosen.set((event.target as HTMLInputElement).value);
    this.editing.set(null);
  }

  protected origin(entry: WorkType): string {
    return entry.origin === 'kit' ? this.copy.kit : entry.origin === 'changed' ? this.copy.changed : this.copy.custom;
  }

  protected use(entry: WorkType): string {
    return entry.inUse > 0 ? fill(this.copy.inUse, { count: String(entry.inUse) }) : this.copy.unused;
  }

  protected flags(info: TypeInfo): string {
    const c = this.copy;
    const words: string[] = [];
    if (info.publishable) words.push(c.publishable);
    if (info.holdsPlan) words.push(c.holdsPlan);
    if (info.spansDays) words.push(c.spansDays);
    if (info.groups) words.push(c.groups);
    if (info.hasScenes) words.push(c.hasScenes);
    return words.join(' · ');
  }

  protected canRemove(entry: WorkType): boolean {
    return entry.origin !== 'kit' && (entry.inUse === 0 || entry.origin === 'changed');
  }

  protected add(): void {
    this.problem.set(null);
    this.editing.set({ ...BLANK });
  }

  protected edit(entry: WorkType): void {
    this.problem.set(null);
    this.editing.set({ ...entry.info, children: [...entry.info.children] });
  }

  protected cancel(): void {
    this.editing.set(null);
  }

  protected readonly canSave = computed(() => {
    const draft = this.editing();
    return !!draft && draft.label.trim() !== '' && draft.noun.trim() !== '' && draft.plural.trim() !== '';
  });

  protected async save(): Promise<void> {
    const draft = this.editing();
    const work = this.work();
    if (!draft || !work || this.busy() || !this.canSave()) return;
    this.busy.set(true);
    this.problem.set(null);
    try {
      await this.own.save(work, draft);
      this.editing.set(null);
      this.changed.update((count) => count + 1);
    } catch {
      this.problem.set(this.copy.saveFailed);
    } finally {
      this.busy.set(false);
    }
  }

  protected async remove(entry: WorkType): Promise<void> {
    const work = this.work();
    if (!work || this.busy() || !this.canRemove(entry)) return;
    this.busy.set(true);
    this.problem.set(null);
    try {
      await this.own.remove(work, entry.info.id);
      this.changed.update((count) => count + 1);
    } catch {
      this.problem.set(this.copy.removeFailed);
    } finally {
      this.busy.set(false);
    }
  }
}
