import { ChangeDetectionStrategy, Component, computed, effect, inject } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NotebookSection } from '../../engine/bindings';
import { NotebookStore } from '../../state/notebook.store';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';
import { NotebookFailed } from './notebook-failed';
import { NotebookSectionView } from './notebook-section';
import { NotesPage } from './notes/notes-page';
import { partChoices, sectionName } from './notebook-rules';
import { Toast } from '../../shared/toast';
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
  imports: [DecisionsPage, KiIcon, NotebookFailed, NotebookSectionView, NotesPage, RevisionsPage, Toast, Wait],
  templateUrl: './notebook-pane.html',
  styleUrl: './notebook-pane.css',
})
export class NotebookPane {
  protected readonly store = inject(NotebookStore);
  private readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.notebook;
  protected readonly parts = computed(() => partChoices(this.work.work()?.nodes ?? []));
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
    const section = this.page();
    const known = this.copy.sections as Record<string, { hint: string } | undefined>;
    return section ? section.hint ?? known[section.kind]?.hint ?? null : this.copy.intro;
  });
  /** Decisiones, Revisiones and Notas are pages of their own, with their heading and filters. */
  protected readonly own = computed(() => {
    // Notas waits in its own list; the other two wait under the pane's heading.
    if (this.store.section() === 'note') return 'note';
    const kind = this.page()?.kind;
    return kind === 'decision' || kind === 'revision' ? kind : null;
  });

  constructor() {
    // An entry asked for from outside, such as «Ver la decisión» in Revisar, opens when the pane does.
    effect(() => {
      const asked = this.roots.notebookEntry();
      if (asked) this.store.selected.set(asked);
    });
  }
}
