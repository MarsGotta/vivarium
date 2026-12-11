import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiIcon, KiList, KiListItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { PracticeStore } from '../../state/practice.store';
import { VoiceStore } from '../../state/voice.store';

/** «Lo tuyo, en todos tus árboles»: what belongs to the author whatever the tree. */
@Component({
  selector: 'vv-yours',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiList, KiListItem],
  templateUrl: './yours.html',
  styleUrl: './yours.css',
})
export class Yours {
  protected readonly voice = inject(VoiceStore);
  protected readonly practice = inject(PracticeStore);
  protected readonly copy = es.library;

  /** «Voz actual y voz ideal · una propuesta del último cierre»: the line of the voice row. */
  protected readonly voiceNote = computed(() => {
    const count = this.voice.pending().length;
    if (count === 0) return this.copy.voiceNote;
    const pending = count === 1 ? this.copy.voicePending.one : fill(this.copy.voicePending.many, { n: String(count) });
    return `${this.copy.voiceNote} · ${pending}`;
  });

  /** «Ahora: subtexto en el diálogo»: what the guide says is being practised. */
  protected nowLine(now: string): string {
    return fill(this.copy.practiceNow, { now });
  }
}
