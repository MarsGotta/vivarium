import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { VoiceExample } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { voiceDay } from '../../rules/voice';
import { GoToSentence } from './go-to-sentence';

/** One passage of «Así suena», with its link to the part, and what to do when the part no longer says it. */
@Component({
  selector: 'vv-voice-example',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './voice-example.html',
  styleUrls: ['./voice-common.css'],
  host: { style: 'display: block' },
})
export class VoiceExampleCard {
  readonly example = input.required<VoiceExample>();
  readonly removed = output<void>();
  readonly replaced = output<string>();
  readonly kept = output<void>();
  private readonly sentences = inject(GoToSentence);
  protected readonly copy = es.voice;
  protected readonly line = markdownLine;
  private readonly year = new Date().getFullYear();

  protected readonly where = computed(() => {
    const { at, label } = this.example();
    const place = at?.label || label;
    const word = at?.approved ? agree(es.state.approved, at.approved) : at?.published ? this.copy.published : null;
    return word ? `${place} · ${word}` : place;
  });
  protected readonly changedOn = computed(() => {
    const { at, label } = this.example();
    const moved = at?.moved;
    return moved ? `${at.label || label} · ${fill(this.copy.changed, { day: voiceDay(moved.date, this.year) })}` : '';
  });

  protected go(): void {
    const { at, text } = this.example();
    if (at) void this.sentences.go(at, text);
  }
}
