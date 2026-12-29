import { ChangeDetectionStrategy, Component, computed, inject, input, signal, effect, untracked } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchNode, NotebookEntry, NotebookSection } from '../../engine/bindings';
import { byPart } from '../../rules/notebook';
import { shortDay } from '../../rules/planned';
import { Side } from '../../shared/side';
import { CommentsStore } from '../../state/comments.store';
import { NotebookStore } from '../../state/notebook.store';
import { WorkStore } from '../../state/work.store';
import { detailChoice } from './detail-choice';
import { NotebookEntryCard } from './notebook-entry';
import { NotebookFailed } from './notebook-failed';
import { returnFocus } from './return-focus';
import { type PartChoice, wholeLine } from './notebook-rules';
import { RevisionBody, type RevisionAct } from './revision-body';

type Filter = 'all' | 'published' | 'noReason';

const SHOWN = 20;

/** One revision as its row says it. */
interface Row {
  readonly entry: NotebookEntry;
  readonly meta: string;
  readonly published: boolean;
  readonly reason: string;
}

/** Where the part a revision is about stands, as its row says it: «publicada», «borrador». */
function stateWord(node: BranchNode): string {
  const at = node.status === 'published' ? 'published' : node.status === 'approved' || node.status === 'scheduled' ? 'approved' : 'draft';
  return es.calendar.states[at][node.level.gender ?? 'feminine'].toLocaleLowerCase('es');
}

/**
 * Revisiones (P16): what was redone in each part and why, the ones of a part together. The change notes itself; the reason is
 * the author's, written in the detail a row shows at the right, and nothing asks for it.
 */
@Component({
  selector: 'vv-revisions-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, NotebookEntryCard, NotebookFailed, RevisionBody, Side],
  host: { '(keydown.escape)': 'choice.close()' },
  templateUrl: './revisions-page.html',
  styleUrls: ['./notebook-pages.css', './notebook-detail.css'],
})
export class RevisionsPage {
  readonly section = input.required<NotebookSection>();
  readonly parts = input.required<readonly PartChoice[]>();
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  protected readonly copy = es.notebook.pages;
  protected readonly heading = es.notebook.sections.revision.name;
  protected readonly lead = es.notebook.sections.revision.hint;
  protected readonly empty = es.notebook.sections.revision.empty;
  protected readonly listLabel = fill(es.notebook.list, { section: es.notebook.sections.revision.name });
  protected readonly filter = signal<Filter>('all');
  private readonly older = signal(false);

  private readonly all = computed<Row[]>(() => byPart(this.section().entries).map((entry) => this.row(entry)));
  private readonly filtered = computed(() => {
    const filter = this.filter();
    return this.all().filter((row) => filter === 'all' || (filter === 'published' ? row.published : row.reason === ''));
  });
  protected readonly rows = computed(() => (this.older() ? this.filtered() : this.filtered().slice(0, SHOWN)));
  protected readonly rest = computed(() => {
    const count = this.filtered().length - this.rows().length;
    return count === 0 ? null : count === 1 ? this.copy.olderOne : fill(this.copy.older, { count: String(count) });
  });
  protected readonly filters = computed(() => {
    const all = this.all();
    return [
      { filter: 'all' as const, label: fill(this.copy.all, { count: String(all.length) }) },
      { filter: 'published' as const, label: fill(this.work.work()?.installments === false ? this.copy.approved : this.copy.published, { count: String(all.filter((row) => row.published).length) }) },
      { filter: 'noReason' as const, label: fill(this.copy.noReason, { count: String(all.filter((row) => row.reason === '').length) }) },
    ];
  });

  protected readonly choice = detailChoice(computed(() => this.filtered().map((row) => row.entry.id)), computed(() => this.all().map((row) => row.entry.id)), this.store.selected);
  /** The revision shown at the right: one, or none once closed. */
  protected readonly detail = computed(() => this.all().filter((row) => row.entry.id === this.choice.openId()));

  private row(entry: NotebookEntry): Row {
    const node = this.work.work()?.nodes.find((candidate) => candidate.id === entry.about);
    const published = node?.firm === true;
    return {
      entry, published, reason: wholeLine(entry),
      meta: [entry.date ? shortDay(entry.date) : null, node ? stateWord(node) : null].filter(Boolean).join(' · '),
    };
  }

  constructor() {
    returnFocus(this.store.selected);
    effect(() => {
      const asked = this.store.reveal();
      if (asked === null || !this.all().some((row) => row.entry.id === asked)) return;
      untracked(() => {
        this.filter.set('all');
        this.choice.show(asked);
        this.store.reveal.set(null);
      });
    });
  }

  protected choose(filter: Filter): void {
    this.filter.set(filter);
    this.choice.show(this.filtered()[0]?.entry.id ?? null);
  }

  protected showOlder(): void {
    this.older.set(true);
  }

  protected act(entry: NotebookEntry, act: RevisionAct): void {
    const about = entry.about;
    switch (act) {
      case 'edit':
        this.choice.edit(entry.id);
        break;
      case 'versions':
        if (about) void this.versions(about);
        break;
      case 'sentence':
        if (about) void this.work.openBranchAtQuote(about, entry.after, false, () => undefined);
        break;
      default:
        void this.decide(entry);
    }
  }

  private async versions(about: string): Promise<void> {
    await this.work.openBranch(about);
    if (this.work.current()?.id === about) this.comments.tab.set('versiones');
  }

  /** The reason, or what the entry is called, waits written in Decisiones: nothing is written down until she saves it. */
  private async decide(entry: NotebookEntry): Promise<void> {
    this.store.draft.set(wholeLine(entry) || entry.title);
    await this.store.showNewEntry('decision');
  }
}
