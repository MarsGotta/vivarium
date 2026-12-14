import { ChangeDetectionStrategy, Component, output } from '@angular/core';
import { KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';

/**
 * The «⋯» of a place that is not a part (a document, a root, a view, the Cuaderno, the author's pages): every bar ends with
 * it and the panel's toggle (PropBarra). It holds actions only; here, showing the file of what is open.
 */
@Component({
  selector: 'vv-place-more',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiMenu, KiMenuItem],
  template: `
    <ki-icon-button id="place-more" variant="quaternary" size="sm" [label]="copy.placeMore">
      <ki-icon name="ellipsis" />
    </ki-icon-button>
    <ki-menu anchor="place-more" placement="bottom-end" [label]="copy.placeMore" (ki-select)="reveal.emit()">
      <ki-menu-item value="reveal">{{ copy.reveal }}</ki-menu-item>
    </ki-menu>
  `,
  styles: ':host { position: relative; flex: none; display: flex; margin-left: 2px; } ki-icon-button:has(+ ki-menu[open])::part(button) { background: var(--vv-sunk-2); }',
})
export class PlaceMore {
  /** «Mostrar en el Finder»: the workspace knows what is open. */
  readonly reveal = output<void>();
  protected readonly copy = es.cycle;
}
