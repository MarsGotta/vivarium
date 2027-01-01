import { Injectable, computed, inject, linkedSignal, resource, signal } from '@angular/core';
import type { Model, ModelSettings, Task } from '../../engine/bindings';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { OpenWorkStore } from '../tree/open-work.store';

/** The model that does each task, as the agent settings of the space, and of the open work over them, name it (Ajustes › Modelos y salud), and the models connected now. */
@Injectable({ providedIn: 'root' })
export class ModelsStore {
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  /** Only another work is a reason to read again: the open one changes with every save. */
  private readonly workId = computed(() => this.openWork.id() ?? null);
  private readonly request = signal(0);
  private readonly settings = resource({
    params: () => ({ request: this.request(), work: this.workId() }),
    loader: ({ params }) => this.engine.models(params.work),
  });
  /** What was last read holds while it is read again, as when a work opens: nobody is taken for disconnected meanwhile. */
  private readonly known = linkedSignal<ModelSettings | undefined, ModelSettings | undefined>({
    source: () => (this.settings.hasValue() ? this.settings.value() : undefined),
    computation: (read, before) => read ?? before?.value,
  });
  /** The models connected now. */
  readonly connected = computed<readonly Model[]>(() => this.known()?.connected ?? []);
  readonly codexConnected = computed(() => this.connected().includes('codex'));

  refresh(): void {
    this.request.update((request) => request + 1);
  }

  /** The model of a task. */
  modelOf(task: Task): Model | null {
    return this.known()?.tasks.find((entry) => entry.task === task)?.model ?? null;
  }

  /** The model the chat task names, when it names one of its tool's. */
  readonly chatName = computed(() => this.known()?.tasks.find((entry) => entry.task === 'chat')?.name ?? null);

  /** Who does a task, as the author is told: the model, and the program of theirs that runs it. */
  namesFor(task: Task): { model: string; agent: string } {
    const model = this.modelOf(task) ?? 'claude';
    return { model: es.settings.modelNames[model], agent: es.settings.agentNames[model] };
  }
}
