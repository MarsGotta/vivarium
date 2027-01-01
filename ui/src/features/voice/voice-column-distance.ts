import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { VoiceKindView, VoiceLog } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { gapFrequency, logText, voiceDay, voiceExample } from '../../rules/voice/voice';
import { VoiceStore } from '../../state/voice/voice.store';

/** How many lines of the log show before «Ver más». */
const LOG_LINES = 6;

/** Where the current voice does not yet reach the ideal one, with examples, and the dated log. */
@Component({
  selector: 'vv-voice-column-distance',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './voice-column-distance.html',
  styleUrls: ['./voice-common.css', './voice-column.css'],
})
export class VoiceColumnDistance {
  readonly kind = input.required<VoiceKindView>();
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly line = markdownLine;
  protected readonly example = voiceExample;
  protected readonly frequency = gapFrequency;
  protected readonly allLog = signal(false);
  private readonly year = new Date().getFullYear();

  protected readonly wanted = computed(() => this.kind().items.filter((item) => item.change));
  protected readonly log = computed(() => {
    const log = this.voice.view()?.log ?? [];
    return this.allLog() ? log : log.slice(0, LOG_LINES);
  });
  protected readonly more = computed(() => (this.voice.view()?.log.length ?? 0) > LOG_LINES);

  protected day(entry: VoiceLog): string {
    return voiceDay(entry.date, this.year);
  }

  protected said(entry: VoiceLog): string {
    return markdownLine(logText(entry.kind, entry.text));
  }

  protected restore(id: string): void {
    void this.voice.change(this.kind().id, () => ({ type: 'restore', id }));
  }
}
