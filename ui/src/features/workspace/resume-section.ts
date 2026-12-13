import { NgTemplateOutlet } from '@angular/common';
import { afterRenderEffect, ChangeDetectionStrategy, Component, computed, ElementRef, inject, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { piecesOf } from '../../rules/links';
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
  /** The text shows four lines until the author asks for the rest, so that «Seguir en…» stays on the first screen. */
  protected readonly expanded = signal(false);
  protected readonly long = signal(false);
  private readonly body = viewChild<ElementRef<HTMLElement>>('body');

  constructor() {
    afterRenderEffect(() => {
      const body = this.body()?.nativeElement;
      this.paragraphs();
      this.expanded();
      if (body && !this.expanded()) this.long.set(body.scrollHeight > body.clientHeight + 1);
    });
  }

  protected readonly written = computed(() => {
    const current = this.resume();
    return current?.whereWeAre ? whereWeAreWhen(current.whereWeAre, current.now) : '';
  });
  private readonly known = computed(() => new Set((this.store.work()?.nodes ?? []).filter((node) => !node.container).map((node) => node.id)));
  protected readonly paragraphs = computed(() =>
    paragraphsOf(this.resume()?.whereWeAre?.text ?? '').map((paragraph) => piecesOf(paragraph, this.known())),
  );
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

  /** A link of the text that names a branch of the work opens it, through the store like any row of the navigator. */
  protected open(id: string): void {
    void this.store.openBranch(id);
  }

  protected follow(): void {
    this.store.follow();
  }
}
