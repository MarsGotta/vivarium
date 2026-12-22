import { computed, inject, signal } from '@angular/core';
import { es, fill } from '../../copy/es';
import { AuthorPages } from '../../state/author-pages';
import { heldForm } from '../../state/held-forms';
import { VoiceStore } from '../../state/voice.store';

/** The text the author is changing by hand in one of the voice's columns, for the kind of writing it shows. Made where a component is. */
export class VoiceEdit {
  private readonly voice = inject(VoiceStore);
  private readonly pages = inject(AuthorPages);
  readonly text = heldForm<string | null>(
    () => `voice/${this.ideal ? 'ideal' : 'current'}/${this.kind()}`,
    () => ({ name: es.unsaved.where.voice, show: () => this.pages.showVoice() }),
    null,
  );
  /** What the voice says now, once she has been told that it changed since she began. */
  private readonly told = signal<string | null>(null);
  readonly notice = computed(() => {
    const now = this.told();
    if (this.text() === null || now === null) return null;
    return now ? fill(es.unsaved.changed, { text: now }) : es.unsaved.changedEmpty;
  });

  constructor(
    private readonly ideal: boolean,
    private readonly kind: () => string,
    /** What the voice says now. */
    private readonly saved: () => string,
  ) {}

  begin(): void {
    this.told.set(null);
    this.text.begin(this.saved());
  }

  type(event: Event): void {
    const field = event.target;
    if (field instanceof HTMLTextAreaElement) this.text.set(field.value);
  }

  cancel(): void {
    this.text.drop();
  }

  /** Saves her words. Over a text that is not the one she began from, only once she has been told what it says now. */
  async save(): Promise<void> {
    const text = this.text();
    if (text === null) return;
    const now = this.saved();
    if (now !== this.text.begun() && now !== this.told()) this.told.set(now);
    else if (await this.voice.edit(this.ideal, text, this.kind())) this.text.drop();
  }
}
