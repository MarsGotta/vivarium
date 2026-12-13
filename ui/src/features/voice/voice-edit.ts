import { signal } from '@angular/core';
import type { VoiceStore } from '../../state/voice.store';

/** The text the author is changing by hand in one of the voice's columns. */
export class VoiceEdit {
  readonly text = signal<string | null>(null);

  constructor(
    private readonly voice: VoiceStore,
    private readonly ideal: boolean,
    private readonly kind: () => string,
  ) {}

  begin(text: string): void {
    this.text.set(text);
  }

  type(event: Event): void {
    const field = event.target;
    if (field instanceof HTMLTextAreaElement) this.text.set(field.value);
  }

  cancel(): void {
    this.text.set(null);
  }

  async save(): Promise<void> {
    const text = this.text();
    if (text !== null && await this.voice.edit(this.ideal, text, this.kind())) this.text.set(null);
  }
}
