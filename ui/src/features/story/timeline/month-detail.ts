import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { fill } from '../../../copy/es';
import { monthsCopy } from '../../../copy/months';
import { say } from '../../../copy/words';
import type { MentionRow, PropertyView } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { momentWords } from '../../../rules/story/seasons';
import { Side } from '../../../shared/side';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

export interface PickedRoot {
  readonly id: string;
  readonly name: string;
  readonly icon: string;
  readonly properties: readonly PropertyView[];
  /** One of its dates says a month, which a text could say otherwise. */
  readonly monthly: boolean;
}

/** A root's dates at the right, the passages that name it and the way to it. */
@Component({
  selector: 'vv-timeline-month-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Side],
  templateUrl: './month-detail.html',
  styleUrl: './month-detail.css',
})
export class TimelineMonthDetail {
  readonly workId = input.required<string>();
  readonly root = input.required<PickedRoot>();
  readonly closed = output<void>();
  readonly openRoot = output<string>();
  readonly openMention = output<MentionRow>();
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = monthsCopy;
  protected readonly differs = computed(() => say(this.copy.differs));
  protected readonly dates = computed(() => this.root().properties.flatMap((property) => {
    const written = property.holds === 'moment' ? property.values.at(-1)?.words[0]?.trim() : undefined;
    return written ? [{ name: property.name, written: momentWords(written) }] : [];
  }));
  private readonly mentions = resource({
    params: () => ({ work: this.workId(), root: this.root().id }),
    loader: ({ params }) => this.engine.rootMentions(params.work, params.root),
  });
  /** One passage for each sentence, with the text it is in. */
  protected readonly passages = computed(() => {
    const rows = this.mentions.hasValue() ? this.mentions.value().rows : [];
    const codes = new Map((this.openWork.work()?.nodes ?? []).map((node) => [node.id, node.code] as const));
    const unique = new Map(rows.map((row) => [`${row.branchId}\u0000${row.paragraph}\u0000${row.sentence}`, row] as const));
    return [...unique.values()].map((row) => ({ row, link: fill(this.copy.goTo, { place: codes.get(row.branchId) || row.location }) }));
  });

  protected open(event: Event, row: MentionRow): void {
    event.preventDefault();
    this.openMention.emit(row);
  }
}
