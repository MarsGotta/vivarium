import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { PlacedNode } from '../../../rules/story/map-layout';

/** The detail of the root the author pressed, in the panel: short rows and the two things to do with it. */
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
      @if (lines().length) {
        <section class="lines" [attr.aria-label]="copy.linesLabel">
          <p class="vv-eyebrow">{{ copy.linesLabel }}</p>
          <ul>
            @for (line of lines(); track line.id) {
              <li><button type="button" class="vv-row" [attr.aria-label]="line.name" [attr.data-line]="line.id" (click)="lineChosen.emit(line.id)"><span class="with">{{ line.with }}</span><span class="vv-meta kind">{{ line.kind }}</span><ki-icon class="go" name="chevron-right" aria-hidden="true" /></button></li>
            }
          </ul>
        </section>
      }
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

    .lines p { margin: 0 0 4px; }

    .lines ul {
      display: flex;
      flex-direction: column;
      margin: 0 -8px;
      padding: 0;
      list-style: none;
    }

    .lines .vv-row {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 14px;
      width: 100%;
      border: 0;
      background: none;
      font: inherit;
      font-size: var(--vv-text-ui);
      text-align: left;
      cursor: pointer;
    }

    .lines .vv-row:hover { background: var(--vv-sunk); }
    .lines .vv-row:hover .with { color: var(--vv-moss-ink); }
    .lines .go { width: 14px; height: 14px; color: var(--vv-ink-3); }
    .lines .vv-row:hover .go { color: var(--vv-moss); }
    .lines .vv-row:focus-visible { outline: 2px solid var(--vv-moss); outline-offset: -2px; }
    .lines :is(.with, .kind) { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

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
  /** What it knows, short: «Las cartas y 3 más». */
  readonly knows = input('');
  readonly connections = input('');
  readonly mentions = input('');
  /** Whether the kit has relationships, so that the panel can offer to make one from this root. */
  readonly canRelate = input(false);
  /** The lines that start or end at it: who with, and what kind, each one reachable by keyboard and screen reader. */
  readonly lines = input<readonly { readonly id: string; readonly with: string; readonly kind: string; readonly name: string }[]>([]);
  readonly lineChosen = output<string>();
  readonly open = output<string>();
  readonly relate = output<string>();
  readonly closed = output<void>();
  protected readonly copy = es.maps;
}
