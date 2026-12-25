import { ChangeDetectionStrategy, Component, InjectionToken, type Signal, inject } from '@angular/core';
import type { ViewDocument } from '../../engine/bindings';
import { PrepareForView } from './prepare-for-view';

/** What «Preparar para la vista» needs from the Vista it stands in: the document, how many paragraphs are under «Sin clasificar», and what to do once one is marked. */
export interface ViewMarksPlace {
  readonly document: Signal<ViewDocument | null>;
  readonly notes: Signal<number | null>;
  accepted(): void;
}

/** The Vista frame provides its document to the «Preparar para la vista» line its view draws. */
export const VIEW_MARKS = new InjectionToken<ViewMarksPlace>('vv.viewMarks');

/**
 * «Preparar para la vista» where a view draws it: right above «Sin clasificar», which it works on (the paragraphs that have no mark
 * yet), or at the end of a view that draws no «Sin clasificar» of its own. It shows only while the view leaves paragraphs under
 * «Sin clasificar», a run is on, or proposals wait; outside a Vista frame it draws nothing.
 */
@Component({
  selector: 'vv-view-marks',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [PrepareForView],
  template: `
    @if (place; as at) {
      <vv-prepare-for-view class="view-marks" [document]="at.document()" [notes]="at.notes()" (accepted)="at.accepted()" />
    }
  `,
  styles: `:host { display: block; }`,
})
export class ViewMarks {
  protected readonly place = inject(VIEW_MARKS, { optional: true });
}
