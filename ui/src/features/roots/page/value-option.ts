import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { TemplatePropertyView } from '../../../engine/bindings';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { RootStore } from '../../../state/roots/root.store';
import { TemplateActions } from '../../../state/roots/template-actions';
import { ValueText } from './value-text';

const EDIT = '\u0000edit';
let menus = 0;

/**
 * One of the options a property lists, and «Editar las opciones…»: those of a template are edited in the template, those of one
 * root right here, one per line. What the file says outside them stays listed.
 */
@Component({
  selector: 'vv-value-option',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiMenu, KiMenuItem, ValueText],
  template: `
    <ki-button [id]="anchor" variant="secondary" size="xs" [attr.aria-label]="label() + ': ' + said()">{{ said() || label() }}<ki-icon slot="end" name="chevron-down" /></ki-button>
    <ki-menu [anchor]="anchor" [label]="label()" (ki-select)="chose($event)">
      @for (one of listed(); track one) {
        <ki-menu-item [value]="one">{{ one }}</ki-menu-item>
      }
      @if (!template() || actions.edit()) {
        <ki-divider />
        <ki-menu-item [value]="edit">{{ copy.editOptions }}</ki-menu-item>
      }
    </ki-menu>
    @if (editing()) {
      <vv-value-text [label]="copy.options" [words]="options().join('\n')" [autofocus]="true" [linkable]="false" (typed)="write($event)" />
    }
  `,
  styles: `
    :host { display: flex; flex-direction: column; align-items: flex-start; gap: 8px; --ki-button-xs-radius: 999px; --ki-button-font-weight: 400; }
    vv-value-text { align-self: stretch; }
  `,
})
export class ValueOption {
  readonly label = input.required<string>();
  readonly words = input.required<readonly string[]>();
  readonly options = input.required<readonly string[]>();
  readonly template = input<TemplatePropertyView | null>(null);
  readonly changed = output<string[]>();
  protected readonly actions = inject(TemplateActions);
  private readonly page = inject(RootPageStore);
  private readonly roots = inject(RootStore);
  protected readonly copy = es.rootPage.properties;
  protected readonly anchor = `vv-option-${(menus += 1)}`;
  protected readonly edit = EDIT;
  protected readonly editing = signal(false);
  protected readonly said = computed(() => this.words()[0] ?? '');
  protected readonly listed = computed(() => {
    const said = this.said();
    return !said || this.options().includes(said) ? this.options() : [said, ...this.options()];
  });

  protected chose(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    if (value !== EDIT) {
      if (value !== this.said()) this.changed.emit([value]);
    } else if (this.template()) {
      this.actions.edit()?.(this.page.template()?.id ?? '');
    } else {
      this.editing.set(true);
    }
  }

  /** The lines as she writes them: the engine leaves the empty ones out. */
  protected write(text: string): void {
    void this.roots.change({ kind: 'options', name: this.label(), options: text.split('\n') });
  }
}
