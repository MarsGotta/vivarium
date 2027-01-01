import { Injectable, inject } from '@angular/core';
import type { TypeInfo, WorkTypes } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** The types of root a work has of its own, as she adds, changes and takes them out in Ajustes. */
@Injectable({ providedIn: 'root' })
export class WorkTypesStore {
  private readonly engine = inject(Engine);

  save(workId: string, info: TypeInfo): Promise<WorkTypes> {
    return this.engine.saveWorkType(workId, info);
  }

  remove(workId: string, typeId: string): Promise<WorkTypes> {
    return this.engine.removeWorkType(workId, typeId);
  }
}
