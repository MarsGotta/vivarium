// The four forms a view of the roots takes (P20). Each draws the same roots: hover explains one, a click shows it beside the
// view, and a double click or ⌘↵ goes to its page.
import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiBoard, KiBoardCard, KiBoardColumn, KiCalendar, KiCalendarEvent, KiCard, KiTable } from '@kimen/angular';
import type { RootLine } from '../../../rules/roots/roots-view';
import { Opens } from '../../../shared/opens';
import { Tip } from '../../../shared/tip';
import { RootsViewStore } from '../../../state/roots/roots-view.store';

export interface Column {
  readonly id: string;
  readonly label: string;
  readonly lines: readonly RootLine[];
}

export interface Revision {
  readonly line: RootLine;
  readonly value: string;
}

const tipOf = (line: RootLine): { title: string; body: string; foot: string } => ({ title: line.name, body: line.value, foot: line.state });

@Component({
  selector: 'vv-roots-table',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiTable, Opens, Tip],
  template: `
    <ki-table density="compact">
      <table>
        <caption class="hidden">{{ label() }}</caption>
        <tbody>
          @for (line of lines(); track line.id) {
            <tr [attr.data-key]="line.id">
              <th scope="row"><button type="button" class="name" [vvTip]="tip(line)" (click)="chosen.emit(line.id)" (opens)="opened.emit(line.id)">{{ line.name }}</button></th>
              <td>
                @if (line.editable && !locked()) {
                  <input class="value" type="text" [value]="line.value" [attr.aria-label]="line.label + ', ' + line.name" (keydown)="keyed(line, $event)" (change)="revise(line, $event)" />
                } @else {
                  <span class="value">{{ line.value }}</span>
                }
              </td>
              <td data-meta class="state">{{ line.state }}</td>
            </tr>
          }
        </tbody>
      </table>
    </ki-table>
  `,
  styleUrl: './roots-table.css',
})
export class RootsTable {
  readonly lines = input.required<readonly RootLine[]>();
  readonly label = input.required<string>();
  readonly locked = input(false);
  readonly chosen = output<string>();
  readonly opened = output<string>();
  readonly revised = output<Revision>();
  protected readonly tip = tipOf;

  /** ↵ writes what the field of a root says; Esc leaves it as it was. */
  protected keyed(line: RootLine, event: KeyboardEvent): void {
    if (event.key !== 'Enter' && event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    const field = event.target as HTMLInputElement;
    if (event.key === 'Escape') field.value = line.value;
    field.blur();
  }

  protected revise(line: RootLine, event: Event): void {
    const value = (event.target as HTMLInputElement).value;
    if (value !== line.value) this.revised.emit({ line, value });
  }
}

@Component({
  selector: 'vv-roots-board',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBoard, KiBoardCard, KiBoardColumn, Opens, Tip],
  template: `
    <ki-board [label]="label()" (ki-card-move)="move($event)">
      @for (column of columns(); track column.id) {
        <ki-board-column [columnId]="column.id || '-'" [label]="column.label">
          @for (line of column.lines; track line.id) {
            <ki-board-card [cardId]="line.id" [heading]="line.name" [vvTip]="tip(line)" (click)="chosen.emit(line.id)" (opens)="opened.emit(line.id)">
              @if (line.value) { <span class="vv-meta">{{ line.value }}</span> }
            </ki-board-card>
          }
        </ki-board-column>
      }
    </ki-board>
  `,
  // A view counts nothing: the lane's number of cards stays out of sight.
  styles: 'ki-board-column::part(count) { display: none; }',
})
export class RootsBoard {
  readonly columns = input.required<readonly Column[]>();
  readonly label = input.required<string>();
  readonly chosen = output<string>();
  readonly opened = output<string>();
  readonly moved = output<{ id: string; to: string }>();
  protected readonly tip = tipOf;

  protected move(event: Event): void {
    const { id, to } = (event as CustomEvent<{ id: string; to: string }>).detail;
    if (to !== '-') this.moved.emit({ id, to });
  }
}

@Component({
  selector: 'vv-roots-gallery',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiCard, Opens, Tip],
  template: `
    @for (line of lines(); track line.id) {
      <button type="button" class="tile" [vvTip]="tip(line)" (click)="chosen.emit(line.id)" (opens)="opened.emit(line.id)">
        <ki-card>
          @if (picture(line); as picture) { <img slot="media" [src]="picture" alt="" /> }
          <span class="tile-name">{{ line.name }}</span>
          <span class="vv-meta">{{ line.value }}</span>
        </ki-card>
      </button>
    }
  `,
  styleUrl: './roots-gallery.css',
})
export class RootsGallery {
  private readonly store = inject(RootsViewStore);
  readonly lines = input.required<readonly RootLine[]>();
  readonly chosen = output<string>();
  readonly opened = output<string>();
  protected readonly tip = tipOf;

  protected picture(line: RootLine): string | null {
    return this.store.picture(line.view.summary);
  }
}

/** The roots that say a day, on it. */
@Component({
  selector: 'vv-roots-calendar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiCalendar, KiCalendarEvent],
  template: `
    <ki-calendar locale="es-ES" [date]="first()" (ki-event-activate)="activated($event)">
      @for (line of dated(); track line.id) {
        <ki-calendar-event [eventId]="line.id" [heading]="line.name" [start]="line.day!" />
      }
    </ki-calendar>
  `,
})
export class RootsCalendar {
  readonly lines = input.required<readonly RootLine[]>();
  readonly chosen = output<string>();
  protected readonly dated = computed(() => this.lines().filter((line) => line.day !== null));
  protected readonly first = computed(() => this.dated().map((line) => line.day!).sort()[0]);

  protected activated(event: Event): void {
    this.chosen.emit((event as CustomEvent<{ id: string }>).detail.id);
  }
}
