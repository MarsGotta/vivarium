import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiSwitch } from '@kimen/angular';
import { es } from '../../copy/es';
import { VoiceStore } from '../../state/voice.store';

/** The «Voz» section of Ajustes.dc.html: «Pulir mi voz», the one setting of the author's voice. */
@Component({
  selector: 'vv-voice-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiSwitch],
  templateUrl: './voice-settings.html',
  styleUrl: './panel.css',
})
export class VoiceSettings {
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.settings;
  protected readonly voiceCopy = es.voice;

  constructor() {
    void this.voice.refresh();
  }

  protected togglePolish(event: Event): void {
    void this.voice.setPolish((event.currentTarget as HTMLKiSwitchElement).checked);
  }
}
