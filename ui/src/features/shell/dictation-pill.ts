import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { DictationStore } from '../../state/language/dictation.store';
import { RootStore } from '../../state/roots/root.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';

const ARTICLES = { masculine: 'el', feminine: 'la' } as const;

/** What tells the author their words are being heard, and where they will go, or keeps those that could not be written there: the dictation notice. */
@Component({
  selector: 'vv-dictation-pill',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './dictation-pill.html',
  styleUrl: './dictation-pill.css',
})
export class DictationPill {
  protected readonly dictation = inject(DictationStore);
  private readonly session = inject(EditorSessionStore);
  private readonly roots = inject(RootStore);
  protected readonly copy = es.dictation;
  protected readonly words = computed(() => {
    const view = this.session.current();
    if (!view || view.id !== this.dictation.part() || this.roots.active()) return this.copy.activeElsewhere;
    const label = view.label.charAt(0).toLowerCase() + view.label.slice(1);
    return fill(this.copy.active, { article: ARTICLES[view.level.gender], label });
  });

  /** They are let go once they are on the clipboard, and not before. */
  protected copyOut(words: string): void {
    void navigator.clipboard?.writeText(words).then(() => this.dictation.unplaced.drop()).catch(reportError);
  }
}
