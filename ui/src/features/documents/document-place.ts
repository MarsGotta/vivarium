import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import type { DocumentMode } from '../../state/document-views.store';
import { DocumentFrame, type FramedDocument } from './document-frame';
import { ViewToggle } from './view-toggle';

/**
 * Where a document of the work stands in the editor's column (P19): «Vista · Texto» at its top right, and its Vista in place
 * of the text while it is chosen. The column keeps the text in its editor under it, out of sight.
 */
@Component({
  selector: 'vv-document-place',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DocumentFrame, ViewToggle],
  template: `
    @if (toggle()) {
      <vv-view-toggle class="doc-toggle" [mode]="mode()" (changed)="changed.emit($event)" />
    }
    @if (shown(); as kind) {
      <vv-document-frame [workId]="workId()" [documentId]="documentId()" [kind]="kind" />
    }
  `,
  styles: `
    :host { display: contents; }
    /* At the top right of the column, over the line of the document's eyebrow. */
    .doc-toggle { position: absolute; top: -4px; right: 0; z-index: 1; }
    /* Over the Escaleta's Tablero, which takes the whole pane: in its top bar, beside its controls. */
    :host-context(.outline-tablero) .doc-toggle { top: 17px; right: 24px; }
    /* Dónde estamos draws its own first line at the top of its view (DocDonde): the control stands just above it. */
    :host-context([data-vista="whereWeAre"]) .doc-toggle { top: -14px; }
  `,
})
export class DocumentPlace {
  /** The document whose Vista is shown, or null while its text is. */
  readonly shown = input<FramedDocument | null>(null);
  readonly mode = input<DocumentMode>('view');
  /** Whether «Vista · Texto» is on screen: not while the text is read aloud, in a version or in focus mode. */
  readonly toggle = input(false);
  readonly workId = input<string | null>(null);
  readonly documentId = input('');
  readonly changed = output<DocumentMode>();
}
