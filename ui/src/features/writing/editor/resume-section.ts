import { NgTemplateOutlet } from '@angular/common';
import { afterRenderEffect, ChangeDetectionStrategy, Component, computed, ElementRef, inject, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Markdown } from '../../../shared/markdown';
import { followWords, lastWrittenWords, whereWeAreWhen } from '../../../rules/phrases';
import { TextStore } from '../../../state/library/text.store';
import { ResumeStore } from '../../../state/writing/resume.store';

/**
 * What opening a work offers to pick up, as Retomar draws it: "Dónde estamos" with the day it was
 * written or edited, and the button that follows the thread to the branch below with when the author
 * last wrote there. It stays until the author follows the thread or chooses a branch.
 */
@Component({
  selector: 'vv-resume-section',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, Markdown, NgTemplateOutlet],
  templateUrl: './resume-section.html',
  styleUrl: './resume-section.css',
})
export class ResumeSection {
  private readonly store = inject(ResumeStore);
  private readonly text = inject(TextStore);
  protected readonly copy = es.resume;
  protected readonly resume = this.store.offered;
  protected readonly hidden = this.store.whereWeAreHidden;
  /** The text shows four lines until the author asks for the rest, so that «Seguir en…» stays on the first screen. */
  protected readonly expanded = signal(false);
  protected readonly long = signal(false);
  private readonly body = viewChild<ElementRef<HTMLElement>>('body');

  constructor() {
    afterRenderEffect(() => {
      const body = this.body()?.nativeElement;
      this.resume();
      this.expanded();
      this.text.choice();
      if (body && !this.expanded()) this.long.set(body.scrollHeight > body.clientHeight + 1);
    });
  }

  protected readonly written = computed(() => {
    const current = this.resume();
    return current?.whereWeAre ? whereWeAreWhen(current.whereWeAre, current.now) : '';
  });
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
