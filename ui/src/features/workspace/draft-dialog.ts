import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, inject, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { DraftStore } from '../../state/draft.store';

@Component({
  selector: 'vv-draft-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './draft-dialog.html',
  styleUrls: ['./review-dialog.css', './draft-dialog.css'],
})
export class DraftDialog {
  protected readonly drafts = inject(DraftStore);
  protected readonly copy = es.drafts;
  protected readonly direction = this.drafts.requestDialog()?.direction ?? '';
  private readonly modal = viewChild.required<ElementRef<HTMLDialogElement>>('modal');

  constructor() {
    afterNextRender(() => this.modal().nativeElement.showModal());
  }
}
