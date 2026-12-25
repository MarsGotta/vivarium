import { ChangeDetectionStrategy, Component, ElementRef, inject, input, output, viewChild } from '@angular/core';
import { KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { TreesStore } from '../../state/trees.store';

let made = 0;

/** «Más acciones» of a tree. The same menu comes out with a right click on the card (EstadosArbol). */
@Component({
  selector: 'vv-tree-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem],
  template: `
    <ki-icon-button #more [attr.id]="anchor" variant="quaternary" size="xs" [label]="copy.more"><ki-icon name="ellipsis" /></ki-icon-button>
    <ki-menu #menu [anchor]="anchor" placement="bottom-end" [label]="copy.more" (ki-select)="chose($event)">
      <ki-menu-item value="open" shortcut="↵">{{ copy.openTree }}</ki-menu-item>
      <ki-menu-item value="rename">{{ copy.rename }}</ki-menu-item>
      <ki-menu-item value="reveal">{{ copy.reveal }}</ki-menu-item>
      <ki-divider />
      <ki-menu-item value="archive">{{ copy.archive }}</ki-menu-item>
      <ki-menu-item value="remove" tone="danger">{{ copy.remove }}</ki-menu-item>
    </ki-menu>
  `,
  styles: ':host { display: inline-flex; }',
})
export class TreeMenu {
  readonly work = input.required<WorkSummary>();
  readonly opened = output();
  private readonly trees = inject(TreesStore);
  private readonly menu = viewChild.required<string, ElementRef<HTMLKiMenuElement>>('menu', { read: ElementRef });
  private readonly more = viewChild.required<string, ElementRef<HTMLElement>>('more', { read: ElementRef });
  protected readonly copy = es.library;
  protected readonly anchor = `tree-more-${String((made += 1))}`;

  /** The card was right-clicked. The menu opens as its button does, with the keys on its first action. */
  show(event: Event): void {
    event.preventDefault();
    if (!this.menu().nativeElement.open) this.more().nativeElement.click();
  }

  /** The same, from the keyboard. */
  key(event: KeyboardEvent): void {
    if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) this.show(event);
  }

  protected chose(event: CustomEvent<{ value: string }>): void {
    const act: Record<string, () => void> = {
      open: () => this.opened.emit(),
      rename: () => this.trees.renaming.set(this.work().id),
      reveal: () => this.trees.reveal(this.work()),
      archive: () => void this.trees.archive(this.work()),
      remove: () => this.trees.ask(this.work()),
    };
    act[event.detail.value]?.();
  }
}
