import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { PlacedNode } from './layout';

/** The detail of the root the author points at, in the panel: short rows and the two things to do with it. */
@Component({
  selector: 'vv-map-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  template: `
    <aside class="detail" [attr.aria-label]="copy.rootDetail">
      <div class="head">
        <p class="vv-eyebrow">{{ root().type?.label ?? root().node.root.typeId }}</p>
        <ki-icon-button variant="quaternary" size="xs" [label]="copy.close" (click)="closed.emit()"><ki-icon name="x" /></ki-icon-button>
      </div>
      <span class="root-title">{{ root().node.root.name }}</span>
      <dl class="vv-fields">
        @if (knows()) { <dt>{{ copy.knowsLabel }}</dt><dd>{{ knows() }}</dd> }
        @if (connections()) { <dt>{{ copy.joinedLabel }}</dt><dd>{{ connections() }}</dd> }
        <dt>{{ copy.mentionsLabel }}</dt><dd>{{ mentions() }}</dd>
      </dl>
      <div class="actions">
        <ki-button variant="secondary" size="sm" (click)="open.emit(root().node.root.id)">{{ copy.openRoot }}</ki-button>
        @if (canRelate()) {
          <ki-button variant="quaternary" size="sm" (click)="relate.emit(root().node.root.id)">{{ copy.newRelation }}</ki-button>
        }
      </div>
    </aside>
  `,
  styles: `
    .detail {
      display: flex;
      flex-direction: column;
      gap: 14px;
    }

    .head {
      display: flex;
      align-items: center;
      justify-content: space-between;
    }

    .root-title {
      font-family: var(--vv-font-prose);
      font-size: 20px;
      line-height: 26px;
      font-weight: 500;
    }

    .vv-fields {
      grid-template-columns: 120px minmax(0, 1fr);
      margin: 0;
    }

    .actions {
      display: flex;
      flex-direction: column;
      align-items: flex-start;
      gap: 6px;
    }
  `,
})
export class MapDetail {
  readonly root = input.required<PlacedNode>();
  /** What it knows, short: «Las pastillas y 3 más». */
  readonly knows = input('');
  readonly connections = input('');
  readonly mentions = input('');
  /** Whether the kit has relationships, so that the panel can offer to make one from this root. */
  readonly canRelate = input(false);
  readonly open = output<string>();
  readonly relate = output<string>();
  readonly closed = output<void>();
  protected readonly copy = es.maps;
}
