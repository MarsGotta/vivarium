import { Injectable, effect, inject } from '@angular/core';
import { Engine } from '../engine/engine.service';
import { type ShellAction, ShellActions } from './shell-actions';

/** Every action the macOS menu can name, as the app's menu declares them. */
const MENU_ACTIONS: readonly ShellAction[] = [
  'newBranch', 'newRoot', 'review', 'draft', 'publish', 'close', 'named', 'copy', 'listen', 'focus', 'reveal', 'navigator', 'panel', 'map', 'metrics', 'search',
];

/**
 * The macOS menu bar and the screen. What the author chooses in the menu runs the action the screen registered for it,
 * which is the one its own button runs; and the menu is told after each change which actions can be done, so an item
 * is unavailable when its button is. The menu itself holds no product logic.
 */
@Injectable({ providedIn: 'root' })
export class AppMenu {
  private readonly engine = inject(Engine);
  private readonly shell = inject(ShellActions);

  constructor() {
    this.engine.onAppMenu((action) => {
      if ((MENU_ACTIONS as readonly string[]).includes(action)) this.shell.run(action as ShellAction);
    }).catch(() => undefined);
    effect(() => {
      const enabled = MENU_ACTIONS.filter((action) => this.shell.can(action));
      void this.engine.setMenuState(enabled).catch(() => undefined);
    });
  }
}
