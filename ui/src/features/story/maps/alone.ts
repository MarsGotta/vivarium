import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';

/** A root alone on the map, with nothing drawn to it: the words that say so, and the way to add a relation (EstadosRaiz «Raíz sin relaciones»). */
@Component({
  selector: 'vv-map-alone',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    @if (alone(); as lonely) {
      <div class="alone" role="status">
        <span class="text">{{ lonely.text }}</span>
        <ki-button variant="secondary" size="sm" (click)="relate.emit(lonely.id)"><ki-icon slot="start" name="link-2" />{{ copy.addRelation }}</ki-button>
      </div>
    }
  `,
  styles: `
    /* It hangs 12 under the chip, 38 tall in the middle of the drawing, and moves with it. */
    .alone {
      position: absolute;
      left: 50%;
      top: calc(50% + 31px);
      transform: translateX(-50%);
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 12px;
      max-width: 320px;
      text-align: center;
    }

    .text {
      color: var(--vv-ink-2);
      font-size: 13px;
      line-height: 20px;
    }

    ki-button { pointer-events: auto; }
  `,
})
export class MapAlone {
  readonly alone = input<{ readonly id: string; readonly text: string } | null>(null);
  readonly relate = output<string>();
  protected readonly copy = es.roots;
}
