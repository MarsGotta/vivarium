import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon, KiSpinner } from '@kimen/angular';
import { es } from '../../copy/es';
import { WAIT } from '../../rules/waits';
import { noticed } from '../../shared/noticed';
import { WorkStore } from '../../state/work.store';

/** Whether what the author wrote is in its file (EstadosCarga, «Guardar»): «Guardando…» only past a second, and a save that failed says so and offers to try again. */
@Component({
  selector: 'vv-save-state',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiSpinner],
  template: `
    @if (slow()) {
      <ki-spinner size="xs" [label]="waits.saving" /><span role="status">{{ waits.saving }}</span>
    } @else if (failed()) {
      <ki-icon name="circle-alert" aria-hidden="true" />
      <span role="status">{{ copy.unsaved }} ·</span>
      <ki-button variant="quaternary" size="xs" (click)="retry()">{{ waits.retry }}</ki-button>
    } @else {
      <ki-icon name="check" aria-hidden="true" />{{ copy.saved }}
    }
  `,
  styles: `
    :host { display: inline-flex; align-items: center; gap: 5px; }
    :host([data-failed]) { color: var(--vv-ink); }
    ki-icon { width: 13px; height: 13px; }
    ki-button { margin-inline-start: -4px; }
  `,
  host: { '[attr.data-failed]': "failed() ? '' : null" },
})
export class SaveState {
  private readonly store = inject(WorkStore);
  private readonly saving = computed(() => (this.store.roots.active() ? this.store.roots.saving() : this.store.saving()));
  protected readonly slow = noticed(() => this.saving(), WAIT.saving);
  protected readonly failed = computed(() => (this.store.roots.active() ? this.store.roots.issue() === 'save' : this.store.saveState() === 'unsaved'));
  protected readonly copy = es.statusBar;
  protected readonly waits = es.waits;

  protected retry(): void {
    void (this.store.roots.active() ? this.store.roots.flush() : this.store.flushPending());
  }
}
