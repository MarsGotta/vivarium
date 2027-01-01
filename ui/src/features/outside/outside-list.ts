import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { type OutsideRow, manyWords } from '../../rules/writing/outside-files';
import { OutsideStore } from '../../state/writing/outside.store';
import { OutsideRows } from './outside-rows';

/** Every file that changed outside, in the panel: «Ver los 14» opens it there, so that the notice never grows over the text. */
@Component({
  selector: 'vv-outside-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, OutsideRows],
  template: `
    @if (words(); as said) {
      <div class="vv-cf-h">
        <div class="said"><b>{{ said.title }}</b><small>{{ said.body }}</small></div>
        <ki-icon-button variant="quaternary" size="xs" [label]="copy.closeList" (click)="outside.close()"><ki-icon name="x" /></ki-icon-button>
      </div>
      <div class="rows"><vv-outside-rows [rows]="outside.rows()" (openText)="openText.emit($event)" /></div>
    }
  `,
  styles: `
    :host { display: flex; flex-direction: column; flex: 1 1 0; min-height: 0; font-size: 13px; line-height: 20px; }
    .said { flex: 1; min-width: 0; }
    .rows { flex: 1 1 0; min-height: 0; overflow: auto; }
  `,
})
export class OutsideList {
  readonly openText = output<OutsideRow>();
  protected readonly outside = inject(OutsideStore);
  protected readonly copy = es.outsideFiles;
  protected readonly words = computed(() => {
    const told = this.outside.told();
    return told ? manyWords(this.outside.rows(), told, this.outside.now()) : null;
  });
}
