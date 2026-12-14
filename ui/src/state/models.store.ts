import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { Model, Task } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

/** The model that does each task, as the space's agent settings name it (Ajustes › Modelos y salud), and the models connected now. */
@Injectable({ providedIn: 'root' })
export class ModelsStore {
  private readonly engine = inject(Engine);
  private readonly request = signal(0);
  private readonly settings = resource({
    params: () => this.request(),
    loader: () => this.engine.models(),
  });
  readonly loaded = computed(() => this.settings.hasValue());
  readonly unavailable = computed(() => this.settings.error() !== undefined);
  /** The models connected now. */
  readonly connected = computed<readonly Model[]>(() => this.settings.value()?.connected ?? []);
  readonly codexConnected = computed(() => this.connected().includes('codex'));

  refresh(): void {
    this.request.update((request) => request + 1);
  }

  /** The model of a task. */
  modelOf(task: Task): Model | null {
    return this.settings.value()?.tasks.find((entry) => entry.task === task)?.model ?? null;
  }

  /** The models offered for a task: the connected ones that can do it, and the one it has. */
  optionsFor(task: Task): Model[] {
    const entry = this.settings.value()?.tasks.find((candidate) => candidate.task === task);
    const current = entry?.model;
    return (['claude', 'codex'] as const).filter((model) => model === current || entry?.offers.includes(model));
  }
}
