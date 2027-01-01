import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal } from '@angular/core';
import { KiButton, KiDialog, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { plainName } from '../../../rules/roots/properties';
import { templateCalled } from '../../../rules/roots/templates';
import { type TemplateDialog, TemplatesStore } from '../../../state/roots/templates.store';

type Named = Extract<TemplateDialog, { kind: 'new' | 'rename' }>;

function typed(event: Event): string {
  return (event.target as HTMLElement & { value?: string }).value ?? '';
}

/** «Nueva plantilla» (PlantillaNueva) and «Renombrar»: the name and the group of the sidebar. */
@Component({
  selector: 'vv-template-name-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiInput, KiOption, KiSelect],
  templateUrl: './name-dialog.html',
  styleUrl: './dialog.css',
})
export class NameDialog {
  protected readonly store = inject(TemplatesStore);
  readonly dialog = input.required<Named>();
  protected readonly copy = es.templates;
  private readonly renaming = computed(() => {
    const dialog = this.dialog();
    return dialog.kind === 'rename' ? dialog.template : null;
  });
  protected readonly isNew = computed(() => this.dialog().kind === 'new');
  protected readonly from = linkedSignal(() => {
    const dialog = this.dialog();
    return dialog.kind === 'new' ? dialog.from ?? '' : '';
  });
  protected readonly name = linkedSignal(() => {
    const dialog = this.dialog();
    if (dialog.kind === 'rename') return dialog.template.title;
    const copied = this.store.templates().find((one) => one.id === dialog.from);
    return copied ? `${copied.title} 2` : '';
  });
  protected readonly group = linkedSignal(() => this.renaming()?.group ?? '');
  protected readonly taken = computed(() => {
    const name = this.name().trim();
    if (!name) return null;
    if (plainName(name) === plainName(this.copy.blank)) return { id: null, title: this.copy.blank };
    return templateCalled(this.store.templates(), name, this.renaming()?.id ?? null);
  });
  protected readonly ready = computed(() => this.name().trim() !== '' && !this.taken() && !this.store.busy());
  protected readonly heading = computed(() => {
    const renaming = this.renaming();
    return renaming ? fill(this.copy.renameTitle, { name: renaming.title }) : this.copy.newTitle;
  });
  protected readonly body = computed(() => {
    const renaming = this.renaming();
    if (!renaming) return this.copy.newBody;
    if (renaming.uses === 0) return this.copy.renameNone;
    return renaming.uses === 1 ? this.copy.renameOne : fill(this.copy.renameMany, { count: String(renaming.uses) });
  });

  protected typedName(event: Event): void {
    this.name.set(typed(event));
  }

  protected typedGroup(event: Event): void {
    this.group.set(typed(event));
  }

  protected chose(event: Event): void {
    this.from.set(typed(event));
  }

  protected propertiesOf(name: string): string {
    return fill(this.copy.propertiesOf, { name });
  }

  protected repeated(name: string): string {
    return fill(this.copy.repeated, { name });
  }

  protected openLabel(name: string): string {
    return fill(this.copy.openRepeated, { name });
  }

  protected openTaken(id: string | null): void {
    this.store.ask(null);
    void this.store.open(id);
  }

  protected confirm(): void {
    if (!this.ready()) return;
    const dialog = this.dialog();
    const [name, group] = [this.name().trim(), this.group().trim()];
    if (dialog.kind === 'rename') void this.store.rename(dialog.template.id, name, group);
    else void this.store.create(name, group, this.from() || null, dialog.inEditor);
  }
}
