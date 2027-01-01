import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { VoiceKindView, VoicePassage } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { counted, newestFirst } from '../../rules/voice/voice';
import { VoiceStore } from '../../state/voice/voice.store';

/** The ideal voice at a glance: what the author declares and the newest passage marked «Esto es». */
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
  protected readonly newest = computed(() => newestFirst(this.kind().passages)[0]?.passage);
  protected readonly link = computed(() => counted(this.kind().passages.length, this.copy.onePassageLink, this.copy.passagesLink));

  protected marked(passage: VoicePassage): string {
    return fill(this.copy.marked, { place: passage.at?.label || passage.place });
  }

  protected open(part: 'declared' | 'passages' = 'declared'): void {
    this.voice.go({ at: 'ideal', kind: this.kind().id, part });
  }
}
