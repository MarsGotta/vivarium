import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiBadge, KiDiff, KiTextarea } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TrayItem } from '../../engine/bindings';
import { chipOf, drawnLineByLine, sourceText, titleOf } from '../../rules/tray';
import { ChatStore } from '../../state/chat.store';
import { heldForm } from '../../state/held-forms';
import { MemoryStore } from '../../state/memory.store';
import { TrayStore } from '../../state/tray.store';
import { WorkStore } from '../../state/work.store';
import { TrayActions } from './tray-actions';

/** One proposal of the tray: what it is, what it says now and what it would say, and where the idea came from. */
@Component({
  selector: 'vv-tray-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiDiff, KiTextarea, TrayActions],
  templateUrl: './tray-card.html',
  styleUrl: './tray-card.css',
})
export class TrayCard {
  protected readonly tray = inject(TrayStore);
  private readonly chat = inject(ChatStore);
  protected readonly copy = es.tray;
  readonly item = input.required<TrayItem>();
  private readonly memory = inject(MemoryStore);
  private readonly work = inject(WorkStore);
  /** Her words for the proposal, while she edits it before accepting it. */
  protected readonly editing = heldForm<string | null>(() => `tray/${this.item().id}`, () => {
    const work = this.work.work()?.id;
    return { name: es.unsaved.where.tray, show: () => work && this.chat.showPanel(work, () => this.memory.showTray()) };
  }, null);
  protected readonly chip = computed(() => this.copy.kinds[chipOf(this.item())]);
  protected readonly title = computed(() => titleOf(this.item()));
  protected readonly tone = computed(() => (this.item().operation === 'invalidate' ? 'warning' : 'neutral'));
  protected readonly source = computed(() => sourceText(this.item(), this.chat.rows()));
  protected readonly label = computed(() => fill(this.copy.editLabel, { title: this.title() }));
  /** A change to a memory or a skill is also drawn line by line, beside its exact new text. */
  protected readonly lineByLine = computed(() => drawnLineByLine(this.item()));
  /** The note a proposal needs beside its text, when the kind of change has one. */
  protected readonly note = computed(() => {
    const item = this.item();
    if (item.operation === 'invalidate') return this.copy.invalidateNote;
    if (item.kind === 'preference') return this.copy.preferenceNote;
    return item.kind === 'skill' ? this.copy.skillNote : null;
  });
}
