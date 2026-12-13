import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { PlacedNode } from './layout';

/** The card of the root the author points at (Mapa general draws it at the top right). */
@Component({
  selector: 'vv-map-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    <aside class="vv-pop detail" [attr.aria-label]="copy.rootDetail">
      <p class="vv-eyebrow">{{ root().type?.label ?? root().node.root.typeId }}</p>
      <span class="root-title">{{ root().node.root.name }}</span>
      <div class="details">
        @if (summary()) { <span>{{ summary() }}</span> }
        @if (connections()) { <span>{{ connections() }}</span> }
        <span class="vv-meta">{{ mentions() }}</span>
      </div>
      <div class="actions">
        <ki-button variant="secondary" size="sm" (click)="open.emit(root().node.root.id)">{{ copy.openRoot }}</ki-button>
        <ki-button variant="quaternary" size="sm" (click)="link.emit(root().node.root.id)">{{ copy.nodeMenu.link }}</ki-button>
      </div>
    </aside>
  `,
  styles: `
    .detail {
      position: absolute;
      top: var(--vv-s5);
      right: var(--vv-s5);
      display: flex;
      flex-direction: column;
      width: 280px;
      padding: var(--vv-s4);
      gap: 10px;
    }

    .root-title {
      font-family: var(--vv-font-prose);
      font-size: 20px;
      line-height: 26px;
      font-weight: 500;
    }

    .actions {
      display: flex;
      flex-wrap: wrap;
      gap: var(--vv-s2);
    }

    .details {
      display: flex;
      flex-direction: column;
      gap: var(--vv-s1);
      font-size: var(--vv-text-ui);
      line-height: var(--vv-s5);
      color: var(--vv-ink-2);
    }

    @media (max-width: 740px) {
      .detail { top: auto; right: var(--vv-s5); bottom: calc(2 * var(--vv-s5) + var(--vv-s8)); }
    }
  `,
})
export class MapDetail {
  readonly root = input.required<PlacedNode>();
  readonly summary = input('');
  readonly connections = input('');
  readonly mentions = input('');
  readonly open = output<string>();
  readonly link = output<string>();
  protected readonly copy = es.maps;
}
