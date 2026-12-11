import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { paragraphsOf } from '../../rules/paragraphs';
import { followWords, lastWrittenWords, whereWeAreWhen } from '../../rules/phrases';
import { WorkStore } from '../../state/work.store';

/**
 * What opening a work offers to pick up, as Retomar draws it: "Dónde estamos" with the day it was
 * written or edited, and the button that follows the thread to the branch below with when the author
 * last wrote there. It stays until the author follows the thread or chooses a branch.
 */
@Component({
  selector: 'vv-resume-section',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, NgTemplateOutlet],
  templateUrl: './resume-section.html',
  styleUrl: './resume-section.css',
})
export class ResumeSection {
  private readonly store = inject(WorkStore);
  protected readonly copy = es.resume;
  protected readonly resume = this.store.resume;
  protected readonly hidden = this.store.whereWeAreHidden;

  protected readonly written = computed(() => {
    const current = this.resume();
    return current?.whereWeAre ? whereWeAreWhen(current.whereWeAre, current.now) : '';
  });
  protected readonly paragraphs = computed(() => paragraphsOf(this.resume()?.whereWeAre?.text ?? ''));
  protected readonly offer = computed(() => {
    const follow = this.resume()?.follow;
    return follow ? followWords(follow) : '';
  });
  protected readonly last = computed(() => {
    const current = this.resume();
    return current?.follow ? lastWrittenWords(current.follow, current.now) : '';
  });

  protected hide(): void {
    this.store.hideWhereWeAre();
  }

  protected follow(): void {
    this.store.follow();
  }
}
