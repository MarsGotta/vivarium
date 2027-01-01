import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, inject, input, linkedSignal, output, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NewExample, VoiceSentence } from '../../engine/bindings';
import { matched } from '../../rules/voice/voice';
import { VoiceStore } from '../../state/voice/voice.store';

/** «Añadir un pasaje»: found in the author's parts and saved with its link, or pasted. */
@Component({
  selector: 'vv-voice-passage-add',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './voice-passage-add.html',
  styleUrl: './voice-passage-add.css',
  host: { '(keydown.escape)': 'escape($event)' },
})
export class VoicePassageAdd {
  readonly mode = input.required<'search' | 'paste'>();
  readonly kind = input.required<string>();
  readonly index = input.required<number>();
  readonly closed = output<void>();
  private readonly voice = inject(VoiceStore);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly copy = es.voice;
  protected readonly matched = matched;
  protected readonly query = signal('');
  protected readonly found = signal<readonly VoiceSentence[]>([]);
  /** The sentence the keys are on. */
  protected readonly active = linkedSignal({ source: this.found, computation: () => 0 });
  private readonly field = viewChild<ElementRef<HTMLElement>>('field');
  private asked = 0;
  private saving = false;

  constructor() {
    afterNextRender(() => this.field()?.nativeElement.focus());
  }

  protected escape(event: Event): void {
    event.preventDefault();
    this.closed.emit();
  }

  protected key(event: KeyboardEvent): void {
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
    const sentence = this.found()[this.active()];
    if (step) {
      event.preventDefault();
      this.move(step);
    } else if (event.key === 'Enter' && sentence) {
      event.preventDefault();
      this.pick(sentence);
    }
  }

  /** The keys light the next sentence and bring it into sight, so that ↵ takes one she is reading. */
  private move(step: number): void {
    const at = Math.max(0, Math.min(this.found().length - 1, this.active() + step));
    this.active.set(at);
    this.host.querySelector(`#vv-voice-found-${at}`)?.scrollIntoView({ block: 'nearest' });
  }

  protected async search(query: string): Promise<void> {
    this.query.set(query);
    const request = ++this.asked;
    const found = await this.voice.sentences(query).catch(() => []);
    if (request === this.asked) this.found.set(found);
  }

  protected pick(sentence: VoiceSentence): void {
    void this.save({ text: sentence.text, workId: sentence.workId, branchId: sentence.branchId });
  }

  protected paste(text: string): void {
    if (text.trim()) void this.save({ text, workId: null, branchId: null });
  }

  /** The card closes once the passage is kept: one that cannot be saved stays in it, with the words pasted there. */
  private async save(example: NewExample): Promise<void> {
    if (this.saving) return;
    this.saving = true;
    if (await this.voice.addExample(this.kind(), this.index(), example)) this.closed.emit();
    this.saving = false;
  }
}
