import { ChangeDetectionStrategy, Component, computed, inject, input, signal, effect, untracked } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { NotebookEntry, NotebookSection } from '../../engine/bindings';
import { byPart } from '../../rules/notebook/notebook';
import { type Revision, type RevisionFilter, passesRevision, revisionFilters, revisionOf } from '../../rules/notebook/revisions';
import { Side } from '../../shared/side';
import { NoticeColumn } from '../base';
import { CommentsStore } from '../../state/review/comments.store';
import { WorkspaceStore } from '../../state/shell/workspace.store';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { WorkStore } from '../../state/writing/work.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { detailChoice } from './detail-choice';
import { NotebookEntryCard } from './notebook-entry';
import { NotebookFailed } from './notebook-failed';
import { returnFocus } from './return-focus';
import { type PartChoice, wholeLine } from '../../rules/notebook/entries';
import { RevisionBody, type RevisionAct } from './revision-body';

const SHOWN = 20;

/**
 * Revisiones (P16): what was redone in each part and why, the ones of a part together. The change notes itself; the reason is
 * the author's, written in the detail a row shows at the right, and nothing asks for it.
 */
@Component({
  selector: 'vv-revisions-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, NoticeColumn, NotebookEntryCard, NotebookFailed, RevisionBody, Side],
  host: { '(keydown.escape)': 'choice.close()' },
  templateUrl: './revisions-page.html',
  styleUrls: ['./notebook-pages.css', './notebook-detail.css'],
})
export class RevisionsPage {
  readonly section = input.required<NotebookSection>();
  readonly parts = input.required<readonly PartChoice[]>();
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly comments = inject(CommentsStore);
  private readonly workspace = inject(WorkspaceStore);
  protected readonly copy = es.notebook.pages;
  protected readonly heading = es.notebook.sections.revision.name;
  protected readonly lead = es.notebook.sections.revision.hint;
  protected readonly empty = es.notebook.sections.revision.empty;
  protected readonly listLabel = fill(es.notebook.list, { section: es.notebook.sections.revision.name });
  protected readonly filter = signal<RevisionFilter>('all');
  private readonly older = signal(false);

  private readonly all = computed<Revision[]>(() => byPart(this.section().entries).map((entry) => this.row(entry)));
  private readonly filtered = computed(() => this.all().filter((row) => passesRevision(row, this.filter())));
  protected readonly rows = computed(() => (this.older() ? this.filtered() : this.filtered().slice(0, SHOWN)));
  protected readonly rest = computed(() => {
    const count = this.filtered().length - this.rows().length;
    return count === 0 ? null : count === 1 ? this.copy.olderOne : fill(this.copy.older, { count: String(count) });
  });
  protected readonly filters = computed(() => revisionFilters(this.all(), this.openWork.work()?.installments !== false));

  protected readonly choice = detailChoice(computed(() => this.filtered().map((row) => row.entry.id)), computed(() => this.all().map((row) => row.entry.id)), this.store);
  /** The revision shown at the right: one, or none once closed. */
  protected readonly detail = computed(() => this.all().filter((row) => row.entry.id === this.choice.openId()));

  private row(entry: NotebookEntry): Revision {
    return revisionOf(entry, this.openWork.work()?.nodes.find((candidate) => candidate.id === entry.about));
  }

  constructor() {
    returnFocus(this.store.selected);
    effect(() => {
      const asked = this.store.reveal();
      if (asked === null || !this.all().some((row) => row.entry.id === asked)) return;
      untracked(() => {
        this.filter.set('all');
        this.older.set(true);
        this.choice.reveal(asked);
        this.store.askToRead(null);
      });
    });
  }

  protected choose(filter: RevisionFilter): void {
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
    if (this.session.current()?.id !== about) return;
    this.comments.showVersions();
    this.workspace.showPanel(true);
  }

  /** The reason, or what the entry is called, waits written in Decisiones: nothing is written down until she saves it. */
  private async decide(entry: NotebookEntry): Promise<void> {
    this.store.begin(wholeLine(entry) || entry.title);
    await this.store.showNewEntry('decision');
  }
}
