import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { capitalized } from '../../rules/documents/outline-views';
import { OutlineEditStore } from '../../state/documents/outline-edit.store';
import { DocumentViewsStore, modeKey } from '../../state/documents/document-views.store';
import { OutlineViewsStore } from '../../state/documents/outline-views.store';
import { PracticeStore } from '../../state/voice/practice.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { type DocumentLook, ViewToggle } from '../documents';

const GUIDE = modeKey(null, 'practiceGuide');

/**
 * How the open document is seen, in the bar (PropBarra): «Vista | Texto», or «Recorrido | Tablero | Texto» for the outline.
 * The practice guide has the same control, and its log, which has no view, none.
 */
@Component({
  selector: 'vv-document-modes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, ViewToggle],
  template: `
    @if (look(); as shown) {
      <vv-view-toggle [look]="shown" [outline]="outline()" (changed)="choose($event)" />
    }
    @if (station(); as label) {
      <ki-button class="add-station" variant="quaternary" size="sm" (click)="addStation()"><ki-icon slot="start" name="plus" />{{ label }}</ki-button>
    }
  `,
  styles: `
    :host { display: contents; }
    .add-station { margin-left: 4px; }
  `,
})
export class DocumentModes {
  private readonly views = inject(DocumentViewsStore);
  private readonly outlines = inject(OutlineViewsStore);
  private readonly practice = inject(PracticeStore);
  private readonly openWork = inject(OpenWorkStore);
  /** The outline's own two views, for a work whose kit draws them. */
  protected readonly outline = computed(() => !this.practice.open() && this.views.open()?.kind === 'outline' && this.outlines.drawn(this.openWork.id() ?? ''));
  readonly look = computed<DocumentLook | null>(() => {
    if (this.practice.open()) return this.practice.document() === 'practiceGuide' && this.practice.view()?.exists ? this.views.mode(GUIDE) : null;
    const document = this.views.open();
    if (!document) return null;
    const mode = this.views.mode(document.key);
    return mode === 'view' && this.outline() ? this.outlines.mode(document.workId) : mode;
  });

  private readonly edit = inject(OutlineEditStore);
  /** «+ Episodio», in the outline's three looks, with the kit's word. */
  protected readonly station = computed(() => {
    if (!this.outline()) return null;
    const work = this.openWork.work();
    const noun = this.outlines.stationNoun(work?.id ?? '');
    return noun ? capitalized(noun) : null;
  });

  protected addStation(): void {
    void this.edit.change({ kind: 'addStation' });
  }

  protected choose(look: DocumentLook): void {
    if (this.practice.open()) {
      // What was typed in Texto is saved before the Vista reads the guide.
      if (look === 'view') void this.practice.flush();
      this.views.choose(GUIDE, look === 'text' ? 'text' : 'view');
      return;
    }
    const document = this.views.open();
    if (!document) return;
    if (look === 'recorrido' || look === 'tablero') this.outlines.choose(document.workId, look);
    this.views.look(document.key, look === 'text' ? 'text' : 'view');
  }
}
