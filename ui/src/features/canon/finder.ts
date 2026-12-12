import { ChangeDetectionStrategy, Component, effect, input, output, signal } from '@angular/core';
import { KiButton, KiInput } from '@kimen/angular';
import { es } from '../../copy/es';
import type { CanonSearchQuery } from '../../engine/bindings';

/** The four questions of a search: who says it, to whom, what, and where. */
@Component({
  selector: 'vv-canon-finder',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput],
  templateUrl: './finder.html',
  styleUrl: './finder.css',
})
export class CanonFinder {
  readonly query = input<CanonSearchQuery | null>(null);
  readonly asked = output<CanonSearchQuery>();
  readonly cleared = output<void>();
  protected readonly copy = es.canon;
  protected readonly speaker = signal('');
  protected readonly addressee = signal('');
  protected readonly words = signal('');
  protected readonly scene = signal('');

  /** A search that came from elsewhere (a root's lines) fills the fields it used. */
  private readonly mirror = effect(() => {
    const query = this.query();
    if (!query) return;
    this.speaker.set(query.speaker);
    this.addressee.set(query.addressee);
    this.words.set(query.words);
    this.scene.set(query.scene);
  });

  protected read(event: Event): string {
    const field = event.target;
    return field instanceof HTMLElement && 'value' in field && typeof field.value === 'string' ? field.value : '';
  }

  protected submit(event: Event): void {
    event.preventDefault();
    this.asked.emit({
      speaker: this.speaker(), addressee: this.addressee(), words: this.words(), scene: this.scene(), document: null,
    });
  }

  protected clear(): void {
    for (const field of [this.speaker, this.addressee, this.words, this.scene]) field.set('');
    this.cleared.emit();
  }
}
