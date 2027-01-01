import { ChangeDetectionStrategy, Component, ElementRef, inject, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { type ChangeGroup, type ChangeRow, deviceIcon } from '../../rules/cloud/cloud';
import { clockOf } from '../../rules/time';
import { Wait } from '../../shared/wait';

/** «Últimos cambios», by days. A click shows the change beside; a double click or ⌘↵ goes to it. */
@Component({
  selector: 'vv-cloud-changes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, Wait],
  template: `
    @if (groups(); as days) {
      @for (group of days; track group.day) {
        <section>
          <p class="day">{{ group.day }}</p>
          @for (row of group.rows; track row.key) {
            <button type="button" class="vv-plain row" [attr.data-on]="row.key === selected() ? '' : null" [attr.aria-current]="row.key === selected() ? 'true' : null"
              (click)="picked.emit(row)" (dblclick)="opened.emit(row)" (keydown)="key($event, row)">
              <ki-icon [name]="row.icon" aria-hidden="true" />
              <span><b>{{ row.title }}</b><small>{{ row.sub }}</small></span>
              <em><ki-icon [name]="icon(row.device, row.here)" [label]="row.device" />{{ time(row.at) }}</em>
            </button>
          }
        </section>
      } @empty {
        <div class="none">
          <ki-icon name="history" aria-hidden="true" />
          <b>{{ copy.none }}</b>
          <p>{{ copy.noneWhy }}</p>
        </div>
      }
    } @else {
      <vv-wait shape="changes" [label]="copy.reading" [failed]="unread() ? copy.unread : null" (retry)="retried.emit()" />
    }
  `,
  styleUrl: './cloud-changes.css',
})
export class CloudChanges {
  readonly groups = input<readonly ChangeGroup[] | null>(null);
  readonly selected = input<string | null>(null);
  readonly unread = input(false);
  readonly retried = output<void>();
  readonly picked = output<ChangeRow>();
  readonly opened = output<ChangeRow>();
  protected readonly copy = es.cloud;
  protected readonly icon = deviceIcon;
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);

  protected time(at: number): string {
    return clockOf(at).time;
  }

  /** ↑ ↓ walk the rows, showing each beside; ⌘↵ goes to it. */
  protected key(event: KeyboardEvent, row: ChangeRow): void {
    if (event.key === 'Enter' && event.metaKey) {
      event.preventDefault();
      this.opened.emit(row);
      return;
    }
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    event.preventDefault();
    const rows = [...this.element.nativeElement.querySelectorAll<HTMLButtonElement>('button.row')];
    const next = rows[rows.indexOf(event.currentTarget as HTMLButtonElement) + (event.key === 'ArrowDown' ? 1 : -1)];
    next?.focus();
    next?.click();
  }
}
