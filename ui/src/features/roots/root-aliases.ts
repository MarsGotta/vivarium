import { ChangeDetectionStrategy, Component, computed, ElementRef, effect, inject, signal, viewChild } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { RootStore } from '../../state/root.store';

/** The other names of a root, as chips beside its title (PropPersonaje): «También: Nora, Vance, + Alias»; «También» only before names. */
@Component({
  selector: 'vv-root-aliases',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    @if (roots.displayedAliases().length) {
      <span class="vv-meta">{{ copy.also }}</span>
    }
    @for (alias of roots.displayedAliases(); track alias) {
      <span class="vv-chip alias-chip">{{ alias }}</span>
    }
    @if (uncounted()) {
      <span class="vv-meta quiet">{{ copy.uncounted }}</span>
    }
    @if (open()) {
      <form (submit)="add($event, input.value)">
        <input #input [attr.aria-label]="copy.alias" [placeholder]="copy.alias" [readOnly]="roots.busy()"
          (keydown.escape)="close()" spellcheck="false" autocorrect="off" autocapitalize="off" required />
      </form>
    } @else if (roots.view()?.aliasEditable) {
      <button type="button" class="vv-chip add" [attr.aria-label]="copy.addAlias" [disabled]="roots.busy()" (click)="open.set(true)">
        <ki-icon name="plus" />{{ copy.aliasChip }}
      </button>
    }
  `,
  styles: `
    :host { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; justify-content: flex-end; }
    .quiet { flex-basis: 100%; text-align: right; }
    .add { background: transparent; color: var(--vv-moss); border: 0; cursor: pointer; }
    .add:disabled { opacity: 0.5; }
    input { border: 0; border-bottom: 1px solid var(--vv-moss); background: transparent; font: inherit; font-size: 12px; color: inherit; width: 120px; padding: 2px 0; }
    input:focus-visible { outline: none; }
  `,
})
export class RootAliases {
  protected readonly roots = inject(RootStore);
  protected readonly copy = es.roots;
  protected readonly open = signal(false);
  /** Whether an alias of this root is a family name that counts no mentions until she decides in Salud (U2). */
  protected readonly uncounted = computed(() => {
    const id = this.roots.view()?.summary.id;
    const found = (this.roots.catalogue.hasValue() ? this.roots.catalogue.value().roots : []).find((root) => root.id === id);
    return (found?.uncountedAliases ?? []).length > 0;
  });
  private readonly input = viewChild<ElementRef<HTMLInputElement>>('input');

  constructor() {
    effect(() => this.input()?.nativeElement.focus());
    effect(() => {
      const loaded = this.roots.loaded();
      this.open.set(loaded !== null && this.roots.aliasRequest() !== null);
    });
  }

  protected add(event: Event, alias: string): void {
    event.preventDefault();
    this.roots.addAlias(alias);
    this.close();
  }

  protected close(): void {
    this.roots.aliasRequest.set(null);
    this.open.set(false);
  }
}
