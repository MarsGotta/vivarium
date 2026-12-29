import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TemplateView } from '../../engine/bindings';
import { TemplatesStore } from '../../state/templates.store';
import { PropertyDetail } from './property-detail';
import { PropertyRows } from './property-rows';

/** The editor of one template (PlantillaEditar): what every root carries above, its two groups below. */
@Component({
  selector: 'vv-template-editor',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem, PropertyDetail, PropertyRows],
  templateUrl: './template-editor.html',
  styleUrl: './template-editor.css',
  host: { '(document:keydown)': 'keys($event)' },
})
export class TemplateEditor {
  protected readonly store = inject(TemplatesStore);
  protected readonly copy = es.templates;
  protected readonly baseIcons = ['text-cursor-input', 'minus', 'circle-dot', 'link-2', 'quote', 'pilcrow'];
  protected readonly template = computed(() => this.store.edited() as TemplateView);
  protected readonly eyebrow = computed(() => {
    const uses = this.template().uses;
    if (!uses) return this.copy.usedByNone;
    return uses === 1 ? this.copy.usedByOne : fill(this.copy.usedBy, { count: String(uses) });
  });
  protected readonly resetLabel = computed(() => fill(this.copy.reset, { species: this.store.species() }));
  /** «Volver a la de…» is only for one the species proposes and she changed. */
  protected readonly resets = computed(() => this.template().shipped && this.template().changed);

  protected chose(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    const template = this.template();
    if (value === 'rename') this.store.dialog.set({ kind: 'rename', template });
    else if (value === 'duplicate') this.store.dialog.set({ kind: 'new', from: template.id, inEditor: true });
    else if (value === 'copy') this.store.dialog.set({ kind: 'copy', template });
    else if (value === 'reset') this.store.dialog.set({ kind: 'reset', template });
    else this.store.askRemoval(template);
  }

  protected add(): void {
    void this.store.addProperty(this.template());
  }

  /** esc closes the detail, ⌘↵ opens the template the property takes and ⌘Z takes back the last change. */
  protected keys(event: KeyboardEvent): void {
    if (this.store.dialog() || event.defaultPrevented) return;
    if (event.key === 'Escape') this.store.property.set(null);
    else if (event.metaKey && event.key === 'Enter') this.openTaken();
    else if (event.metaKey && !event.shiftKey && event.key.toLowerCase() === 'z' && !writing(event)) {
      event.preventDefault();
      void this.store.undo();
    }
  }

  private openTaken(): void {
    const accepts = this.store.detail()?.accepts ?? [];
    const taken = this.store.templates().find((one) => one.id === accepts[0]);
    if (accepts.length === 1 && taken) void this.store.open(taken.id);
  }
}

/** Whether the key was pressed in a field, whose own ⌘Z takes back what was typed. */
function writing(event: Event): boolean {
  return event.composedPath().some((one) => one instanceof HTMLInputElement || one instanceof HTMLTextAreaElement);
}
