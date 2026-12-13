import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiButton, KiSwitch } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { VoicePending } from '../../engine/bindings';
import { SpaceStore } from '../../state/space.store';
import { VoiceStore } from '../../state/voice.store';
import { VoiceCurrent } from './voice-current';
import { VoiceDistance } from './voice-distance';
import { VoiceIdeal } from './voice-ideal';

/** Your voice: the current voice and the ideal one for each kind of writing, the distance and the log. */
@Component({
  selector: 'vv-voice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiSwitch, VoiceCurrent, VoiceDistance, VoiceIdeal],
  templateUrl: './voice.html',
  styleUrl: './voice.css',
  host: { class: 'vv-window', '(keydown.escape)': 'voice.hide()' },
})
export class VoiceScreen {
  protected readonly voice = inject(VoiceStore);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.voice;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });

  protected pendingText(item: VoicePending): string {
    const line = fill(item.toward === 'current' ? this.copy.pending.current : this.copy.pending.ideal, { text: item.text.replace(/\.$/, '') });
    const { evidence } = item;
    if (!evidence) return line;
    const where = fill(this.copy.pending.where, {
      article: agree({ masculine: 'el', feminine: 'la' }, evidence.level.gender), noun: evidence.level.noun, number: evidence.number === null ? '' : String(evidence.number),
    });
    return `${line} ${fill(this.copy.pending.evidence, { accepted: String(evidence.accepted), decided: String(evidence.decided), where })}`;
  }

  protected togglePolish(event: Event): void {
    const control = event.currentTarget as HTMLKiSwitchElement;
    void this.voice.setPolish(control.checked);
  }
}
