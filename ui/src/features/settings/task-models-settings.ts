import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Duty, DutyRoute } from '../../engine/bindings';
import { BY_DEFAULT, EFFORT_CHOICES, chosen, modelOptions, shown } from '../../rules/task-models';
import { AgentModelsStore } from '../../state/agent-models.store';

const DUTIES: readonly Duty[] = ['chat', 'review', 'scene', 'presence', 'close', 'light'];

/** The «Modelos por tarea» panel of Ajustes: the model and the effort of each kind of task, kept in the space's settings.json. */
@Component({
  selector: 'vv-task-models-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiOption, KiSelect],
  templateUrl: './task-models-settings.html',
  styleUrl: './task-models-settings.css',
})
export class TaskModelsSettings {
  protected readonly models = inject(AgentModelsStore);
  protected readonly copy = es.taskModels;
  protected readonly duties = DUTIES;
  protected readonly efforts = EFFORT_CHOICES;
  protected readonly byDefault = BY_DEFAULT;
  protected readonly options = modelOptions;

  constructor() {
    this.models.refresh();
  }

  protected modelLabel(duty: Duty): string {
    return fill(this.copy.model, { task: this.copy.duties[duty] });
  }

  protected effortLabel(duty: Duty): string {
    return fill(this.copy.effort, { task: this.copy.duties[duty] });
  }

  /** What the select of the model holds for a duty. */
  protected modelOf(route: DutyRoute): string {
    return shown(route.chosen.model, route.default.model);
  }

  protected effortOf(route: DutyRoute): string {
    return shown(route.chosen.effort, route.default.effort);
  }

  /** The text of the «Predeterminado» option, with what the default is when it is something. */
  protected defaultModel(route: DutyRoute): string {
    const model = route.default.model;
    return model ? fill(this.copy.byDefaultWith, { value: this.modelName(model) }) : this.copy.byDefault;
  }

  protected defaultEffort(route: DutyRoute): string {
    const effort = route.default.effort;
    return effort ? fill(this.copy.byDefaultWith, { value: this.copy.efforts[effort] }) : this.copy.byDefault;
  }

  protected modelName(model: string): string {
    return (this.copy.models as Record<string, string>)[model] ?? model;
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
