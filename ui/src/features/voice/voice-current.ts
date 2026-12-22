import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { VoiceKindView } from '../../engine/bindings';
import { leadIn } from '../../rules/voice';
import { VoiceStore } from '../../state/voice.store';
import { VoiceEdit } from './voice-edit';

/** The current voice of one kind of writing: how the author writes today. */
@Component({
  selector: 'vv-voice-current',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './voice-current.html',
  styleUrl: './voice-column.css',
})
export class VoiceCurrent {
  /** A trait with its bold opening words kept bold: «**Se detiene.** Una emoción…». */
  protected readonly lead = leadIn;
  readonly kind = input.required<VoiceKindView>();
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly editor = new VoiceEdit(false, () => this.kind().id, () => this.kind().traits.join('\n'));
}
