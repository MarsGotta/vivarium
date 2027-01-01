import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { es } from '../../copy/es';
import type { DocumentMode } from '../../state/documents/document-views.store';
import type { OutlineMode } from '../../state/documents/outline-views.store';
import { Segments, type Segment } from '../../shared/segments';

/** How a document is seen: its view, one of the outline's two views, or its text. */
export type DocumentLook = DocumentMode | OutlineMode;

const TEXT: Segment<DocumentLook> = { value: 'text', icon: 'text', label: es.docViews.text };
const DOCUMENT: readonly Segment<DocumentLook>[] = [{ value: 'view', icon: 'layout-dashboard', label: es.docViews.view }, TEXT];
const OUTLINE: readonly Segment<DocumentLook>[] = [
  { value: 'recorrido', icon: 'route', label: es.outlineViews.recorrido },
  { value: 'tablero', icon: 'columns-3', label: es.outlineViews.tablero },
  TEXT,
];

/**
 * «Vista | Texto» of a document (PropBarra): the view Vivarium draws from the text, or the text itself in the editor. The
 * outline has two views, so its control has three: «Recorrido | Tablero | Texto».
 */
@Component({
  selector: 'vv-view-toggle',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Segments],
  template: `
    <vv-segments [class.three]="outline()" [segments]="choices()" [value]="look()" [label]="outline() ? copy.outlineToggle : copy.toggle" (chosen)="changed.emit($event)" />
  `,
  styles: `
    :host { display: block; flex: none; }
    vv-segments { width: 172px; }
    vv-segments.three { width: 268px; }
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
