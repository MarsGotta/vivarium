import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { es } from '../../../copy/es';
import { Toast } from '../../../shared/toast';
import { RootPageStore } from '../../../state/root-page.store';

/** What was just done to the root, with «Deshacer» when it can be taken back. */
@Component({
  selector: 'vv-root-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Toast],
  template: `@if (page.notice(); as said) {
    <vv-toast icon="check" [text]="said.text" [action]="said.undo ? undo : null" (acted)="said.undo?.()" />
  }`,
  host: { '(document:keydown.meta.z)': 'back($event)' },
})
export class RootNotice {
  protected readonly page = inject(RootPageStore);
  protected readonly undo = es.rootPage.properties.undo;

  /** ⌘Z takes back what the notice offers, unless she is writing. */
  protected back(event: Event): void {
    const writing = (event.target as HTMLElement).closest?.('input, textarea, ki-input, ki-textarea, [contenteditable="true"]');
    const action = this.page.notice()?.undo;
    if (writing || !action) return;
    event.preventDefault();
    action();
  }
}
