import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { KiIcon, KiInput } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { plainName } from '../../../rules/roots/properties';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { focusInside } from './focus';

/** «Elegir otra raíz»: a search box with the roots that can be chosen, and one to make when it is not there. */
@Component({
  selector: 'vv-root-pick',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiInput],
  template: `
    <ki-input #search size="sm" [label]="copy.linkOther" [labelHidden]="true" [placeholder]="copy.linkOther" (input)="typed($event)" (keydown.escape)="stop($event)">
      <ki-icon slot="start" name="search" />
    </ki-input>
    <div class="options">
      @for (root of found(); track root.id) {
        <button type="button" class="vv-ar-i" (click)="chosen.emit(root.id)"><ki-icon [name]="root.icon" />{{ root.name }}<small>{{ root.type }}</small></button>
      }
      @if (creatable() && query().trim() && !exact()) {
        <button type="button" class="vv-ar-i" (click)="make.emit(query().trim())"><ki-icon name="plus" />{{ createLabel() }}</button>
      }
    </div>
  `,
  styles: `
    :host { display: block; align-self: stretch; }
    .options { display: flex; flex-direction: column; max-height: 220px; overflow: auto; }
    .options button { width: 100%; cursor: pointer; }
  `,
})
export class RootPick {
  /** The templates whose roots come first. */
  readonly accepts = input<readonly string[]>([]);
  /** The roots that are chosen already. */
  readonly taken = input<readonly (string | null)[]>([]);
  readonly creatable = input(false);
  readonly chosen = output<string>();
  readonly make = output<string>();
  readonly closed = output<void>();
  private readonly page = inject(RootPageStore);
  private readonly rootList = inject(RootCatalogueStore);
  protected readonly copy = es.rootPage.properties;
  protected readonly query = signal('');
  private readonly search = viewChild('search', { read: ElementRef<HTMLElement> });
  private readonly kinds = computed(() => (this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value().types : []));
  protected readonly found = computed(() => {
    const taken = new Set(this.taken());
    const wanted = plainName(this.query());
    return this.page.catalogue()
      .filter((root) => root.id !== this.page.rootId() && !taken.has(root.id) && !root.deprecated && plainName(root.name).includes(wanted))
      .map((root) => this.option(root.id, root.name, root.typeId))
      .sort((left, right) => left.rank - right.rank)
      .slice(0, 8);
  });
  protected readonly exact = computed(() => this.found().some((root) => plainName(root.name) === plainName(this.query())));

  constructor() {
    afterNextRender(() => focusInside(() => this.search()?.nativeElement, 'input'), { injector: inject(Injector) });
  }

  private option(id: string, name: string, typeId: string): { id: string; name: string; rank: number; type: string; icon: string } {
    const kind = this.kinds().find((one) => one.id === typeId);
    return { id, name, rank: this.accepts().includes(typeId) ? 0 : 1, type: kind?.label ?? typeId, icon: kind?.icon ?? 'file-text' };
  }

  protected typed(event: Event): void {
    this.query.set((event.target as HTMLElement & { value?: string }).value ?? '');
  }

  protected stop(event: Event): void {
    event.stopPropagation();
    this.closed.emit();
  }

  protected createLabel(): string {
    return fill(this.copy.createRoot, { name: this.query().trim() });
  }
}
