import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, inject, input, output, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NewExample, VoiceSentence } from '../../engine/bindings';
import { matched } from '../../rules/voice';
import { VoiceStore } from '../../state/voice.store';

/** «Añadir un pasaje»: found in the author's parts and saved with its link, or pasted. */
@Component({
  selector: 'vv-voice-passage-add',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './voice-passage-add.html',
  styleUrls: ['./voice-common.css', './voice-passage-add.css'],
  host: { '(keydown.escape)': 'escape($event)' },
})
export class VoicePassageAdd {
  readonly mode = input.required<'search' | 'paste'>();
  readonly kind = input.required<string>();
  readonly index = input.required<number>();
  readonly closed = output<void>();
  private readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly matched = matched;
  protected readonly query = signal('');
  protected readonly found = signal<readonly VoiceSentence[]>([]);
  private readonly field = viewChild<ElementRef<HTMLElement>>('field');
  private asked = 0;

  constructor() {
    afterNextRender(() => this.field()?.nativeElement.focus());
  }

  protected escape(event: Event): void {
    event.preventDefault();
    this.closed.emit();
  }

  protected async search(query: string): Promise<void> {
    this.query.set(query);
    const request = ++this.asked;
    const found = await this.voice.sentences(query).catch(() => []);
    if (request === this.asked) this.found.set(found);
  }

  protected pick(sentence: VoiceSentence): void {
    this.save({ text: sentence.text, workId: sentence.workId, branchId: sentence.branchId });
  }

  protected paste(text: string): void {
    if (text.trim()) this.save({ text, workId: null, branchId: null });
  }

  private save(example: NewExample): void {
    void this.voice.addExample(this.kind(), this.index(), example);
    this.closed.emit();
  }
}
