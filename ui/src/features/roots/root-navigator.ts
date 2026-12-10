import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, output, signal } from '@angular/core';
import { KiIcon, KiIconButton, KiInput, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import type { RootType } from '../../engine/bindings';
import { rootGroups } from '../../rules/roots';
import { RootStore } from '../../state/root.store';

@Component({
  selector: 'vv-root-navigator',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiInput, KiTooltip],
  templateUrl: './root-navigator.html',
  styleUrl: './root-navigator.css',
  host: {
    '(document:pointerdown)': 'closeOutside($event)',
    '(document:keydown.escape)': 'closeMenu(true)',
  },
})
export class RootNavigator {
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  protected readonly roots = inject(RootStore);
  protected readonly copy = es.roots;
  protected readonly query = signal('');
  protected readonly menu = signal(false);
  protected readonly catalogue = computed(() => this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : undefined);
  protected readonly groups = computed(() => rootGroups(this.catalogue(), this.query(), this.copy.other));

  readonly selected = output<string>();
  readonly template = output<RootType>();

  protected search(event: Event): void {
    if (event.target instanceof HTMLElement && 'value' in event.target && typeof event.target.value === 'string') {
      this.query.set(event.target.value);
    }
  }

  protected toggleMenu(): void {
    if (this.menu()) {
      this.closeMenu();
    } else {
      this.menu.set(true);
      afterNextRender(() => this.element.nativeElement.querySelector<HTMLElement>('.vv-mi')?.focus(), { injector: this.injector });
    }
  }

  protected choose(kind: RootType): void {
    this.closeMenu();
    this.template.emit(kind);
  }

  protected closeMenu(restoreFocus = false): void {
    if (!this.menu()) return;
    this.menu.set(false);
    if (restoreFocus) this.element.nativeElement.querySelector<HTMLElement>('.root-add')?.focus();
  }

  protected closeOutside(event: Event): void {
    const target = event.target;
    if (target instanceof Node && !this.element.nativeElement.querySelector('.root-nav-head')?.contains(target)) this.closeMenu();
  }

  protected move(event: KeyboardEvent, selector: string): void {
    if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
    const items = [...this.element.nativeElement.querySelectorAll<HTMLElement>(selector)];
    const at = items.findIndex((item) => item === event.target);
    if (at < 0) return;
    event.preventDefault();
    items[at + (event.key === 'ArrowUp' ? -1 : 1)]?.focus();
  }
}
