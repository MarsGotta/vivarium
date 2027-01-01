import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../copy/es';
import { joinWith } from '../rules/phrases';
import { HeldForms } from '../state/library/held-forms';
import { AppClosing } from './app-closing';

/** The question when she closes the app with a form half filled in: she stays on it, or closes without its words. */
@Component({
  selector: 'vv-unsaved-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog],
  template: `
    @if (forms.asking()) {
      <ki-dialog open [heading]="copy.title" (ki-close)="forms.asking.set(null)">
        <p class="body">{{ body() }}</p>
        <ki-button slot="footer" variant="quaternary" size="sm" (click)="close()">{{ copy.close }}</ki-button>
        <ki-button slot="footer" variant="primary" size="sm" (click)="forms.asking.set(null)">{{ copy.stay }}</ki-button>
      </ki-dialog>
    }
  `,
  styleUrl: '../features/writing/versions/conflict-dialog.css',
})
export class UnsavedDialog {
  protected readonly forms = inject(HeldForms);
  private readonly closing = inject(AppClosing);
  protected readonly copy = es.unsaved;
  protected readonly body = computed(() => fill(this.copy.body, { where: joinWith(this.forms.asking() ?? [], this.copy.and) }));

  /** Her words stay in their forms until the app is really closed: something else may still keep it open. */
  protected close(): void {
    this.forms.asking.set(null);
    void this.closing.close(true);
  }
}
