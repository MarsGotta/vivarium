import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject } from '@angular/core';
import { KiButton, KiStatus } from '@kimen/angular';
import { es } from '../../../copy/es';
import { functionRows, setupRows } from '../../../rules/story/story';
import { StoryChecksStore } from '../../../state/review/story-checks.store';
import { WorkStore } from '../../../state/writing/work.store';

/**
 * What the story's deterministic checks say about its characters and its setups, as the cards of
 * Revisar show them: where, the author's sentence and what to do. Nothing blocks, and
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
  private readonly checks = inject(StoryChecksStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.story;
  /** The characters and arcs, then the setups and payoffs; a group with nothing to say is not drawn. */
  protected readonly groups = computed(() => [
    { id: 'function', title: this.copy.functionTitle, rows: functionRows(this.checks.functions()) },
    { id: 'setups', title: this.copy.setupsTitle, rows: setupRows(this.checks.setups()) },
  ].filter((group) => group.rows.length));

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
