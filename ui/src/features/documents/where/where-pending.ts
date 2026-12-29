import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { discoveries } from '../../../copy/discoveries';
import { es } from '../../../copy/es';
import type { PendingDecisions, WhereWeAreView } from '../../../engine/bindings';
import { placeName } from '../../../rules/notebook';
import type { EarlyName } from '../../../rules/discoveries';
import { decisionLine, noteWhen, practiceWords, threadLine } from '../../../rules/where-we-are';
import { MarkdownLine } from '../../../shared/markdown-line';
import { AuthorPages } from '../../../state/author-pages';
import { WorkStore } from '../../../state/work.store';

/**
 * What is pending, as three rows that each open where the matter is (the decisions in the Cuaderno, the thread's root, the
 * practice guide), and under them the note the last session closed with. A row with nothing to say is left out.
 */
@Component({
  selector: 'vv-where-pending',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, MarkdownLine],
  templateUrl: './where-pending.html',
  styleUrls: ['./where-shared.css', './where-pending.css'],
  host: { '[hidden]': '!shown()' },
})
export class WherePending {
  readonly view = input.required<WhereWeAreView>();
  /** What is named before it is explained, from the rule Descubrimientos draws. */
  readonly early = input<readonly EarlyName[]>([]);
  protected readonly earlyTitle = discoveries.early;
  private readonly work = inject(WorkStore);
  private readonly pages = inject(AuthorPages);
  protected readonly copy = es.whereView;

  protected readonly shown = computed(() => {
    const { pending, note } = this.view();
    return Boolean(pending.decisions || pending.threads || pending.practice || note || this.early().length);
  });
  protected readonly practice = computed(() => {
    const view = this.view();
    return view.pending.practice ? practiceWords(view.pending.practice, view.todayPart) : '';
  });
  protected readonly thread = threadLine;
  protected readonly noteWhen = noteWhen;

  protected decision(pending: PendingDecisions): string {
    const work = this.work.work();
    const place = work ? placeName(pending.place, { nodes: work.nodes, documents: work.documents }) : pending.place.short;
    return decisionLine(pending, place, this.view().today);
  }

  protected openDecisions(event: Event): void {
    event.preventDefault();
    void this.work.openNotebook(null, 'decision');
  }

  protected openThread(event: Event, rootId: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(rootId);
  }

  protected openEarly(event: Event, part: string): void {
    event.preventDefault();
    void this.work.openBranch(part);
  }

  protected openPractice(event: Event): void {
    event.preventDefault();
    void this.pages.showPractice();
  }
}
