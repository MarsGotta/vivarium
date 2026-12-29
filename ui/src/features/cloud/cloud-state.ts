import { ChangeDetectionStrategy, Component, computed, inject, resource, signal } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { type StateWayOut, leftOutWords, stateView } from '../../rules/cloud';
import { CloudConnectStore } from '../../state/cloud-connect.store';
import { CloudStore } from '../../state/cloud.store';

/** How the copy is, with its way out (CopiaEstados), «Poner al día», the menu of the copy and the files that do not fit. */
@Component({
  selector: 'vv-cloud-state',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiProgress],
  templateUrl: './cloud-state.html',
  styleUrl: './cloud-state.css',
})
export class CloudState {
  protected readonly cloud = inject(CloudStore);
  protected readonly connect = inject(CloudConnectStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.cloud;
  /** What she asks of the menu that needs a dialog: the page draws them. */
  protected readonly view = computed(() => {
    const status = this.cloud.told();
    return stateView(this.cloud.inICloud() ? { ...status, state: { type: 'inICloud' } } : status, this.cloud.now());
  });
  protected readonly progress = computed(() => {
    const { state } = this.cloud.status();
    return state.type === 'catchingUp' ? state.progress : null;
  });
  protected readonly leftOut = computed(() => leftOutWords(this.cloud.status().leftOut));
  private readonly moving = signal(false);
  protected readonly busy = this.moving.asReadonly();
  protected readonly moveFailed = signal(false);
  /** Where the copy is and as whom, on top of the menu as the board draws it. */
  protected readonly account = computed(() => {
    const { github, user } = this.cloud.status();
    return github && user ? fill(this.copy.account, { login: user }) : '';
  });
  private readonly folder = resource({ loader: () => this.engine.spaceFolder() });

  protected selected(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'sends') this.connect.sends.set(true);
    else if (value === 'view') void this.engine.openGithubPage('copy').catch(() => undefined);
    else if (value === 'change') this.connect.start();
    else if (value === 'disconnect') this.connect.disconnecting.set(true);
  }

  protected wayOut(way: StateWayOut | 'find'): void {
    if (way === 'retry' || way === 'goOn') void this.cloud.catchUp();
    else if (way === 'signIn' || way === 'find') this.connect.enterAgain();
    else if (way === 'gone') this.connect.start();
  }

  /** «Moverla»: to a folder of her home with the space's name; «Elegir dónde…»: inside the one she picks. */
  protected async move(pick: boolean): Promise<void> {
    const path = this.folder.value();
    if (!path || this.moving()) return;
    this.moving.set(true);
    this.moveFailed.set(false);
    try {
      const name = path.slice(path.lastIndexOf('/') + 1);
      const parent = pick ? await this.engine.pickAuthorFolder() : /^\/Users\/[^/]+/.exec(path)?.[0] ?? null;
      if (!parent) return;
      await this.engine.moveSpaceOutOfIcloud(`${parent}/${name}`);
      this.cloud.inICloud.set(false);
      this.folder.reload();
    } catch {
      this.moveFailed.set(true);
    } finally {
      this.moving.set(false);
      await this.cloud.refresh();
    }
  }

  protected reveal(path: string): void {
    void this.engine.revealInFinder({ kind: 'file', path }).catch(() => undefined);
  }
}
