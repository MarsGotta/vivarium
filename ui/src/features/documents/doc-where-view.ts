import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import type { GenericView } from '../../engine/bindings';
import { WhereWeAreView } from './where/where-we-are-view';

/**
 * The Vista of Dónde estamos (DocDonde): what is due today, the season, the calendar, what was published and decided
 * lately, what is pending and the last note, computed by the engine from the work, then the paragraphs it does not use
 * under «Sin clasificar». Its inputs are the API the frame calls it with: the work, the document and the generic view's data.
 */
@Component({
  selector: 'vv-doc-where-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [WhereWeAreView],
  // Its «Sin clasificar» are the shared ones, inside the view, with «Preparar para la vista» right above them as in every view.
  template: `<vv-where-we-are-view [workId]="workId()" />`,
  // DocDonde's view is 1040 points of text with 32 on each side: in the editor's 1040-point column it takes those 32 from the
  // pane's own padding, so it stands where the board draws it, across the main area.
  styles: `:host { display: block; margin: 0 -32px; }`,
})
export class DocWhereView {
  readonly workId = input.required<string>();
  readonly documentId = input.required<string>();
  /** What the engine read in the document for its view; Dónde estamos draws its own, from `where_we_are_view`. */
  readonly view = input.required<GenericView>();
  /** When the document's last saved version was made, in seconds since 1970. */
  readonly updatedAt = input(0);
}
