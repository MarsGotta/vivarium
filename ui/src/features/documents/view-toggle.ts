import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { DocumentMode } from '../../state/document-views.store';
import type { OutlineMode } from '../../state/outline-views.store';

/** How a document is seen: its view, one of the outline's two views, or its text. */
export type DocumentLook = DocumentMode | OutlineMode;

interface Choice {
  readonly look: DocumentLook;
  readonly icon: string;
  readonly label: string;
}

const TEXT: Choice = { look: 'text', icon: 'text', label: es.docViews.text };
const DOCUMENT: readonly Choice[] = [{ look: 'view', icon: 'layout-dashboard', label: es.docViews.view }, TEXT];
const OUTLINE: readonly Choice[] = [
  { look: 'recorrido', icon: 'route', label: es.outlineViews.recorrido },
  { look: 'tablero', icon: 'columns-3', label: es.outlineViews.tablero },
  TEXT,
];

/**
 * «Vista | Texto» of a document (PropBarra): the view Vivarium draws from the text, or the text itself in the editor. The
 * outline has two views, so its control has three: «Recorrido | Tablero | Texto».
 */
@Component({
  selector: 'vv-view-toggle',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    <div class="vv-seg" role="group" [class.three]="outline()" [attr.aria-label]="outline() ? copy.outlineToggle : copy.toggle">
      @for (choice of choices(); track choice.look) {
        <button type="button" [attr.aria-pressed]="look() === choice.look" (click)="changed.emit(choice.look)"><ki-icon [name]="choice.icon" aria-hidden="true" />{{ choice.label }}</button>
      }
    </div>
  `,
  styles: `
    :host { display: block; flex: none; }
    .vv-seg { width: 168px; }
    .vv-seg.three { width: 264px; }
  `,
})
export class ViewToggle {
  readonly look = input.required<DocumentLook>();
  /** Whether it is the outline's, with its two views. */
  readonly outline = input(false);
  readonly changed = output<DocumentLook>();
  protected readonly copy = es.docViews;
  protected readonly choices = computed(() => (this.outline() ? OUTLINE : DOCUMENT));
}
