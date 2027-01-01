import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { Task, TaskRoute, Effort } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** The model and the effort of each kind of task in the author space, with what holds when she chooses nothing. */
@Injectable({ providedIn: 'root' })
export class AgentModelsStore {
  private readonly engine = inject(Engine);
  private readonly request = signal(0);
  private readonly listing = resource({
    params: () => this.request(),
    loader: () => this.engine.agentModels(),
  });
  private readonly refusal = signal(false);
  /** What a choice has brought back, until the next read says the same. */
  private readonly kept = signal<TaskRoute[] | null>(null);
  readonly routes = computed<readonly TaskRoute[]>(() => this.kept() ?? this.listing.value() ?? []);
  readonly loaded = computed(() => this.kept() !== null || this.listing.hasValue());
  readonly unavailable = computed(() => this.listing.error() !== undefined && this.kept() === null);
  readonly failed = this.refusal.asReadonly();

  refresh(): void {
    this.kept.set(null);
    this.request.update((request) => request + 1);
  }

  /** The model and the effort of a task as the space has them now. */
  route(task: Task): TaskRoute | undefined {
    return this.routes().find((candidate) => candidate.task === task);
  }

  /** The last choice still being kept: the next one waits for it, so each starts from what the one before left. */
  private pending: Promise<void> = Promise.resolve();

  /** Keeps a change to the model or the effort of a task; a null takes it back to its default. */
  choose(task: Task, change: { model: string | null } | { effort: Effort | null }): Promise<void> {
    this.pending = this.pending.then(() => this.keep(task, change));
    return this.pending;
  }

  private async keep(task: Task, change: { model: string | null } | { effort: Effort | null }): Promise<void> {
    const route = this.route(task);
    const held = {
      model: route && route.chosen.model !== route.default.model ? route.chosen.model : null,
      effort: route && route.chosen.effort !== route.default.effort ? route.chosen.effort : null,
    };
    const next = { ...held, ...change };
    this.refusal.set(false);
    try {
      this.kept.set(await this.engine.chooseAgentModel(task, next.model, next.effort));
    } catch {
      this.refusal.set(true);
      this.refresh();
    }
  }
}
