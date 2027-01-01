import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { ViewKind } from '../../../engine/bindings';
import type { ViewName } from '../../../rules/shell/history';
import { VIEW_ICONS, viewRows } from '../../../rules/story/work-views';
import { ShellActions } from '../../../state/shell/shell-actions';
import { WorkViewsStore } from '../../../state/story/work-views.store';
import { CentreStore } from '../../../state/shell/centre.store';
import { PLACE_OF_VIEW, viewOnScreen } from './navigator-places';

/**
 * The line «Vistas» of the Árbol (PropLateral, EstadosVistas): the pages that join branches and roots, folded into one row that
 * says how many there are. Folding it keeps the one on screen in sight, and with none there is no line.
 */
@Component({
  selector: 'vv-navigator-vistas',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    @if (views.shown().length) {
      <button type="button" class="vv-row vv-row-link" data-vistas [attr.aria-expanded]="views.open()" (click)="views.toggle()">
        <ki-icon [name]="views.open() ? 'chevron-down' : 'chevron-right'" aria-hidden="true" /><span>{{ copy.views }}</span>
        <span class="vv-count">{{ views.shown().length }}</span>
      </button>
      @for (kind of rows(); track kind) {
        <div class="entry">
          <button type="button" class="vv-row vv-row-link inside" [attr.data-view]="kind" [attr.aria-current]="current() === kind ? 'page' : null" (click)="view.emit(places[kind])">
            <ki-icon [name]="iconFor(kind)" aria-hidden="true" /><span>{{ views.name(kind) }}</span>
            @if (kind === 'material' && views.materialCount(); as count) {
              <span class="vv-row-meta">{{ count }}</span>
            }
          </button>
          @if (kind === 'material') {
            <button type="button" class="add" [attr.aria-label]="copy.addMaterial" [title]="copy.addMaterial" (click)="addMaterial()">
              <ki-icon name="plus" aria-hidden="true" />
            </button>
          }
        </div>
      }
    }
  `,
  styleUrls: ['./navigator-mode.css', './navigator-vistas.css'],
})
export class NavigatorVistas {
  protected readonly views = inject(WorkViewsStore);
  private readonly centre = inject(CentreStore);
  private readonly shell = inject(ShellActions);
  protected readonly copy = es.navigator;
  protected readonly places = PLACE_OF_VIEW;
  /** The view the author asks the workspace to open in the centre. */
  readonly view = output<ViewName>();
  protected readonly current = computed<ViewKind | null>(() => viewOnScreen(this.centre));
  protected readonly rows = computed(() => viewRows(this.views.shown(), this.views.open(), this.current()));

  /** The material drawn as a shelf under its own name, and as the screen under the name a series gives it. */
  protected iconFor(kind: ViewKind): string {
    return kind === 'material' && this.views.materialName() === es.material.viewName ? 'library' : VIEW_ICONS[kind];
  }

  protected addMaterial(): void {
    this.shell.run('addMaterial');
  }
}
