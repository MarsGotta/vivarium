import { ChangeDetectionStrategy, Component, computed, effect, inject, input, untracked } from '@angular/core';
import { es } from '../../copy/es';
import type { GenericView, OutlineView } from '../../engine/bindings';
import { changedUnits, unitsSeen } from '../../rules/documents/outline-edit';
import { OutlineEditStore } from '../../state/documents/outline-edit.store';
import { type OutlineMode, OutlineViewsStore } from '../../state/documents/outline-views.store';
import { DocCards } from './doc-cards';
import { DocNotes } from './doc-notes';
import { OutlineBoard } from './outline/outline-board';
import { OutlineDayQuestion } from './outline/outline-day-question';
import { OutlineEmpty } from './outline/outline-empty';
import { OutlineRecorrido } from './outline/outline-recorrido';

/**
 * The Vista of the Escaleta (P19): its two views of the same document, the Recorrido (DocEscaleta) and the Tablero
 * (DocEscaletaTablero), chosen in the bar; under the Recorrido, what the views do not draw stays under «Sin clasificar». A work with
 * nothing yet says how to begin. What changed from the Texto or the AI is marked for a moment. A work whose kit has no
 * outline sees its recognised paragraphs as cards, as every document does.
 * Its inputs are the API the frame calls it with: the work, the document, the view's data and the outline the engine read.
 */
@Component({
  selector: 'vv-doc-outline-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DocCards, DocNotes, OutlineBoard, OutlineDayQuestion, OutlineEmpty, OutlineRecorrido],
  template: `
    @if (outline(); as outline) {
      @if (edit.failed()) {
        <p class="vv-meta failed" role="status">{{ failed }}</p>
      }
      @if (!outline.stations.length) {
        <vv-outline-empty [outline]="outline" />
        <vv-doc-notes [notes]="view().notes" />
      } @else if (mode() === 'tablero') {
        <vv-outline-board [outline]="outline" />
      } @else {
        <vv-outline-recorrido [workId]="workId()" [outline]="outline" (board)="choose('tablero')" />
        <vv-doc-notes [notes]="view().notes" />
      }
      <vv-outline-day-question />
    } @else {
      <vv-doc-cards [cards]="view().cards" [empty]="!view().notes.length" />
      <vv-doc-notes [notes]="view().notes" />
    }
  `,
  styles: `
    :host { display: block; }
    :host(.fills) { display: flex; flex-direction: column; flex: 1 1 0; min-height: 0; }
    .failed { margin: 10px 24px 0; }
  `,
  host: { '[class.fills]': "mode() === 'tablero'" },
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
  protected readonly edit = inject(OutlineEditStore);
  protected readonly failed = es.outlineViews.changeFailed;
  protected readonly mode = computed(() => this.views.mode(this.workId()));

  constructor() {
    // What the units say now against what they said the last time the author looked: what another hand changed is marked.
    effect(() => {
      const outline = this.outline();
      const workId = this.workId();
      if (!outline) return;
      untracked(() => {
        const now = unitsSeen(outline);
        const before = this.views.seen(workId);
        this.views.remember(workId, now);
        if (before) this.views.mark(changedUnits(before, now).filter((unit) => !this.edit.wrote(unit)));
      });
    });
  }

  protected choose(mode: OutlineMode): void {
    this.views.choose(this.workId(), mode);
  }
}
