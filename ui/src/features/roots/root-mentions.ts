import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MentionRow, RootMentions as Report } from '../../engine/bindings';
import { CommentsStore } from '../../state/comments.store';
import { WorkStore } from '../../state/work.store';

@Component({
  selector: 'vv-root-mentions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, NgTemplateOutlet],
  templateUrl: './root-mentions.html',
  styleUrl: './root-mentions.css',
})
export class RootMentions {
  private readonly comments = inject(CommentsStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.mentions;
  protected readonly add = es.roots.addAlias;
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  readonly aliasEditable = input(false);
  readonly data = input.required<Report | null>();
  readonly loading = input(false);
  readonly renamed = input(false);
  readonly addAlias = output<void>();

  protected readonly empty = computed(() => fill(this.copy.empty, { name: this.name() }));
  protected readonly summary = computed(() => {
    const data = this.data();
    if (!data) return '';
    if (this.renamed()) return this.renamedSummary(data);
    const template = data.ungrouped ? this.copy.mixed : this.copy.summary;
    return fill(data.groups ? template : this.copy.ungrouped, {
      count: String(data.rows.length),
      groups: String(data.groups),
      level: data.groups === 1 ? data.noun : data.plural,
    });
  });

  private renamedSummary(data: Report): string {
    const occurrences = new Map<string, number>();
    let current = 0;
    for (const row of data.rows) {
      if (row.formerName === null) current += 1;
      else occurrences.set(row.formerName, (occurrences.get(row.formerName) ?? 0) + 1);
    }
    const names = [fill(es.roots.currentMentions, { count: String(current), name: this.name() })];
    for (const [name, count] of occurrences) {
      names.push(fill(es.roots.formerPending, { count: String(count), name }));
    }
    return names.join(', ');
  }

  protected open(event: Event, row: MentionRow): void {
    event.preventDefault();
    if (row.formerName) void this.comments.openFormerMention(row, this.rootId());
    else void this.work.openMentionBranch(row);
  }
}
