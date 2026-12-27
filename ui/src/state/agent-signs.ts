import { Injectable, inject, signal } from '@angular/core';
import { Engine } from '../engine/engine.service';

/** The signs of life of the agents at work: a wait says that nobody answers only when none has come for a while. */
@Injectable({ providedIn: 'root' })
export class AgentSigns {
  private readonly counted = signal(0);
  /** Changes with each sign. */
  readonly heard = this.counted.asReadonly();

  constructor() {
    void inject(Engine).onAgentHeard(() => this.counted.update((count) => count + 1)).catch(() => undefined);
  }
}
