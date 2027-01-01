import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { GroupKind, MigrationGroup } from '../../engine/bindings';
import { draftNotes } from '../../rules/bring-in/bring-in';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { BringInDecisions } from './decisions';
import { BringInProblem } from './problem';
import { ItemCard } from './item-card';
import { BringInSteps } from './steps';
import { WorkTitle } from './work-title';
import { Waits } from '../../shared/waits';

const ICONS: Record<GroupKind, string> = {
  characters: 'user', relationships: 'link-2', secrets: 'lock', branches: 'git-branch', bible: 'book-open', graph: 'map-pin', documents: 'file-text',
};

/** Step 3: the proposal by groups, each one accepted, corrected or discarded by the author. */
@Component({
  selector: 'vv-proposal-step',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [BringInDecisions, BringInProblem, BringInSteps, ItemCard, KiAlert, KiButton, KiIcon, KiProgress, WorkTitle, Waits],
  templateUrl: './proposal-step.html',
  styleUrl: './proposal-step.css',
})
export class ProposalStep {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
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
}
