import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiButton, KiSwitch } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { EngineError } from '../../engine/error';
import { VoiceStore } from '../../state/voice/voice.store';
import { Waits } from '../../shared/waits';

/** The «Voz» section of Ajustes.dc.html: «Pulir mi voz» and «Exportar como skill», the author's voice settings. */
@Component({
  selector: 'vv-voice-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiSwitch, Waits],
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

  /** Tu voz stands in the main window: it is asked to show it. */
  protected openVoice(): void {
    void this.engine.openVoicePage().catch(() => this.notice.set(this.copy.voiceOpenFailed));
  }

  /** Asks where to save the voice as a skill and saves it there. Closing the panel changes nothing. */
  protected async exportSkill(): Promise<void> {
    if (this.exporting()) return;
    this.exporting.set(true);
    this.notice.set(null);
    try {
      const saved = await this.voice.exportSkill();
      if (saved) this.notice.set(this.saved(saved.paths.length > 1 ? saved.paths : [saved.path]));
    } catch (error) {
      this.notice.set(this.failure(error));
    } finally {
      this.exporting.set(false);
    }
  }

  private saved(paths: string[]): string {
    const path = paths[0] ?? '';
    const parts = path.split('/').filter(Boolean);
    const file = parts.pop() ?? path;
    const folder = parts.pop() ?? '/';
    if (paths.length > 1) return fill(this.copy.voiceExportedMany, { count: String(paths.length), folder });
    return fill(this.copy.voiceExported, { file, folder });
  }

  private failure(error: unknown): string {
    if (error instanceof EngineError && error.code === 'notFound') return this.copy.voiceExportNone;
    if (error instanceof EngineError && error.code === 'invalid') return this.copy.voiceExportInside;
    return this.copy.voiceExportFailed;
  }
}
