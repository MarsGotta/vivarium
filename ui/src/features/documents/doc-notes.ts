import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { es } from '../../copy/es';
import type { Block } from '../../engine/bindings';
import { DocBlock } from './doc-prose';
import { InPlace } from './in-place';
import { ViewMarks } from './view-marks';

/**
 * «Sin clasificar», at the end of every view (DocVistaTexto: «Lo que no cabe, se queda»): each block the view does not recognise, in the
 * order of the text and drawn as the author wrote it, with its headings, lists and tables and never its Markdown. A double
 * click edits a note in place, as it edits a card. «Preparar para la vista», which marks these paragraphs, stands right above.
 */
@Component({
  selector: 'vv-doc-notes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DocBlock, InPlace, ViewMarks],
  template: `
    <vv-view-marks />
    @if (notes().length) {
      <section class="notes" [attr.aria-label]="copy.notes">
        <h2 class="vv-doc-h2">{{ copy.notes }} <span class="vv-meta">{{ copy.notesHint }}</span></h2>
        <div class="vv-prose notes-text">
          @for (note of notes(); track note.id) {
            <div class="note" [vvInPlace]="note.id"><div class="note-block" [vvBlock]="note"></div></div>
          }
        </div>
      </section>
    }
  `,
  styles: `
    :host { display: block; }
    .notes { margin-top: 28px; padding-top: 18px; border-top: 1px solid var(--vv-line); }
    .vv-doc-h2 { margin-bottom: 10px; }
    .notes-text { font-size: calc(15px * var(--vv-text-scale, 1)); line-height: calc(24px * var(--vv-text-scale, 1)); color: var(--vv-ink-2); }
    .note { border-radius: 6px; }
    .note:hover { background: var(--vv-sunk); }
    .note-block > :last-child { margin-bottom: 0.6em; }
  `,
})
export class DocNotes {
  readonly notes = input.required<readonly Block[]>();
  protected readonly copy = es.docViews;
}
