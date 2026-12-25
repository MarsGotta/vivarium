import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { RootStore } from '../../state/root.store';
import { Thinking } from '../../shared/thinking';

/** The foot of a new root: where it will be saved, and the AI that offers to fill it (RaizNueva). Nothing it proposes is written until the root is created. */
@Component({
  selector: 'vv-root-fill',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Thinking],
  templateUrl: './root-fill.html',
  styleUrl: './root-fill.css',
})
export class RootFill {
  protected readonly roots = inject(RootStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly aiTag = es.branchMenu.noAi;
  protected readonly copy = es.roots;
  protected readonly step = computed(() => this.roots.fillState().step);
  protected readonly canFill = computed(() => this.connections.available() && this.roots.name().trim().length > 0 && !this.roots.busy());
}
