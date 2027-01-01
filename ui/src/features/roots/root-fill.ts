import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { ChatStore } from '../../state/team/chat.store';
import { ConnectionsStore } from '../../state/team/connections.store';
import { RootPropertiesStore } from '../../state/roots/root-properties.store';
import { RootStore } from '../../state/roots/root.store';
import { NewRootStore } from '../../state/roots/new-root.store';
import { Thinking } from '../../shared/thinking';

/** The foot of a new root: that it saves itself, and the AI that offers to fill it (RaizNueva). Nothing it proposes is written until the root is created. */
@Component({
  selector: 'vv-root-fill',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Thinking],
  templateUrl: './root-fill.html',
  styleUrl: './root-fill.css',
})
export class RootFill {
  protected readonly roots = inject(RootStore);
  protected readonly form = inject(NewRootStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly aiTag = es.branchMenu.noAi;
  protected readonly copy = es.roots;
  protected readonly saved = es.rootPage.properties.saved;
  protected readonly step = computed(() => this.form.fillState().step);
  /** The root's name: the one being written, or the one of the root just made. */
  private readonly name = computed(() => (this.roots.draft() ? this.form.name().trim() : (this.roots.view()?.summary.name ?? '')));
  protected readonly canFill = computed(() => this.connections.available() && this.name().length > 0 && !this.roots.busy());
  private readonly chat = inject(ChatStore);
  private readonly properties = inject(RootPropertiesStore);
  /** While the root is being made, and on the one just made until she leaves it. */
  protected readonly stands = computed(() => this.roots.draft() !== null || (this.properties.fresh() !== null && this.properties.fresh() === this.roots.view()?.summary.id));

  /** Before it has a file the AI fills the form; after, she asks it about the root, and nothing is sent until she does. */
  protected fill(): void {
    if (this.roots.draft()) void this.form.askFill();
    else this.chat.askAboutRoot(this.name());
  }
}
