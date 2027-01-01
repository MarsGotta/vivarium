import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, output, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiInput } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { KINDS, type Kind, plainName } from '../../../rules/roots/properties';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { RootStore } from '../../../state/roots/root.store';
import { HoldsChips } from '../templates';
import { propertyName } from '../../../rules/roots/root-page';
import { AddWhere, type Where } from './add-where';
import { focusInside } from './focus';

interface Offer {
  readonly name: string;
  readonly holds: string;
  readonly kind: { readonly label: string; readonly icon: string };
}

function offer(name: string, holds: string): Offer {
  const kinds = es.rootPage.kinds;
  return { name, holds, kind: (KINDS as readonly string[]).includes(holds) ? kinds[holds as Kind] : kinds.text };
}

/** «Añadir una propiedad»: what the template still offers, what other roots use, or a new one (E135, E136). */
@Component({
  selector: 'vv-add-property',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [HoldsChips, KiButton, KiIcon, KiIconButton, KiInput, AddWhere],
  templateUrl: './add-property.html',
  styleUrl: './add-property.css',
})
export class AddProperty {
  private readonly page = inject(RootPageStore);
  private readonly roots = inject(RootStore);
  private readonly injector = inject(Injector);
  readonly closed = output<void>();
  protected readonly copy = es.rootPage.properties;
  protected readonly creating = signal(false);
  protected readonly query = signal('');
  protected readonly holds = signal<Kind>('text');
  protected readonly where = signal<Where>('here');
  private readonly first = viewChild('search', { read: ElementRef<HTMLElement> });
  private readonly matches = (name: string): boolean => plainName(name).includes(plainName(this.query()));
  protected readonly fromTemplate = computed(() => this.page.missing().filter((one) => this.matches(one.name)).map((one) => offer(one.name, one.holds)));
  protected readonly fromOthers = computed(() => this.page.others().filter((one) => this.matches(one.name)).map((one) => offer(one.name, one.holds)));
  protected readonly templateName = computed(() => this.page.template()?.title ?? '');
  protected readonly createLabel = computed(() => {
    const name = this.query().trim();
    return name ? fill(this.copy.create, { name }) : this.copy.createNew;
  });
  /** A name the root already has, however it is capitalized or accented: it offers to go to it. */
  protected readonly taken = computed(() => this.page.rows().find((row) => plainName(row.property.name) === plainName(this.query()))?.property.name ?? null);

  constructor() {
    void this.page.loadOthers();
    afterNextRender(() => this.focusFirst(), { injector: this.injector });
  }

  private focusFirst(): void {
    focusInside(() => this.first()?.nativeElement, 'input');
  }

  protected typed(event: Event): void {
    this.query.set((event.target as HTMLElement & { value?: string }).value ?? '');
  }

  protected fromTemplateLabel(): string {
    return fill(this.copy.fromTemplate, { template: this.templateName() });
  }

  protected takenLine(name: string): string {
    return fill(this.copy.repeated, { name: this.page.shortName(), property: name });
  }

  protected goLabel(name: string): string {
    return fill(this.copy.goTo, { property: name });
  }

  /** What went to the template has already been said, with its own «Deshacer». */
  protected async take(name: string, holds: string, said = false): Promise<void> {
    this.closed.emit();
    await this.page.add(name, holds);
    if (!said) this.page.tell(fill(this.copy.added, { property: name, name: this.page.shortName() }));
  }

  protected newOne(): void {
    this.creating.set(true);
    afterNextRender(() => this.focusFirst(), { injector: this.injector });
  }

  protected pick(kind: Kind): void {
    this.holds.set(kind);
  }

  protected async create(): Promise<void> {
    const name = this.query().trim();
    if (!name || this.taken() || this.roots.busy()) return;
    const named = propertyName(name);
    const forAll = this.where() === 'template';
    if (forAll && !(await this.page.addToTemplate(named, this.holds()))) return;
    await this.take(named, this.holds(), forAll);
  }

  protected go(name: string): void {
    this.closed.emit();
    this.page.select(name);
  }
}
