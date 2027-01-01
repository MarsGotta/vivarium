import { Injectable, inject } from '@angular/core';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { Notices } from '../base/notices.store';

/** Says that Claude does a task she started, because the Codex chosen for it is away. */
@Injectable({ providedIn: 'root' })
export class StandIn {
  constructor() {
    const notices = inject(Notices);
    void inject(Engine).onClaudeStandsIn(() => notices.say({ text: es.comments.fellBack })).catch(() => undefined);
  }
}
