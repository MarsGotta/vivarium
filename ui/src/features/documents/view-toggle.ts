import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es } from '../../copy/es';
import type { DocumentMode } from '../../state/document-views.store';

/**
 * «Vista · Texto» at the top right of a document of the work (DocVistaTexto): the view Vivarium draws from the text, or the
 * text itself in the editor. The canvas's segmented control (`.vv-seg`), as the lateral's modes and the map's use it.
 */
@Component({
  selector: 'vv-view-toggle',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="vv-seg" role="group" [attr.aria-label]="copy.toggle">
      <button type="button" [attr.aria-pressed]="mode() === 'view'" (click)="changed.emit('view')">{{ copy.view }}</button>
      <button type="button" [attr.aria-pressed]="mode() === 'text'" (click)="changed.emit('text')">{{ copy.text }}</button>
    </div>
  `,
  styles: `
    :host { display: block; }
    .vv-seg { width: 136px; }
  `,
})
export class ViewToggle {
  readonly mode = input.required<DocumentMode>();
  readonly changed = output<DocumentMode>();
  protected readonly copy = es.docViews;
}
