import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiList, KiListItem, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Group } from '../../rules/continuity';

/**
 * What a check of Salud found in several documents, by document: each has its name with a button that
 * opens it, and below it what was found there. The check only tells; it never changes a file.
 */
@Component({
  selector: 'vv-health-groups',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiList, KiListItem, KiStatus],
  template: `
    <div class="head">
      <h3>{{ title() }}</h3>
      <span class="vv-meta">{{ hint() }}</span>
    </div>
    @for (group of groups(); track group.key) {
      <ki-list class="list" [label]="group.title">
        <ki-list-item>
          <strong>{{ group.title }}</strong>
          <ki-button slot="end" variant="secondary" size="sm" (click)="opened.emit(group)">{{ copy.open }}</ki-button>
        </ki-list-item>
        @for (item of group.items; track item.key) {
          <ki-list-item>
            <ki-status slot="start" tone="warning" aria-hidden="true" />
            {{ item.text }}
            @if (item.detail) {
              <span slot="secondary">{{ item.detail }}</span>
            }
          </ki-list-item>
        }
      </ki-list>
    }
  `,
  styleUrl: './health-settings.css',
})
export class HealthGroups {
  readonly title = input.required<string>();
  readonly hint = input.required<string>();
  readonly groups = input.required<readonly Group[]>();
  readonly opened = output<Group>();
  protected readonly copy = es.health;
}
