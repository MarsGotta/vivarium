import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { es } from '../../copy/es';
import type { VoiceKindView, VoiceLog } from '../../engine/bindings';
import { gapFrequency, logText, voiceDay, voiceExample } from '../../rules/voice';

/** The distance between the two voices, with examples, and the dated log. */
@Component({
  selector: 'vv-voice-distance',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './voice-distance.html',
  styleUrl: './voice-column.css',
})
export class VoiceDistance {
  readonly kind = input.required<VoiceKindView>();
  readonly log = input.required<readonly VoiceLog[]>();
  protected readonly copy = es.voice;
  protected readonly example = voiceExample;
  protected readonly day = voiceDay;
  protected readonly frequency = gapFrequency;
  protected readonly logText = logText;
}
