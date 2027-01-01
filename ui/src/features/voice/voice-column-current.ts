import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { VoiceKindView } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { counted } from '../../rules/voice/voice';
import { VoiceStore } from '../../state/voice/voice.store';

/** The current voice at a glance, or how to start it when it holds nothing yet. */
@Component({
  selector: 'vv-voice-column-current',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './voice-column-current.html',
  styleUrls: ['./voice-common.css', './voice-column.css'],
})
export class VoiceColumnCurrent {
  readonly kind = input.required<VoiceKindView>();
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly line = markdownLine;
  protected readonly blank = computed(() => !this.kind().items.length && !this.kind().kept.length);
  protected readonly count = computed(() => fill(this.copy.currentHint, { count: counted(this.kind().items.length, this.copy.oneTrait, this.copy.traits) }));

  protected edit(index = 0): void {
    const kind = this.kind();
    this.voice.go({ at: 'current', kind: kind.id, index, fresh: !kind.items.length });
  }

  protected add(): void {
    const kind = this.kind();
    this.voice.go({ at: 'current', kind: kind.id, index: kind.items.length, fresh: true });
  }
}
