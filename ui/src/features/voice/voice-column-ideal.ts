import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { VoiceKindView, VoicePassage } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { counted } from '../../rules/voice';
import { VoiceStore } from '../../state/voice.store';

/** The ideal voice at a glance: what the author declares and the last passage marked «Esto es». */
@Component({
  selector: 'vv-voice-column-ideal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './voice-column-ideal.html',
  styleUrls: ['./voice-common.css', './voice-column.css'],
})
export class VoiceColumnIdeal {
  readonly kind = input.required<VoiceKindView>();
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly line = markdownLine;
  protected readonly blank = computed(() => !this.kind().declared && !this.kind().passages.length);
  protected readonly link = computed(() => counted(this.kind().passages.length, this.copy.onePassageLink, this.copy.passagesLink));

  protected marked(passage: VoicePassage): string {
    return fill(this.copy.marked, { place: passage.at?.label || passage.place });
  }

  protected open(part: 'declared' | 'passages' = 'declared'): void {
    this.voice.go({ at: 'ideal', kind: this.kind().id, part });
  }
}
