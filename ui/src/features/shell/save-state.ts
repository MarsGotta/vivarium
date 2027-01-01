import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon, KiSpinner } from '@kimen/angular';
import { es } from '../../copy/es';
import { WAIT } from '../../rules/waits';
import { noticed } from '../../shared/noticed';
import { RootStore } from '../../state/roots/root.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';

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
  private readonly session = inject(EditorSessionStore);
  private readonly roots = inject(RootStore);
  private readonly saving = computed(() => (this.roots.active() ? this.roots.saving() : this.session.saving()));
  protected readonly slow = noticed(() => this.saving(), WAIT.saving);
  protected readonly failed = computed(() => (this.roots.active() ? this.roots.issue() === 'save' : this.session.saveState() === 'unsaved'));
  protected readonly copy = es.statusBar;
  protected readonly waits = es.waits;

  protected retry(): void {
    void (this.roots.active() ? this.roots.flush() : this.session.flushPending());
  }
}
