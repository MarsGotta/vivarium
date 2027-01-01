import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiDialog, KiIcon, KiInput, KiProgress, KiSpinner } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { whenWords } from '../../rules/cloud/cloud';
import { CloudConnectStore } from '../../state/cloud/cloud-connect.store';
import { CloudGithubStore } from '../../state/cloud/cloud-github.store';
import { CloudStore } from '../../state/cloud/cloud.store';
import { SpaceStore } from '../../state/library/space.store';
import { CloudNoEntry } from './cloud-no-entry';
import { CloudSignIn } from './cloud-sign-in';

/** The three steps of connecting (Copia.dc.html), with what may already be at the place she chose. */
@Component({
  selector: 'vv-cloud-connect-steps',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CloudNoEntry, CloudSignIn, KiButton, KiDialog, KiIcon, KiInput, KiProgress, KiSpinner],
  templateUrl: './cloud-connect-steps.html',
  styleUrl: './cloud-dialogs.css',
})
export class CloudConnectSteps {
  protected readonly connect = inject(CloudConnectStore);
  protected readonly github = inject(CloudGithubStore);
  private readonly cloud = inject(CloudStore);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.cloud;
  protected readonly places = computed(() => {
    const { connectFlow } = this.copy;
    const other = { id: 'other' as const, icon: 'link', title: connectFlow.other, why: connectFlow.otherWhy };
    if (!this.github.available()) return [other];
    return [{ id: 'github' as const, icon: 'cloud', title: connectFlow.github, why: connectFlow.githubWhy }, other];
  });
  private readonly progress = computed(() => {
    const { state } = this.cloud.status();
    return state.type === 'catchingUp' ? state.progress : null;
  });
  protected readonly sent = computed(() => this.progress()?.done);
  protected readonly all = computed(() => this.progress()?.total || 1);
  protected readonly counted = computed(() => {
    const progress = this.progress();
    return progress ? fill(es.cloud.bring.files, { done: String(progress.done), total: String(progress.total) }) : '';
  });
  /** The tree the upload has come to. */
  protected readonly tree = computed(() => this.progress()?.tree ?? '');
  /** The code is on the screen and GitHub has not said anything yet. */
  protected readonly waiting = computed(() => this.github.signIn().type === 'waiting');
  protected readonly existing = computed(() => {
    const found = this.connect.found();
    if (!found) return null;
    const status = this.space.status();
    const from = found.device ? fill(this.copy.existing.from, { device: found.device }) : '';
    const values = { count: String(found.trees), when: whenWords(found.at, this.cloud.now()), from };
    return {
      title: fill(this.copy.existing.title, { space: status?.kind === 'space' ? status.folder : '' }),
      body: fill(found.trees === 1 ? this.copy.existing.one : this.copy.existing.many, values),
    };
  });

  protected step(n: number): string {
    return fill(this.copy.connectFlow.step, { n: String(n), total: '3' });
  }

  /** «No, crear otra copia»: at GitHub a repository with another name, elsewhere another address. */
  protected another(): void {
    if (this.connect.place() === 'github') void this.connect.create(false, true);
    else this.connect.go('address');
  }
}
