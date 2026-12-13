import { ChangeDetectionStrategy, Component, inject, output } from '@angular/core';
import { KiOption, KiSelect, KiSwitch } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Model, Task } from '../../engine/bindings';
import { ModelsStore } from '../../state/models.store';
import { SecondReadingStore } from '../../state/second-reading.store';
import { VoiceStore } from '../../state/voice.store';
import { HealthSettings } from './health-settings';

const TASKS: readonly Task[] = ['chat', 'draft', 'review', 'consistency', 'close', 'migration', 'presence'];

/** The «Modelos y salud» panel of Ajustes.dc.html: which model does each task, «Pulir mi voz», and the health of the trees. */
@Component({
  selector: 'vv-models-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [HealthSettings, KiOption, KiSelect, KiSwitch],
  templateUrl: './models-settings.html',
  styleUrl: './models-settings.css',
})
export class ModelsSettings {
  protected readonly models = inject(ModelsStore);
  protected readonly voice = inject(VoiceStore);
  protected readonly reading = inject(SecondReadingStore);
  protected readonly readingCopy = es.secondReading;
  protected readonly copy = es.settings;
  protected readonly voiceCopy = es.voice;
  protected readonly tasks = TASKS;
  /** The health asks for the Connections section. */
  readonly connect = output();

  constructor() {
    this.models.refresh();
    void this.voice.refresh();
    void this.reading.loadSetting();
  }

  protected toggleReading(event: Event): void {
    void this.reading.setEnabled((event.currentTarget as HTMLKiSwitchElement).checked);
  }

  protected togglePolish(event: Event): void {
    void this.voice.setPolish((event.currentTarget as HTMLKiSwitchElement).checked);
  }

  protected name(model: Model): string {
    return this.copy.modelNames[model];
  }

  protected choose(task: Task, event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    const model = this.models.optionsFor(task).find((option) => option === value);
    if (model && model !== this.models.modelOf(task)) void this.models.choose(task, model);
  }
}
