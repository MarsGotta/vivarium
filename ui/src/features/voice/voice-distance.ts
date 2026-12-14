import { ChangeDetectionStrategy, Component, input, signal } from '@angular/core';
import { es } from '../../copy/es';
import type { VoiceKindView, VoiceLog } from '../../engine/bindings';
import { MarkdownLine } from '../../shared/markdown-line';
import { markdownLine } from '../../rules/markdown';
import { firstSentences } from '../../rules/preparation';
import { gapFrequency, logText, voiceDay, voiceExample } from '../../rules/voice';

/** The distance between the two voices, with examples, and the dated log. */
@Component({
  selector: 'vv-voice-distance',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MarkdownLine],
  templateUrl: './voice-distance.html',
  styleUrl: './voice-column.css',
})
export class VoiceDistance {
  readonly kind = input.required<VoiceKindView>();
  readonly log = input.required<readonly VoiceLog[]>();
  protected readonly copy = es.voice;
  protected readonly example = voiceExample;
  /** The log's days, short and without this year («13 dic»). */
  protected readonly day = (date: string): string => voiceDay(date, new Date().getFullYear());
  protected readonly frequency = gapFrequency;
  protected readonly logText = logText;
  /** The entries of the log the author opened to read whole. */
  protected readonly opened = signal<ReadonlySet<number>>(new Set());

  /** An entry of the log: its whole text, its first sentence, and whether more follows it. */
  protected entryOf(entry: VoiceLog): { whole: string; first: string; rest: boolean } {
    const whole = markdownLine(logText(entry.kind, entry.text));
    const first = firstSentences(whole, 1);
    return { whole, first, rest: first.length < whole.length };
  }

  protected toggle(index: number): void {
    this.opened.update((open) => {
      const next = new Set(open);
      if (!next.delete(index)) next.add(index);
      return next;
    });
  }
}
