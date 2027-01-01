import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { AuthorPages } from '../../state/shell/author-pages';
import { PracticeStore } from '../../state/voice/practice.store';

/** «Guía de práctica» in the title bar of the library, once the space holds the guide. */
@Component({
  selector: 'vv-guide-button',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './guide-button.html',
  styles: ':host { display: contents; }',
})
export class GuideButton {
  protected readonly practice = inject(PracticeStore);
  protected readonly pages = inject(AuthorPages);
  protected readonly copy = es.library;
  /** What the guide says is being practised, or what the guide is for when it says nothing yet. */
  protected readonly hint = computed(() => {
    const now = this.practice.guide()?.now;
    return now ? fill(this.copy.practiceNow, { now }) : this.copy.practiceHint;
  });
}
