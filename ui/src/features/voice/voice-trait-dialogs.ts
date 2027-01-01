import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { VoiceVersion } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { logText, voiceDay } from '../../rules/voice/voice';
import { QuestionDialog } from '../../shared/question-dialog';

/** The only window of the voice, asking before a trait is removed, and the versions of a trait, on its page. */
@Component({
  selector: 'vv-voice-trait-dialogs',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, QuestionDialog],
  templateUrl: './voice-trait-dialogs.html',
  styleUrls: ['./voice-common.css', './voice-trait-dialogs.css'],
})
export class VoiceTraitDialogs {
  readonly name = input.required<string>();
  readonly confirming = input.required<boolean>();
  readonly versions = input.required<readonly VoiceVersion[] | null>();
  readonly kept = output<void>();
  readonly removed = output<void>();
  readonly seen = output<void>();
  readonly back = output<string>();
  protected readonly copy = es.voice;
  private readonly year = new Date().getFullYear();
  protected readonly heading = computed(() => fill(this.copy.removeHeading, { name: this.name() }));

  protected day(version: VoiceVersion): string {
    return voiceDay(version.date, this.year);
  }

  protected said(version: VoiceVersion): string {
    if (version.kind === 'before') return this.copy.before;
    return markdownLine(logText(version.kind, version.kind === 'accepted' ? version.agent ?? '' : version.name));
  }
}
