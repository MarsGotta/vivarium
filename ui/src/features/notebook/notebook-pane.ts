import { ChangeDetectionStrategy, Component, computed, effect, inject } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NotebookSection } from '../../engine/bindings';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { RootStore } from '../../state/roots/root.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { NoticeColumn } from '../base';
import { NotebookFailed } from './notebook-failed';
import { NotebookSectionView } from './notebook-section';
import { NotebookWait } from './notebook-wait';
import { NotesPage } from './notes/notes-page';
import { partChoices, sectionName } from '../../rules/notebook/entries';
import { Wait } from '../../shared/wait';
import { DecisionsPage } from './decisions-page';
import { RevisionsPage } from './revisions-page';

/**
 * The Cuaderno: the work's working memory. Opened from a row of the lateral it is the page of one section
 * (Decisiones, Revisiones), a calm list with the newest first; opened whole it shows every section of the
 * kit. Decisiones and
 * Revisiones show an entry at the right; elsewhere it opens where it is and is edited there.
 */
@Component({
  selector: 'vv-notebook-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DecisionsPage, KiIcon, NotebookFailed, NotebookSectionView, NotebookWait, NotesPage, NoticeColumn, RevisionsPage, Wait],
  templateUrl: './notebook-pane.html',
  styleUrl: './notebook-pane.css',
})
export class NotebookPane {
  protected readonly store = inject(NotebookStore);
  private readonly roots = inject(RootStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.notebook;
  protected readonly parts = computed(() => partChoices(this.openWork.work()?.nodes ?? []));
  /** The section the page is about, from the lateral's row; none when the whole Cuaderno is open. */
  protected readonly page = computed<NotebookSection | null>(() => {
    const kind = this.store.section();
    return kind ? this.store.shown()[0] ?? null : null;
  });
  protected readonly title = computed(() => {
    const kind = this.store.section();
    const section = this.page();
    return kind ? (section ? sectionName(section) : sectionName({ kind, label: null })) : this.copy.name;
  });
  protected readonly hint = computed(() => {
    const kind = this.store.section();
    const known = this.copy.sections as Record<string, { hint: string } | undefined>;
    return kind ? this.page()?.hint ?? known[kind]?.hint ?? null : this.copy.intro;
  });
  /** Decisiones, Revisiones and Notas are pages of their own, with their heading and filters, also while they wait. */
  protected readonly own = computed(() => {
    const kind = this.store.section();
    return kind === 'decision' || kind === 'revision' || kind === 'note' ? kind : null;
  });

  constructor() {
    // An entry asked for from outside, such as «Ver la decisión» in Revisar, opens when the pane does.
    effect(() => {
      const asked = this.roots.notebookEntry();
      if (asked) this.store.select(asked);
    });
    effect(() => {
      const asked = this.roots.notebookReading();
      if (asked) this.store.askToRead(asked);
    });
  }
}
