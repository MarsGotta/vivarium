import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, input } from '@angular/core';
import { KiButton, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { functionRows, setupRows } from '../../rules/story';
import { StoryChecksStore } from '../../state/story-checks.store';
import { WorkStore } from '../../state/work.store';

/**
 * What the story's deterministic checks say about its characters and its setups, as the cards of
 * Comprobar and Métricas show them: where, the author's sentence and what to do. Nothing blocks, and
 * nothing is drawn while there is nothing to say.
 */
@Component({
  selector: 'vv-story-warnings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiStatus],
  templateUrl: './story-warnings.html',
  styleUrl: './story-warnings.css',
})
export class StoryWarnings {
  /** Which of the two groups to show: the characters and arcs, the setups and payoffs, or both. */
  readonly show = input<'both' | 'function' | 'setups'>('both');
  private readonly checks = inject(StoryChecksStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.story;
  protected readonly groups = computed(() => {
    const show = this.show();
    return [
      { id: 'function', title: this.copy.functionTitle, rows: show === 'setups' ? [] : functionRows(this.checks.functions()) },
      { id: 'setups', title: this.copy.setupsTitle, rows: show === 'function' ? [] : setupRows(this.checks.setups()) },
    ].filter((group) => group.rows.length);
  });

  constructor() {
    this.checks.watch(inject(DestroyRef));
  }

  protected openRoot(id: string): void {
    void this.work.openMentionRoot(id);
  }

  protected openPart(id: string): void {
    void this.work.openBranch(id);
  }
}
