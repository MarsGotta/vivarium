import { ChangeDetectionStrategy, Component, inject, output } from '@angular/core';
import { KiDivider, KiOption, KiOptionGroup, KiSelect, KiSwitch } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Effort, Task, TaskRoute } from '../../engine/bindings';
import { BY_DEFAULT, EFFORT_CHOICES, type ModelGroup, chosen, modelGroups, nameOf, routeEfforts, shown } from '../../rules/team/task-models';
import { AgentModelsStore } from '../../state/team/agent-models.store';
import { ModelListStore } from '../../state/team/model-list.store';
import { SecondReadingStore } from '../../state/review/second-reading.store';
import { HealthSettings } from './health-settings';
import { Wait } from '../../shared/wait';

/**
 * The «Modelos y salud» panel of Ajustes.dc.html: one row for each task, with who runs it on which model and how hard it
 * thinks, kept in the space's agent settings that every run reads; then the second reading and the health of the trees.
 */
@Component({
  selector: 'vv-models-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [HealthSettings, KiDivider, KiOption, KiOptionGroup, KiSelect, KiSwitch, Wait],
  templateUrl: './models-settings.html',
  styleUrl: './models-settings.css',
})
export class ModelsSettings {
  protected readonly models = inject(AgentModelsStore);
  protected readonly reading = inject(SecondReadingStore);
  private readonly offered = inject(ModelListStore);
  protected readonly readingCopy = es.secondReading;
  protected readonly copy = es.settings;
  protected readonly tasks = es.taskModels;
  protected readonly byDefault = BY_DEFAULT;
  /** The health asks for the Connections section. */
  readonly connect = output();

  constructor() {
    this.models.refresh();
    void this.offered.load();
    void this.reading.loadSetting();
  }

  protected toggleReading(event: Event): void {
    void this.reading.setEnabled((event.currentTarget as HTMLKiSwitchElement).checked);
  }

  protected modelLabel(task: Task): string {
    return fill(this.tasks.model, { task: this.tasks.tasks[task] });
  }

  protected effortLabel(task: Task): string {
    return fill(this.tasks.effort, { task: this.tasks.tasks[task] });
  }

  /** What a row offers: each tool's models, Codex where it can run the task now, and what the file holds by hand. */
  protected groups(route: TaskRoute): ModelGroup[] {
    const held = route.away ? null : route.chosen.model;
    return modelGroups(held, route.offers.includes('codex'), this.offered.list(), this.tasks.models);
  }

  /** What the model select holds: Claude while the Codex the file asks for is away, as the runs go. */
  protected modelOf(route: TaskRoute): string {
    return route.away ? 'claude' : shown(route.chosen.model, route.default.model);
  }

  protected efforts(route: TaskRoute): Effort[] {
    return routeEfforts(route, this.offered.list());
  }

  /** What the effort select holds: «Predeterminado» for a model that takes none. */
  protected effortOf(route: TaskRoute): string {
    return this.efforts(route).length ? shown(route.chosen.effort, route.default.effort) : BY_DEFAULT;
  }

  /** «Predeterminado», with the model the task runs on when nothing is chosen. */
  protected defaultModel(route: TaskRoute): string {
    return fill(this.tasks.byDefaultWith, { value: this.modelName(route.default.model ?? route.byDefault) });
  }

  protected defaultEffort(route: TaskRoute): string {
    const effort = this.efforts(route).length ? route.default.effort : null;
    return effort ? fill(this.tasks.byDefaultWith, { value: this.tasks.efforts[effort] }) : this.tasks.byDefault;
  }

  private modelName(model: string): string {
    return nameOf(model, this.offered.list(), this.tasks.models);
  }

  protected chooseModel(route: TaskRoute, event: Event): void {
    const model = chosen((event.currentTarget as HTMLSelectElement).value);
    void this.models.choose(route.task, { model });
  }

  protected chooseEffort(route: TaskRoute, event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    const effort = EFFORT_CHOICES.find((candidate) => candidate === value) ?? null;
    void this.models.choose(route.task, { effort });
  }
}
