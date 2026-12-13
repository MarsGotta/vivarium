import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiButton, KiSwitch } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { EngineError } from '../../engine/client';
import { Engine } from '../../engine/engine.service';
import { VoiceStore } from '../../state/voice.store';

/** The «Voz» section of Ajustes.dc.html: «Pulir mi voz» and «Exportar como skill», the author's voice settings. */
@Component({
  selector: 'vv-voice-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiSwitch],
  templateUrl: './voice-settings.html',
  styleUrl: './panel.css',
})
export class VoiceSettings {
  protected readonly voice = inject(VoiceStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.settings;
  protected readonly voiceCopy = es.voice;
  protected readonly exporting = signal(false);
  /** What came of the last export, in a calm line. */
  protected readonly notice = signal<string | null>(null);

  constructor() {
    void this.voice.refresh();
  }

  protected togglePolish(event: Event): void {
    void this.voice.setPolish((event.currentTarget as HTMLKiSwitchElement).checked);
  }

  /** Asks where to save the voice as a skill and saves it there. Closing the panel changes nothing. */
  protected async exportSkill(): Promise<void> {
    if (this.exporting()) return;
    this.exporting.set(true);
    this.notice.set(null);
    try {
      const saved = await this.engine.exportVoiceSkill();
      if (saved) this.notice.set(this.saved(saved.path));
    } catch (error) {
      this.notice.set(this.failure(error));
    } finally {
      this.exporting.set(false);
    }
  }

  private saved(path: string): string {
    const parts = path.split('/').filter(Boolean);
    const file = parts.pop() ?? path;
    return fill(this.copy.voiceExported, { file, folder: parts.pop() ?? '/' });
  }

  private failure(error: unknown): string {
    if (error instanceof EngineError && error.code === 'notFound') return this.copy.voiceExportNone;
    if (error instanceof EngineError && error.code === 'invalid') return this.copy.voiceExportInside;
    return this.copy.voiceExportFailed;
  }
}
