import { ChangeDetectionStrategy, Component, computed, effect, inject, untracked } from '@angular/core';
import { es } from '../../copy/es';
import { Toast } from '../../shared/toast';
import { CloudStore } from '../../state/cloud.store';
import { WorkStore } from '../../state/work.store';
import { CloudArrived } from './cloud-arrived';
import { CloudQuestions } from './cloud-questions';
import { VersionsDesk } from './versions-desk';

/**
 * What the copy tells over the foot of the writing: the text she has open that changed elsewhere, what waits for her answer and
 * the notice of the answer. It also keeps the two versions drawn in their places while she looks at them.
 */
@Component({
  selector: 'vv-cloud-foot',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CloudArrived, CloudQuestions, Toast],
  template: `<div class="foot"><vv-cloud-arrived /><vv-cloud-questions [floating]="true" /></div>
    <vv-toast [text]="desk.kept()?.words ?? null" [icon]="desk.kept()?.words === failed ? 'info' : 'check'" [action]="undo" (acted)="desk.undo()" />`,
  styles: ':host { display: contents; } :host[hidden] { display: none; } .foot { position: absolute; left: 8px; bottom: 8px; z-index: 21; display: flex; flex-direction: column; gap: 8px; box-sizing: border-box; width: 552px; max-width: calc(100% - 16px); max-height: 60vh; padding: 16px; overflow: auto; }',
})
export class CloudFoot {
  private readonly cloud = inject(CloudStore);
  private readonly work = inject(WorkStore);
  protected readonly desk = inject(VersionsDesk);
  protected readonly undo = es.cloud.question.undo;
  protected readonly failed = es.cloud.question.failed;
  private readonly openBranch = computed(() => {
    const work = this.work.work()?.id;
    const open = this.work.current()?.id;
    return work && open ? `${work}/${open}` : null;
  });

  constructor() {
    effect(() => {
      const branch = this.openBranch();
      if (branch !== null) untracked(() => this.cloud.bringBack(branch));
    });
    effect(() => {
      // Every time another text, or another reading of it, is in the editor.
      this.work.loaded();
      this.desk.draw();
    });
  }
}
