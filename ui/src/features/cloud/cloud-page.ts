import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { type ChangeRow, changeGroups, deviceIcon, whenWords } from '../../rules/cloud';
import { Toast } from '../../shared/toast';
import { CloudGithubStore } from '../../state/cloud-github.store';
import { CloudConnectStore } from '../../state/cloud-connect.store';
import { CloudStore } from '../../state/cloud.store';
import { SpaceStore } from '../../state/space.store';
import { CloudChanges } from './cloud-changes';
import { CloudDetail } from './cloud-detail';
import { CloudDialogs } from './cloud-dialogs';
import { CloudOpener } from './cloud-opener';
import { CloudQuestions } from './cloud-questions';
import { CloudState } from './cloud-state';

/**
 * «Copia en la nube» (P25, Copia.dc.html): how the copy is, the author's devices and the last changes, with the detail of one at the
 * right. With no copy the list is still there, with what was done on this Mac. With a work open it stands in the centre of the
 * workspace; from the library it takes the window with a bar of its own.
 */
@Component({
  selector: 'vv-cloud-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CloudChanges, CloudDetail, CloudDialogs, CloudQuestions, CloudState, KiButton, KiIcon, KiIconButton, Toast],
  templateUrl: './cloud-page.html',
  styleUrl: './cloud-page.css',
  host: { '[class.vv-window]': '!framed()', '[class.framed]': 'framed()', '(keydown.escape)': 'escape()' },
})
export class CloudPage {
  readonly framed = input(false);
  protected readonly cloud = inject(CloudStore);
  protected readonly connect = inject(CloudConnectStore);
  private readonly space = inject(SpaceStore);
  protected readonly opener = inject(CloudOpener);
  protected readonly icon = deviceIcon;
  protected readonly github = inject(CloudGithubStore);
  protected readonly copy = es.cloud;
  /** «GitHub · cuenta …», for a copy that is there. */
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  private readonly picked = signal<string | null>(null);
  protected readonly groups = computed(() => {
    const days = this.cloud.days();
    if (!days) return null;
    const groups = changeGroups(days, this.cloud.now());
    // With no copy there is one device: the list is what was done here.
    return this.cloud.connected() ? groups : groups.map((group) => ({ ...group, rows: group.rows.filter((row) => row.here) })).filter((group) => group.rows.length > 0);
  });
  protected readonly selected = computed<ChangeRow | null>(() => {
    const key = this.picked();
    return this.groups()?.flatMap((group) => group.rows).find((row) => row.key === key) ?? null;
  });
  protected readonly devices = computed(() => [...this.cloud.status().devices].sort((a, b) => Number(b.here) - Number(a.here)));

  /** This Mac is at «Ahora» unless something of it still waits. */
  protected caughtUp({ here, at }: { here: boolean; at: number }): string {
    const current = here && ['upToDate', 'catchingUp'].includes(this.cloud.status().state.type);
    return current ? this.copy.thisNow : fill(this.copy.upTo, { when: whenWords(at, this.cloud.now()) });
  }

  constructor() {
    void this.cloud.load();
  }

  protected pick(row: ChangeRow): void {
    this.picked.set(row.key);
  }

  protected close(): void {
    this.picked.set(null);
  }

  /** Escape lets the change go first, and then leaves the page. */
  protected escape(): void {
    if (this.connect.step() !== null) return;
    if (this.picked() !== null) return this.close();
    this.cloud.hide();
  }
}
