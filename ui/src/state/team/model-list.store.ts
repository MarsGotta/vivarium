import { inject, Injectable, signal } from '@angular/core';
import type { ModelCatalogue } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { NO_MODELS } from '../../rules/team/task-models';

/**
 * The models each tool offers on this Mac. Asked when first needed, never at start-up; the engine keeps what the
 * tools said until the connections are checked again, so asking again is cheap. A tool that does not answer offers
 * nothing here, and what is offered is what the app offers without a list: nothing to tell her.
 */
@Injectable({ providedIn: 'root' })
export class ModelListStore {
  private readonly engine = inject(Engine);
  private readonly known = signal<ModelCatalogue>(NO_MODELS);
  readonly list = this.known.asReadonly();

  async load(): Promise<void> {
    try {
      this.known.set(await this.engine.modelCatalogue());
    } catch {
      // What was known holds.
    }
  }
}
