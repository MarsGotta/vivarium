import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { VoicePending } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { counted } from '../../rules/voice/voice';
import { VoiceStore, pendingKey } from '../../state/voice/voice.store';
import { VoiceColumnCurrent } from './voice-column-current';
import { VoiceColumnDistance } from './voice-column-distance';
import { VoiceColumnIdeal } from './voice-column-ideal';
import { VoiceKindPicker } from './voice-kind';

/** Tu voz at a glance: the proposals waiting, the current voice, the ideal one and the distance with the dated log. */
@Component({
  selector: 'vv-voice-overview',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, VoiceColumnCurrent, VoiceColumnDistance, VoiceColumnIdeal, VoiceKindPicker],
  templateUrl: './voice-overview.html',
  styleUrls: ['./voice-common.css', './voice-overview.css'],
})
export class VoiceOverview {
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly kind = this.voice.shown;
  protected readonly key = pendingKey;

  private readonly engine = inject(Engine);
  protected readonly waiting = computed(() => counted(this.voice.pending().length, this.copy.pending.one, this.copy.pending.many));

  protected settings(): void {
    void this.engine.openSettings();
  }

  protected proposalLine(item: VoicePending): string {
    const text = item.text.split('\n')[0].replace(/\.$/, '');
    const count = item.quotes.length;
    if (!count) return fill(this.copy.pending.change, { text });
    return fill(count === 1 ? this.copy.pending.quotedOne : this.copy.pending.quoted, { text, count: fill(this.copy.passages, { n: String(count) }) });
  }
}
