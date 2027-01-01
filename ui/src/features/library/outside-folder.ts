import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { ComeIn, PickedFolder } from '../../engine/bindings';
import { AddTreeStore } from '../../state/bring-in/add-tree.store';

/** A folder from outside the space: trees live in the space so that their versions are kept, so it comes in copied or moved (EstadosArbol). */
@Component({
  selector: 'vv-outside-folder',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <p>{{ why() }}</p>
    <fieldset [disabled]="adding.busy()">
      <legend>{{ copy.come }}</legend>
      @for (way of ways(); track way.how) {
        <label>
          <input type="radio" name="come-in" [value]="way.how" [checked]="adding.how() === way.how" (change)="adding.how.set(way.how)" />
          <span>{{ way.words }}@if (way.note) {<small>{{ way.note }}</small>}</span>
        </label>
      }
    </fieldset>
    @if (adding.notice(); as reason) { <p class="reason" role="alert">{{ reason }}</p> }
  `,
  styles: `
    p { margin: 0; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    fieldset { display: flex; flex-direction: column; margin: 12px 0 0; padding: 0; border: 0; font-size: 13px; line-height: 20px; color: var(--vv-ink); }
    legend { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
    label { display: grid; grid-template-columns: 16px 1fr; gap: 0 10px; align-items: start; padding: 6px 0; cursor: pointer; }
    input { appearance: none; width: 16px; height: 16px; margin: 2px 0 0; box-sizing: border-box; border: 1.5px solid var(--vv-ink-3); border-radius: 50%; background: transparent; }
    input:checked { border: 5px solid var(--vv-moss); }
    input:focus-visible { outline: 2px solid var(--vv-moss); outline-offset: 2px; }
    small { display: block; font-size: 12px; line-height: 17px; color: var(--vv-ink-3); }
    .reason { margin-top: 12px; }
  `,
})
export class OutsideFolder {
  readonly picked = input.required<PickedFolder>();
  /** The folder of the author space. */
  readonly space = input.required<string>();
  protected readonly adding = inject(AddTreeStore);
  protected readonly copy = es.library.add;
  protected readonly why = computed(() => fill(this.copy.outsideNote, { space: this.space() }));
  protected readonly ways = computed<{ how: ComeIn; words: string; note: string | null }[]>(() => [
    { how: 'copy', words: fill(this.copy.copy, { space: this.space() }), note: fill(this.copy.copyNote, { place: this.picked().place }) },
    { how: 'move', words: fill(this.copy.move, { space: this.space() }), note: null },
  ]);
}
