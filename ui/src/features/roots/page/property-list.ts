import { ChangeDetectionStrategy, Component, ElementRef, booleanAttribute, computed, inject, input, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { joinedBy, kindOf, resolvePath, sameName } from '../../../rules/roots/properties';
import { RootPageStore, type RootRow } from '../../../state/roots/root-page.store';
import { RootStore } from '../../../state/roots/root.store';
import { TemplateActions } from '../../../state/roots/template-actions';
import { WorkStore } from '../../../state/writing/work.store';
import { RootKept } from '../root-kept';
import { RootProposals } from '../root-proposals';
import { AddProperty } from './add-property';
import { PropertyValue } from './property-value';

/** The properties that have something to show, then «Añadir una propiedad» (P6). The keyboard is EstadosPlantillas' last box. */
@Component({
  selector: 'vv-property-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [AddProperty, KiIcon, PropertyValue, RootKept, RootProposals],
  templateUrl: './property-list.html',
  styleUrl: './property-list.css',
  host: { '(keydown)': 'keys($event)', '(click)': 'clicked($event)' },
})
export class PropertyList {
  protected readonly page = inject(RootPageStore);
  private readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly actions = inject(TemplateActions);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly copy = es.rootPage.properties;
  protected readonly adding = signal(false);
  protected readonly loading = computed(() => this.page.data() === null && !this.roots.draft());
  protected readonly rootId = this.page.rootId;
  /** A relationship draws its texts per root in two columns, and who it joins in its head. */
  readonly relation = input(false, { transform: booleanAttribute });
  protected readonly rows = computed(() => {
    if (!this.relation()) return this.page.rows();
    const joined = joinedBy(this.page.data()?.properties ?? [])?.name ?? '';
    return this.page.rows().filter((row) => kindOf(row.property.holds) !== 'text-per-root' && !sameName(row.property.name, joined));
  });

  /** The kit's field whose proposals belong under a property, when one does. */
  protected fieldOf(name: string): string | null {
    const found = this.roots.view()?.fields.find((row) => sameName(row.field.property ?? row.field.label, name));
    return found?.field.key ?? null;
  }

  protected pending(name: string): string | undefined {
    const key = this.fieldOf(name);
    return key === null ? undefined : this.roots.pendingField(key);
  }

  /** A click anywhere on a row opens its detail; what the row links or decides keeps its own click. */
  protected clicked(event: Event): void {
    const target = event.target as HTMLElement;
    const own = target.closest('a, textarea, vv-root-proposals, vv-root-kept, button:not(.name)');
    const name = own ? null : target.closest('[data-row]')?.getAttribute('data-row');
    if (!name) return;
    this.adding.set(false);
    this.page.select(name);
  }

  protected selected(row: RootRow): boolean {
    const name = this.page.selected();
    return name !== null && sameName(name, row.property.name);
  }

  private move(event: KeyboardEvent, step: number): void {
    const buttons = [...this.host.nativeElement.querySelectorAll<HTMLButtonElement>('button.name')];
    const at = buttons.indexOf(event.target as HTMLButtonElement);
    if (at < 0) return;
    event.preventDefault();
    buttons[Math.min(buttons.length - 1, Math.max(0, at + step))]?.focus();
  }

  /** ⌘↵ opens what the focused property links: its root, or else the template. */
  private follow(event: KeyboardEvent): void {
    const name = (event.target as HTMLElement).textContent?.trim() ?? '';
    const row = this.page.rows().find((one) => one.property.name === name);
    const written = row?.property.values.at(-1)?.words[0] ?? '';
    const linked = this.page.catalogue().find((root) => root.id === resolvePath(this.page.rootId(), written));
    if (linked) void this.work.openMentionRoot(linked.id);
    else this.actions.edit()?.(this.page.template()?.id ?? '');
    event.preventDefault();
  }

  protected keys(event: KeyboardEvent): void {
    if (event.key === 'ArrowDown') this.move(event, 1);
    else if (event.key === 'ArrowUp') this.move(event, -1);
    else if (event.key === 'Enter' && event.metaKey) this.follow(event);
    else if (event.key === 'Escape' && !this.adding()) this.page.select(null);
  }
}
