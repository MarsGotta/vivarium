import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiInput, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { GroupKind, MigrationGroup, MigrationItem } from '../../engine/bindings';
import { draftNotes, hasLabel } from '../../rules/bring-in';
import { MigrationStore } from '../../state/migration.store';
import { BringInDecisions } from './decisions';
import { BringInProblem } from './problem';
import { BringInSteps } from './steps';

const ICONS: Record<GroupKind, string> = { characters: 'user', relationships: 'link-2', secrets: 'lock', branches: 'git-branch' };

/** Step 3: the proposal by groups, each one accepted, corrected or discarded by the author. */
@Component({
  selector: 'vv-proposal-step',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [BringInDecisions, BringInProblem, BringInSteps, KiAlert, KiButton, KiIcon, KiInput, KiProgress],
  templateUrl: './proposal-step.html',
  styleUrl: './proposal-step.css',
})
export class ProposalStep {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  protected readonly editing = signal<string | null>(null);
  protected readonly name = signal('');
  protected readonly label = signal('');
  protected readonly groups = computed(() => this.store.view()?.groups ?? []);
  protected readonly group = computed<MigrationGroup | null>(() => this.groups()[this.store.selected()] ?? null);
  protected readonly notes = computed(() => {
    const group = this.group();
    return group ? draftNotes(group) : [];
  });
  protected readonly count = computed(() => fill(this.copy.reviewedCount, { done: String(this.store.reviewed()), total: String(this.groups().length) }));
  protected readonly percent = computed(() => (this.groups().length === 0 ? 0 : Math.round((this.store.reviewed() / this.groups().length) * 100)));
  protected readonly ready = computed(() => this.groups().length > 0 && this.store.reviewed() === this.groups().length && this.store.undecided() === 0);
  protected readonly position = computed(() => fill(this.copy.groupOf, { n: String(this.store.selected() + 1), total: String(this.groups().length) }));

  protected icon(group: MigrationGroup): string {
    return group.decision === 'accepted' ? 'circle-check' : ICONS[group.kind];
  }

  protected meta(group: MigrationGroup): string {
    return group.decision === 'pending' ? String(group.items.length) : this.copy.decided[group.decision];
  }

  protected itemIcon(): string {
    const kind = this.group()?.kind;
    return kind ? ICONS[kind] : 'user';
  }

  protected fieldName(kind: keyof typeof es.bringIn.fields): string {
    return this.copy.fields[kind];
  }

  protected edit(item: MigrationItem): void {
    this.name.set(item.name);
    this.label.set(item.fields.find((field) => field.kind === 'label')?.value ?? '');
    this.editing.set(item.id);
  }

  protected labeled(item: MigrationItem): boolean {
    return hasLabel(item);
  }

  protected async save(item: MigrationItem): Promise<void> {
    const name = this.name().trim();
    if (name === '') return;
    const label = hasLabel(item) ? this.label().trim() : null;
    if (await this.store.correct(item.id, name, label)) this.editing.set(null);
  }
}
