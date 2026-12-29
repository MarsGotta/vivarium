import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { type TemplateDialog, TemplatesStore } from '../../state/templates.store';
import { lowerFirst } from '../../rules/properties';
import { kindMark } from './kind-mark';

type Asked = Extract<TemplateDialog, { kind: 'delete' | 'reset' | 'holds' }>;
type Holds = Extract<TemplateDialog, { kind: 'holds' }>;

/** A line of the window, its count in ink before what it means. */
interface Line {
  readonly strong: string;
  readonly rest: string;
}

function counted(count: number, one: string, many: string): string {
  return count === 1 ? one : fill(many, { count: String(count) });
}

/** The words of «pasa a guardar otra raíz»: how many link by themselves and how many stay as text (E145). */
function holdsLines(asked: Holds): Line[] {
  const { preview, template, holds } = asked;
  const copy = es.templates;
  const written = preview.roots === 1
    ? fill(copy.writtenOne, { template: lowerFirst(template.title) })
    : fill(copy.writtenMany, { count: String(preview.roots), group: lowerFirst(template.group) });
  const lines: Line[] = [{ strong: '', rest: written }];
  if (holds !== 'root') return lines;
  if (preview.linked) lines.push({ strong: counted(preview.linked, copy.linkedOne, copy.linkedMany), rest: copy.linkedWhy });
  if (preview.kept) lines.push({ strong: counted(preview.kept, copy.keptTextOne, copy.keptTextMany), rest: copy.keptTextWhy });
  return lines;
}

/** The questions before deleting a template, putting one back and changing what a property holds (EstadosPlantillas). */
@Component({
  selector: 'vv-template-confirm',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog],
  template: `
    <ki-dialog open class="vv-dlg" [heading]="heading()" (ki-close)="store.dialog.set(null)">
      @for (line of lines(); track $index) {
        <p><b>{{ line.strong }}</b>{{ line.rest }}</p>
      }
      <div slot="footer" class="vv-dlg-f">
        <ki-button variant="secondary" size="sm" autofocus (click)="store.dialog.set(null)">{{ copy.cancel }}</ki-button>
        <ki-button variant="primary" [attr.tone]="dialog().kind === 'delete' ? 'danger' : null" size="sm" [disabled]="store.busy()" (click)="confirm()">{{ label() }}</ki-button>
      </div>
    </ki-dialog>
  `,
  styleUrl: './dialog.css',
  styles: 'b { color: var(--vv-ink); }',
})
export class ConfirmDialog {
  protected readonly store = inject(TemplatesStore);
  readonly dialog = input.required<Asked>();
  protected readonly copy = es.templates;
  protected readonly heading = computed(() => {
    const dialog = this.dialog();
    if (dialog.kind === 'delete') return fill(this.copy.deleteTitle, { name: dialog.template.title });
    if (dialog.kind === 'reset') return fill(this.copy.resetTitle, { species: this.store.species() });
    return fill(this.copy.holdsTitle, { property: dialog.property, kind: lowerFirst(kindMark(dialog.holds).label) });
  });
  protected readonly lines = computed<Line[]>(() => {
    const dialog = this.dialog();
    if (dialog.kind === 'holds') return holdsLines(dialog);
    const rest = dialog.kind === 'reset' ? this.copy.resetBody : counted(dialog.template.uses, this.copy.deleteOne, this.copy.deleteMany);
    return [{ strong: '', rest }];
  });
  protected readonly label = computed(() => {
    const kind = this.dialog().kind;
    if (kind === 'delete') return this.copy.confirmDelete;
    return kind === 'reset' ? this.copy.confirmReset : this.copy.confirmHolds;
  });

  protected confirm(): void {
    const dialog = this.dialog();
    if (dialog.kind === 'delete') void this.store.remove(dialog.template);
    else if (dialog.kind === 'reset') void this.store.reset(dialog.template);
    else void this.store.setHolds(dialog.template.id, dialog.property, dialog.holds);
  }
}
