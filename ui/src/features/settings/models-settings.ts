import { ChangeDetectionStrategy, Component, inject, output } from '@angular/core';
import { KiOption, KiSelect, KiSwitch } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Duty, DutyRoute } from '../../engine/bindings';
import { BY_DEFAULT, EFFORT_CHOICES, chosen, modelOptions, shown } from '../../rules/task-models';
import { AgentModelsStore } from '../../state/agent-models.store';
import { SecondReadingStore } from '../../state/second-reading.store';
import { HealthSettings } from './health-settings';

/**
 * The «Modelos y salud» panel of Ajustes.dc.html: one row for each task, with who runs it on which model and how hard it
 * thinks, kept in the space's agent settings that every run reads; then the second reading and the health of the trees.
 */
@Component({
  selector: 'vv-models-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [HealthSettings, KiOption, KiSelect, KiSwitch],
  templateUrl: './models-settings.html',
  styleUrl: './models-settings.css',
})
export class ModelsSettings {
  protected readonly models = inject(AgentModelsStore);
  protected readonly reading = inject(SecondReadingStore);
  protected readonly readingCopy = es.secondReading;
  protected readonly copy = es.settings;
  protected readonly tasks = es.taskModels;
  protected readonly efforts = EFFORT_CHOICES;
  protected readonly byDefault = BY_DEFAULT;
  /** The health asks for the Connections section. */
  readonly connect = output();

  constructor() {
    this.models.refresh();
    void this.reading.loadSetting();
  }

  protected toggleReading(event: Event): void {
    void this.reading.setEnabled((event.currentTarget as HTMLKiSwitchElement).checked);
  }

  protected modelLabel(duty: Duty): string {
    return fill(this.tasks.model, { task: this.tasks.duties[duty] });
  }

  protected effortLabel(duty: Duty): string {
    return fill(this.tasks.effort, { task: this.tasks.duties[duty] });
  }

  /** The models a row offers: Claude and its aliases, Codex where it can run the task now, and what the file holds by hand. */
  protected options(route: DutyRoute): string[] {
    return modelOptions(route.away ? null : route.chosen.model, route.offers.includes('codex'));
  }

  /** What the model select holds: Claude while the Codex the file asks for is away, as the runs go. */
  protected modelOf(route: DutyRoute): string {
    return route.away ? 'claude' : shown(route.chosen.model, route.default.model);
  }

  protected effortOf(route: DutyRoute): string {
    return shown(route.chosen.effort, route.default.effort);
  }

  /** «Predeterminado», with the model the task runs on when nothing is chosen. */
  protected defaultModel(route: DutyRoute): string {
    return fill(this.tasks.byDefaultWith, { value: this.modelName(route.default.model ?? route.byDefault) });
  }

  protected defaultEffort(route: DutyRoute): string {
    const effort = route.default.effort;
    return effort ? fill(this.tasks.byDefaultWith, { value: this.tasks.efforts[effort] }) : this.tasks.byDefault;
  }

  protected modelName(model: string): string {
    return (this.tasks.models as Record<string, string>)[model] ?? model;
  }

  protected chooseModel(route: DutyRoute, event: Event): void {
    const model = chosen((event.currentTarget as HTMLSelectElement).value);
    void this.models.choose(route.duty, { model });
  }

  protected chooseEffort(route: DutyRoute, event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    const effort = EFFORT_CHOICES.find((candidate) => candidate === value) ?? null;
    void this.models.choose(route.duty, { effort });
  }
}
