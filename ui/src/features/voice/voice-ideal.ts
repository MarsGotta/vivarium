import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { VoiceKindView } from '../../engine/bindings';
import { VoiceStore } from '../../state/voice.store';
import { VoiceEdit } from './voice-edit';
import { MarkdownLine } from '../../shared/markdown-line';

/** The ideal voice of one kind of writing: what the author declares and the passages marked "this is it". */
@Component({
  selector: 'vv-voice-ideal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, MarkdownLine],
  templateUrl: './voice-ideal.html',
  styleUrl: './voice-column.css',
})
export class VoiceIdeal {
  readonly kind = input.required<VoiceKindView>();
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly editor = new VoiceEdit(true, () => this.kind().id, () => this.kind().declared);

  protected marked(place: string): string {
    return fill(this.copy.marked, { place });
  }
}
