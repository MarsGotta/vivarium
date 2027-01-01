import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { CloudAnswer, CloudQuestion } from '../../engine/bindings';
import { questionWords } from '../../rules/cloud/cloud';
import { CloudStore } from '../../state/cloud/cloud.store';
import { VersionsDesk } from './versions-desk';
import { keepsBoth } from '../../rules/writing/two-versions';

/** The only thing the copy asks: two versions of one passage, or deleted on one device and changed on another. Both stay saved. */
@Component({
  selector: 'vv-cloud-questions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './cloud-questions.html',
  styleUrl: './cloud-questions.css',
})
export class CloudQuestions {
  /** At the foot of the writing: those she put off are not shown there, and each offers «Decidirlo después». */
  readonly floating = input(false);
  protected readonly cloud = inject(CloudStore);
  private readonly desk = inject(VersionsDesk);
  protected readonly copy = es.cloud.question;
  private readonly shownDifferences = signal<string | null>(null);
  protected readonly questions = computed(() => {
    const later = this.cloud.later();
    const now = this.cloud.now();
    // The one whose versions stand in the text is answered there.
    return this.cloud.status().questions
      .filter((question) => !this.floating() || (!later.has(question.id) && this.desk.opened() !== question.id))
      .map((question) => this.words(question, now));
  });

  private words(question: CloudQuestion, now: number) {
    const { id, kind, passages } = question;
    const placed = this.desk.placed(question);
    const failed = this.floating() && this.desk.refused() === id;
    return { id, failed, asked: question, keepsBoth: keepsBoth(question), placed, deleted: kind === 'deleted', passages, ...questionWords(this.desk.named(question), now) };
  }

  protected differences(question: CloudQuestion): void {
    void this.desk.open(question);
  }

  protected shows(id: string): boolean {
    return this.shownDifferences() === id;
  }

  protected toggle(id: string): void {
    this.shownDifferences.update((open) => (open === id ? null : id));
  }

  protected answer(question: CloudQuestion, answer: CloudAnswer): void {
    void this.desk.answer(question, answer);
  }
}
