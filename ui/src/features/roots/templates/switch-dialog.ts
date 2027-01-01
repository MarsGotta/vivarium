import { ChangeDetectionStrategy, Component, computed, inject, input, resource, signal } from '@angular/core';
import { KiButton, KiDialog, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { RootStore } from '../../../state/roots/root.store';
import { TemplatesStore } from '../../../state/roots/templates.store';

/** «Cambiar de plantilla»: before anything changes, what the root gains and what it keeps (E143). */
@Component({
  selector: 'vv-template-switch',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiIcon],
  template: `
    <ki-dialog open class="vv-dlg" [heading]="copy.switchTitle" (ki-close)="store.ask(null)">
      <p>{{ copy.switchBody }}</p>
      <div class="chips" role="group" [attr.aria-label]="copy.switchTitle">
        @for (one of store.templates(); track one.id) {
          <button type="button" class="vv-chip" [attr.aria-pressed]="chosen() === one.id" (click)="chosen.set(one.id)"><ki-icon [name]="one.icon || 'file'" />{{ one.title }}</button>
        }
      </div>
      @if (gains(); as words) {
        <p class="line"><b>{{ copy.gains }}</b> {{ words }}</p>
      }
      @if (keeps(); as words) {
        <p class="line"><b>{{ copy.keeps }}</b> {{ words }}</p>
      }
      <div slot="footer" class="vv-dlg-f">
        <ki-button variant="secondary" size="sm" (click)="store.ask(null)">{{ copy.cancel }}</ki-button>
        <ki-button variant="primary" size="sm" [disabled]="!changes() || store.busy()" (click)="confirm()">{{ copy.confirmSwitch }}</ki-button>
      </div>
    </ki-dialog>
  `,
  styleUrl: './dialog.css',
  styles: `
    .chips { display: flex; flex-wrap: wrap; gap: 6px; margin: 12px 0; }
    .line { font-size: 12px; line-height: 18px; }
    b { color: var(--vv-ink); }
  `,
})
export class SwitchDialog {
  protected readonly store = inject(TemplatesStore);
  private readonly roots = inject(RootStore);
  readonly rootId = input.required<string>();
  protected readonly copy = es.templates;
  /** The template the root has now, which stands among the rest and changes nothing. */
  private readonly current = computed(() => this.roots.view()?.summary.typeId);
  protected readonly chosen = signal<string | null>(null);
  protected readonly changes = computed(() => this.chosen() !== null && this.chosen() !== this.current());
  private readonly preview = resource({
    params: () => {
      const id = this.chosen();
      return id && id !== this.current() ? { root: this.rootId(), id } : undefined;
    },
    loader: ({ params }) => this.store.previewSwitch(params.root, params.id),
  });
  private readonly told = computed(() => (this.preview.hasValue() ? this.preview.value() : null));
  protected readonly gains = computed(() => this.told()?.gains.join(' · ') || null);
  protected readonly keeps = computed(() => this.told()?.keeps.join(' · ') || null);

  protected confirm(): void {
    const id = this.chosen();
    if (id) void this.store.switchRoot(this.rootId(), id);
  }
}
