import { ChangeDetectionStrategy, Component, computed, effect, inject, untracked } from '@angular/core';
import { CloudStore } from '../../state/cloud/cloud.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { CloudArrived } from './cloud-arrived';
import { CloudQuestions } from './cloud-questions';
import { VersionsDesk } from './versions-desk';

/**
 * What the copy tells over the foot of the writing: the text she has open that changed elsewhere and what waits for her answer.
 * It also keeps the two versions drawn in their places while she looks at them.
 */
@Component({
  selector: 'vv-cloud-foot',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CloudArrived, CloudQuestions],
  template: '<div class="foot"><vv-cloud-arrived /><vv-cloud-questions [floating]="true" /></div>',
  styles: ':host { display: contents; } :host[hidden] { display: none; } .foot { position: absolute; left: 8px; bottom: 8px; z-index: 21; display: flex; flex-direction: column; gap: 8px; box-sizing: border-box; width: 552px; max-width: calc(100% - 16px); max-height: 60vh; padding: 16px; overflow: auto; pointer-events: none; } .foot > * { pointer-events: auto; }',
})
export class CloudFoot {
  private readonly cloud = inject(CloudStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly desk = inject(VersionsDesk);
  private readonly openBranch = computed(() => {
    const work = this.openWork.id();
    const open = this.session.current()?.id;
    return work && open ? `${work}/${open}` : null;
  });

  constructor() {
    effect(() => {
      const branch = this.openBranch();
      if (branch !== null) untracked(() => this.cloud.bringBack(branch));
    });
    effect(() => {
      // Every time another text, or another reading of it, is in the editor.
      this.session.loaded();
      this.desk.draw();
    });
  }
}
