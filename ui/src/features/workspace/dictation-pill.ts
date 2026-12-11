import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { DictationStore } from '../../state/dictation.store';
import { WorkStore } from '../../state/work.store';

const ARTICLES = { masculine: 'el', feminine: 'la' } as const;

/** What tells the author their words are being heard, and where they will go: the dictation notice. */
@Component({
  selector: 'vv-dictation-pill',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './dictation-pill.html',
  styleUrl: './dictation-pill.css',
})
export class DictationPill {
  protected readonly dictation = inject(DictationStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.dictation;
  protected readonly words = computed(() => {
    const view = this.work.current();
    if (!view || this.work.roots.active()) return this.copy.activeElsewhere;
    const label = view.label.charAt(0).toLowerCase() + view.label.slice(1);
    return fill(this.copy.active, { article: ARTICLES[view.level.gender], label });
  });
}
