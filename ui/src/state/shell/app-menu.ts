import { Injectable, effect, inject } from '@angular/core';
import { Engine } from '../../engine/engine.service';
import { menuWords } from '../../rules/shell/menu-words';
import { type ShellAction, ShellActions } from './shell-actions';
import { OpenWorkStore } from '../tree/open-work.store';

/** Every action the macOS menu can name, as the app's menu declares them. */
const MENU_ACTIONS: readonly ShellAction[] = [
  'newBranch', 'newRoot', 'addMaterial', 'review', 'draft', 'publish', 'close', 'listen', 'focus', 'treeSettings', 'publishWork', 'reveal', 'navigator',
  'panel', 'map', 'metrics', 'search',
];

/**
 * The macOS menu bar and the screen. What the author chooses in the menu runs the action the screen registered for it,
 * which is the one its own button runs; and the menu is told after each change which actions can be done, so an item
 * is unavailable when its button is. The words of the items that name a level come from the open work. The menu itself holds no
 * product logic.
 */
@Injectable({ providedIn: 'root' })
export class AppMenu {
  private readonly engine = inject(Engine);
  private readonly shell = inject(ShellActions);
  private readonly openWork = inject(OpenWorkStore);

  constructor() {
    this.engine.onAppMenu((action) => {
      if ((MENU_ACTIONS as readonly string[]).includes(action)) this.shell.run(action as ShellAction);
    }).catch(() => undefined);
    effect(() => {
      const enabled = MENU_ACTIONS.filter((action) => this.shell.can(action));
      void this.engine.setMenuState(enabled, menuWords(this.openWork.work()?.types ?? [], this.openWork.work()?.installments === false)).catch(() => undefined);
    });
  }
}
