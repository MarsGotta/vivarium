import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiInput } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { MetricsStore } from '../../../state/story/metrics.store';

/** The inside of «Tus muletillas»: the words the author watches, and the way to change them. */
@Component({
  selector: 'vv-crutch-words',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiInput],
  templateUrl: './crutch-words.html',
  styleUrl: './crutch-words.css',
})
export class CrutchWords {
  readonly words = input.required<readonly string[]>();
  private readonly store = inject(MetricsStore);
  protected readonly copy = es.metrics;
  protected readonly editing = signal(false);
  protected readonly draft = signal({ value: '' });
  protected readonly failed = signal(false);

  protected quoted(word: string): string {
    return `«${word}»`;
  }

  protected removeLabel(word: string): string {
    return fill(this.copy.crutchRemove, { word });
  }

  protected typeWord(value: string): void {
    this.draft.set({ value });
  }

  protected async addWord(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const submitted = this.draft();
    const word = submitted.value.trim();
    if (!word) return;
    await this.save([...this.words(), word]);
    if (!this.failed() && this.draft() === submitted) this.typeWord('');
  }

  protected removeWord(word: string): Promise<void> {
    return this.save(this.words().filter((entry) => entry !== word));
  }

  private async save(words: readonly string[]): Promise<void> {
    this.failed.set(!await this.store.setCrutchWords(words));
  }
}
