import { ChangeDetectionStrategy, Component, inject, input, output } from '@angular/core';
import { KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { bookCopy } from '../../copy/book';
import { es } from '../../copy/es';
import { ShellActions } from '../../state/shell/shell-actions';

/**
 * The «⋯» of a place that is not a part (a document, a root, a view, the Cuaderno, the author's pages): every bar ends with
 * it and the panel's toggle (PropBarra). It holds actions only; here, adding material, showing the file of what is open and,
 * for a chapter or an episode, its header image.
 */
@Component({
  selector: 'vv-place-more',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiMenu, KiMenuItem],
  template: `
    <ki-icon-button id="place-more" variant="quaternary" size="sm" [label]="copy.placeMore">
      <ki-icon name="ellipsis" />
    </ki-icon-button>
    <ki-menu anchor="place-more" placement="bottom-end" [label]="copy.placeMore" (ki-select)="selected($event)">
      @if (cover(); as label) {
        <ki-menu-item value="cover">{{ label }}</ki-menu-item>
      }
      @if (shell.can('addMaterial')) {
        <ki-menu-item value="addMaterial">{{ addMaterial }}</ki-menu-item>
      }
      @if (shell.can('treeSettings')) {
        <ki-menu-item value="treeSettings">{{ settings }}</ki-menu-item>
      }
      @if (shell.can('publishWork')) {
        <ki-menu-item value="publishWork">{{ publishWork }}</ki-menu-item>
      }
      <ki-menu-item value="reveal">{{ copy.reveal }}</ki-menu-item>
    </ki-menu>
  `,
  styles: ':host { position: relative; flex: none; display: flex; margin-left: 2px; } ki-icon-button:has(+ ki-menu[open])::part(button) { background: var(--vv-sunk-2); }',
})
export class PlaceMore {
  /** What offers to add or change the header image of the chapter or episode shown; none for any other place. */
  readonly cover = input<string | null>(null);
  readonly coverChosen = output<void>();
  protected readonly copy = es.cycle;
  protected readonly addMaterial = es.navigator.addMaterial;
  protected readonly settings = es.treeSettings.menu;
  protected readonly publishWork = bookCopy.menu;
  protected readonly shell = inject(ShellActions);

  protected selected(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'cover') this.coverChosen.emit();
    else if (value === 'addMaterial' || value === 'treeSettings' || value === 'publishWork') this.shell.run(value);
    else this.shell.run('revealPlace');
  }
}
