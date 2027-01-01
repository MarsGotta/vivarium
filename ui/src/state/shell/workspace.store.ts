import { Injectable, computed, inject, linkedSignal, signal } from '@angular/core';
import { type FoldReason, type PanelFold, UNFOLDED, folding, setByHand } from '../../rules/shell/panel-fold';
import { OpenWorkStore } from '../tree/open-work.store';

/**
 * What the workspace shows around the text of the open work, and what its views are asked to show. Whoever attends to a request
 * says so, and it is gone.
 */
@Injectable({ providedIn: 'root' })
export class WorkspaceStore {
  private readonly open = inject(OpenWorkStore);
  /** The navigator and the panel are shown or not for as long as the work is open: another one starts with both. */
  private readonly navigator = linkedSignal({ source: this.open.visits, computation: () => true });
  readonly navigatorShown = this.navigator.asReadonly();
  private readonly panel = linkedSignal<number, PanelFold>({ source: this.open.visits, computation: () => UNFOLDED });
  readonly panelShown = computed(() => this.panel().shown);
  private readonly besideRoot = signal(false);
  /** Whether the right panel is open beside a root card, because the author asked the AI about the root. */
  readonly rootPanel = this.besideRoot.asReadonly();
  private readonly deletedGroup = signal(false);
  /** Whether the «Borrados» group at the foot of the tree is open: the line in Versiones opens it too. */
  readonly deletedOpen = this.deletedGroup.asReadonly();
  private readonly canonHeading = signal('');
  /** The canon document open in Canon, by its heading («Temporada 1 · Episodio 1»): the trail ends with it (Canon). */
  readonly canonPlace = this.canonHeading.asReadonly();

  showNavigator(shown: boolean): void {
    this.navigator.set(shown);
  }

  showPanel(shown: boolean): void {
    this.panel.set(setByHand(shown));
  }

  /** The window became too narrow for the panel, or a document opened; or that is over. */
  foldPanel(reason: FoldReason, holds: boolean): void {
    this.panel.update((fold) => folding(fold, reason, holds));
  }

  showRootPanel(shown: boolean): void {
    this.besideRoot.set(shown);
  }

  showDeleted(shown: boolean): void {
    this.deletedGroup.set(shown);
  }

  /** The canon view says which of its documents is open; '' when none is. */
  canonOpenAt(heading: string): void {
    this.canonHeading.set(heading);
  }
}
