import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { GenericView, OutlineView } from '../../engine/bindings';
import { type OutlineMode, OutlineViewsStore } from '../../state/outline-views.store';
import { DocCards } from './doc-cards';
import { DocNotes } from './doc-notes';
import { OutlineBoard } from './outline/outline-board';
import { OutlineRecorrido } from './outline/outline-recorrido';

/**
 * The Vista of the Escaleta (P19): its two views of the same document, the Recorrido (DocEscaleta) and the Tablero
 * (DocEscaletaTablero), each opening the other; under the Recorrido, what the views do not draw stays under «Notas». A work
 * whose kit has no outline sees its recognised paragraphs as cards, as every document does.
 * Its inputs are the API the frame calls it with: the work, the document, the view's data and the outline the engine read.
 */
@Component({
  selector: 'vv-doc-outline-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DocCards, DocNotes, OutlineBoard, OutlineRecorrido],
  template: `
    @if (outline(); as outline) {
      @if (mode() === 'tablero') {
        <vv-outline-board [workId]="workId()" [outline]="outline" (recorrido)="choose('recorrido')" />
      } @else {
        <vv-outline-recorrido [workId]="workId()" [outline]="outline" (board)="choose('tablero')" />
        <vv-doc-notes [notes]="view().notes" />
      }
    } @else {
      <vv-doc-cards [cards]="view().cards" [empty]="!view().notes.length" />
      <vv-doc-notes [notes]="view().notes" />
    }
  `,
  styles: `:host { display: block; }`,
})
export class DocOutlineView {
  readonly workId = input.required<string>();
  readonly documentId = input.required<string>();
  /** What the engine read in the document for its view: the notes, and the cards of a kit with no outline. */
  readonly view = input.required<GenericView>();
  /** When the document's last saved version was made, in seconds since 1970. */
  readonly updatedAt = input(0);
  /** The Recorrido and the Tablero, when the work's kit has an outline. */
  readonly outline = input<OutlineView | null>(null);
  private readonly views = inject(OutlineViewsStore);
  protected readonly mode = computed(() => this.views.mode(this.workId()));

  protected choose(mode: OutlineMode): void {
    this.views.choose(this.workId(), mode);
  }
}
