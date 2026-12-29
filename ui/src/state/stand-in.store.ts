import { Injectable, inject, signal } from '@angular/core';
import { es } from '../copy/es';
import { Engine } from '../engine/engine.service';

/** How long the notice stays. */
const NOTICE = 6000;

/** Says that Claude does a task she started, because the Codex chosen for it is away. */
@Injectable({ providedIn: 'root' })
export class StandIn {
  private readonly said = signal<string | null>(null);
  readonly notice = this.said.asReadonly();
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    void inject(Engine).onClaudeStandsIn(() => this.say()).catch(() => undefined);
  }

  private say(): void {
    clearTimeout(this.timer);
    this.said.set(es.comments.fellBack);
    this.timer = setTimeout(() => this.said.set(null), NOTICE);
  }
}
