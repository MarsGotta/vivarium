import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';
import type { TreeState, WorkSummary } from '../../engine/bindings';
import { TREE_STATES, stateOf } from '../../rules/library/library';
import { TreesStore } from '../../state/library/trees.store';

let made = 0;

/** What a tree is at, and the menu that changes it: the state itself on a card, «Cambiar estado» in a row of its group (EstadosArbol). */
@Component({
  selector: 'vv-tree-state',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiMenu, KiMenuItem],
  template: `
    @if (named()) {
      <ki-button [attr.id]="anchor" variant="quaternary" size="xs" [attr.aria-label]="copy.changeState + ': ' + work().title">{{ copy.changeState }}</ki-button>
    } @else {
      <button type="button" class="state" [attr.id]="anchor" aria-haspopup="menu" [attr.aria-label]="copy.stateOf + ': ' + copy.states[now()].name">
        <span class="vv-es" [attr.data-e]="now()"></span>{{ copy.states[now()].name }}
      </button>
    }
    <ki-menu [anchor]="anchor" [placement]="named() ? 'bottom-end' : 'bottom-start'" [label]="copy.stateOf" (ki-select)="chose($event)">
      @for (state of states; track state) {
        <ki-menu-item type="radio" [value]="state" [checked]="state === now()">
          <span slot="start" class="vv-es shape" [attr.data-e]="state"></span>
          <span class="name">{{ copy.states[state].name }}</span><span class="hint">{{ copy.states[state].hint }}</span>
        </ki-menu-item>
      }
    </ki-menu>
  `,
  styles: `
    :host { display: inline-flex; }
    .state { display: inline-flex; align-items: center; gap: 7px; min-height: 26px; padding: 0 9px 0 7px; margin-left: -7px; border: 0; border-radius: 7px; background: transparent; font: inherit; font-size: 12px; color: var(--vv-ink-2); cursor: pointer; }
    .state:hover, .state[aria-expanded='true'] { background: var(--vv-sunk); }
    .state:focus-visible { outline: 2px solid var(--vv-moss); outline-offset: 2px; }
    ki-menu { --ki-menu-min-inline-size: 290px; --ki-menu-max-inline-size: 290px; --ki-menu-item-padding: 6px; --ki-menu-gap: 10px; --ki-menu-item-icon-size: 14px; }
    /* The shape keeps a column of 14 points, as the check does, and the check stands on the line of the name (Biblioteca). */
    .shape { align-self: flex-start; margin: 4px 2px 0 0; }
    ki-menu-item::part(check) { align-self: flex-start; margin-top: 3px; }
    .name, .hint { display: block; line-height: 20px; }
    .hint { font-size: 12px; line-height: 16px; color: var(--vv-ink-3); white-space: normal; }
  `,
})
export class TreeStateButton {
  readonly work = input.required<WorkSummary>();
  /** In a row of its group the state is said above: the button says what it does. */
  readonly named = input(false);
  private readonly trees = inject(TreesStore);
  protected readonly copy = es.library;
  protected readonly states = TREE_STATES;
  protected readonly anchor = `tree-state-${String((made += 1))}`;
  protected readonly now = computed(() => stateOf(this.work()));

  protected chose(event: CustomEvent<{ value: string }>): void {
    const state = TREE_STATES.find((candidate): candidate is TreeState => candidate === event.detail.value);
    if (state) void this.trees.setState(this.work(), state);
  }
}
