import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiDialog, KiRadio, KiRadioGroup } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { type TemplateDialog, TemplatesStore } from '../../state/templates.store';

/** «Copiar «Canción» a otro árbol»: a loose copy, with no roots. */
@Component({
  selector: 'vv-template-copy',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiRadio, KiRadioGroup],
  template: `
    <ki-dialog open class="vv-dlg" [heading]="heading()" (ki-close)="store.dialog.set(null)">
      <ki-radio-group [label]="heading()" [value]="chosen()" (change)="pick($event)">
        @for (tree of trees(); track tree.id) {
          <ki-radio [value]="tree.id">{{ tree.title }}</ki-radio>
        }
      </ki-radio-group>
      @if (refused()) {
        <p role="status">{{ repeated() }}</p>
      }
      <div slot="footer" class="vv-dlg-f">
        <ki-button variant="secondary" size="sm" (click)="store.dialog.set(null)">{{ copy.cancel }}</ki-button>
        <ki-button variant="primary" size="sm" [disabled]="!chosen()" (click)="confirm()">{{ copy.confirmCopy }}</ki-button>
      </div>
    </ki-dialog>
  `,
  styleUrl: './dialog.css',
  styles: 'ki-radio-group::part(label) { display: none; }',
})
export class CopyDialog {
  protected readonly store = inject(TemplatesStore);
  readonly dialog = input.required<Extract<TemplateDialog, { kind: 'copy' }>>();
  protected readonly copy = es.templates;
  protected readonly heading = computed(() => fill(this.copy.copyTitle, { name: this.dialog().template.title }));
  protected readonly repeated = computed(() => fill(this.copy.repeated, { name: this.dialog().template.title }));
  protected readonly trees = computed(() => this.store.otherTrees());
  private readonly picked = signal<string | null>(null);
  protected readonly chosen = computed(() => this.picked() ?? this.trees()[0]?.id ?? '');
  protected readonly refused = signal(false);

  protected pick(event: Event): void {
    this.refused.set(false);
    this.picked.set((event.target as HTMLElement & { value?: string }).value ?? null);
  }

  protected async confirm(): Promise<void> {
    this.refused.set(!(await this.store.copyTo(this.dialog().template.id, this.chosen())));
  }
}
