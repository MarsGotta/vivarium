import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton, KiDialog, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { CloudGithubStore } from '../../state/cloud-github.store';
import { CloudConnectStore } from '../../state/cloud-connect.store';
import { CloudStore } from '../../state/cloud.store';
import { CloudConnectSteps } from './cloud-connect-steps';

/** The dialogs of Copia.dc.html over the page: the steps of connecting, «Qué se sube» and disconnecting. */
@Component({
  selector: 'vv-cloud-dialogs',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CloudConnectSteps, KiButton, KiDialog, KiIcon],
  templateUrl: './cloud-dialogs.html',
  styleUrl: './cloud-dialogs.css',
})
export class CloudDialogs {
  protected readonly connect = inject(CloudConnectStore);
  protected readonly cloud = inject(CloudStore);
  protected readonly copy = es.cloud;
  protected readonly github = inject(CloudGithubStore);

  protected async disconnect(): Promise<void> {
    this.connect.disconnecting.set(false);
    await this.cloud.disconnect();
  }
}
