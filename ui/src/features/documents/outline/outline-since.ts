import { ChangeDetectionStrategy, Component, computed, inject, input, resource, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { bookCopy } from '../../../copy/book';
import { es, fill } from '../../../copy/es';
import { secondReadingCopy } from '../../../copy/second-reading';
import type { BookChange } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { OutsidePassages } from '../../outside';
import { changedLine } from '../../../rules/publishing/book';
import { longDate } from '../../../rules/dates';
import { BookRequest } from '../../../state/publishing/book.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** What the order of a work says after it was published and corrected (P27): which texts, what they said then and publishing again. */
@Component({
  selector: 'vv-outline-since',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, OutsidePassages],
  templateUrl: './outline-since.html',
  styleUrl: './outline-since.css',
  // With nothing to say it takes no room: an empty one would still get the column's gap.
  host: { '[hidden]': '!since()' },
})
export class OutlineSince {
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  private readonly publishing = inject(BookRequest);
  protected readonly copy = bookCopy;
  protected readonly reading = secondReadingCopy.secondReading;
  protected readonly notKept = es.namedVersion.notKept;
  /** The differences unfolded under the line; none while they are folded. */
  protected readonly changes = signal<BookChange[] | null>(null);
  readonly shown = input(false);

  private readonly data = resource({
    params: () => {
      const work = this.openWork.work();
      // Read again when the dialog closes: it may have been published once more.
      return work && this.shown() && this.publishing.workId() === null ? { id: work.id, nodes: work.nodes } : undefined;
    },
    loader: ({ params }) => this.engine.bookSummary(params.id),
  });
  protected readonly since = computed(() => {
    const summary = this.data.hasValue() ? this.data.value() : undefined;
    const day = summary?.publishedOn;
    const changed = summary && changedLine(summary);
    if (!summary || !day || !changed) return null;
    return { day, published: fill(bookCopy.marked, { day: longDate(day) }), changed, names: summary.changed.join(' · ') };
  });

  protected async see(): Promise<void> {
    const work = this.openWork.work();
    if (this.changes() || !work) return this.changes.set(null);
    if (!(await this.session.flushPending())) return;
    this.changes.set(await this.engine.bookChanges(work.id));
  }

  protected again(): void {
    this.changes.set(null);
    this.publishing.workId.set(this.openWork.id() ?? null);
  }
}
