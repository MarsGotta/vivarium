import { ChangeDetectionStrategy, Component, ElementRef, computed, inject } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { TemplatePropertyView, TemplateView } from '../../../engine/bindings';
import { TemplatesStore } from '../../../state/roots/templates.store';
import { BLANK } from '../../../rules/roots/templates';
import { kindMark } from './kind-mark';

interface Row {
  readonly id: string;
  readonly title: string;
  readonly group: string;
  readonly icon: string;
  readonly uses: number | null;
  readonly lead: string;
  readonly template: TemplateView | null;
}

function countWords(count: number): string {
  if (count === 0) return es.templates.noRoots;
  return count === 1 ? es.templates.oneRoot : fill(es.templates.manyRoots, { count: String(count) });
}

function row(template: TemplateView): Row {
  const lead = template.properties.map((one) => one.name).join(' · ') || es.templates.noProperties;
  return { id: template.id, title: template.title, group: template.group, icon: template.icon || 'file', uses: template.uses, lead, template };
}

/** The templates of the work, with what the chosen one proposes on the right (Plantillas). */
@Component({
  selector: 'vv-template-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './template-list.html',
  styleUrls: ['./template-list.css', './aside.css'],
  host: { '(keydown)': 'keys($event)' },
})
export class TemplateList {
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly store = inject(TemplatesStore);
  protected readonly copy = es.templates;
  protected readonly blank: Row = {
    id: BLANK, title: es.templates.blank, group: es.templates.without, icon: 'file', uses: null, lead: es.templates.blankLead, template: null,
  };
  protected readonly shipped = computed(() => this.store.shipped().map(row));
  protected readonly own = computed(() => this.store.own().map(row));
  /** The row whose detail stands on the right; none once she closes it. */
  protected readonly detail = computed(() => {
    const id = this.store.listed();
    return [...this.shipped(), ...this.own(), this.blank].find((one) => one.id === id) ?? null;
  });
  protected readonly ofSpecies = computed(() => fill(this.copy.ofSpecies, { species: this.store.species() }));
  protected readonly shown = computed(() => this.detail()?.template?.properties.filter((one) => one.shownAtCreation) ?? []);
  protected readonly offered = computed(() => this.detail()?.template?.properties.filter((one) => !one.shownAtCreation) ?? []);
  protected readonly counted = countWords;
  protected readonly mark = (property: TemplatePropertyView): { label: string; icon: string } => kindMark(property.holds);

  protected meta(one: Row): string {
    if (!one.template) return this.copy.blankMeta;
    if (!one.uses) return fill(this.copy.inSidebarLater, { group: one.group });
    return fill(this.copy.inSidebar, { group: one.group, count: countWords(one.uses) });
  }

  protected create(): void {
    this.store.ask({ kind: 'new', from: null, inEditor: false });
  }

  protected duplicate(from: string): void {
    this.store.ask({ kind: 'new', from, inEditor: false });
  }

  /** ↑↓ from one row to the next, esc closes the detail and ⌘↵ opens the template. */
  protected keys(event: KeyboardEvent): void {
    if (event.key === 'Escape') this.store.choose('');
    else if (event.key === 'Enter' && event.metaKey) this.openChosen(event);
    else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') this.walk(event);
  }

  private openChosen(event: Event): void {
    const chosen = this.detail()?.template;
    if (!chosen) return;
    event.preventDefault();
    void this.store.open(chosen.id);
  }

  private walk(event: KeyboardEvent): void {
    const rows = [...this.element.nativeElement.querySelectorAll<HTMLElement>('.pt-r')];
    const at = rows.indexOf(event.target as HTMLElement);
    const next = rows[at + (event.key === 'ArrowUp' ? -1 : 1)];
    if (at < 0 || !next) return;
    event.preventDefault();
    next.focus();
  }
}
