import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { OutlineView } from '../../../engine/bindings';
import { parseScheme } from '../../../rules/documents/outline-edit';
import { capitalized, documentName } from '../../../rules/documents/outline-views';
import { Waits } from '../../../shared/waits';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/**
 * A new work's outline (EscaletaEstados, «Obra nueva»): the first station, or a scheme pasted, which creates the stations
 * and their units and can be corrected before it is accepted.
 */
@Component({
  selector: 'vv-outline-empty',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, KiIcon, Waits],
  template: `
    <div class="de-empty-work" [class.de-pasting]="pasting()">
      <ki-icon name="list-ordered" aria-hidden="true" />
      <h1>{{ title() }}</h1>
      @if (pasting()) {
        <label>{{ copy.pasteLabel }}<textarea #field class="de-input de-paste" rows="8" [value]="text()" (input)="text.set(field.value)"></textarea></label>
        <p class="vv-meta">{{ hint() }}</p>
        @if (scheme().length) {
          <ul class="de-preview" [attr.aria-label]="copy.pastePreview">
            @for (station of scheme(); track $index) {
              <li>
                <b>{{ station.name || copy.untitled }}</b>
                <ul>
                  @for (unit of station.units; track $index) {
                    <li>{{ unit }}</li>
                  }
                </ul>
              </li>
            }
          </ul>
        }
        <div class="de-buttons">
          <ki-button class="de-paste-accept" variant="secondary" size="sm" [waits]="busy()" [disabled]="!scheme().length" (click)="accept()">{{ copy.pasteAccept }}</ki-button>
          <ki-button variant="quaternary" size="sm" (click)="pasting.set(false)">{{ copy.cancel }}</ki-button>
        </div>
      } @else {
        <p>{{ body() }}</p>
        <div class="de-buttons">
          <ki-button class="de-first-station" variant="secondary" size="sm" [waits]="busy()" (click)="first()"><ki-icon slot="start" name="plus" />{{ firstLabel() }}</ki-button>
          <ki-button class="de-paste-open" variant="quaternary" size="sm" (click)="pasting.set(true)">{{ copy.paste }}</ki-button>
        </div>
      }
    </div>
  `,
  styles: `
    vv-outline-empty { display: block; }
    vv-outline-empty .de-empty-work { max-width: 300px; margin: 48px auto; display: grid; gap: 8px; justify-items: start; }
    vv-outline-empty .de-pasting { max-width: 420px; gap: 10px; }
    vv-outline-empty .de-empty-work > ki-icon { width: 20px; height: 20px; color: var(--vv-ink-3); }
    vv-outline-empty h1 { margin: 0; font-size: calc(15px * var(--vv-text-scale, 1)); line-height: calc(20px * var(--vv-text-scale, 1)); font-weight: 600; color: var(--vv-ink); }
    vv-outline-empty p { margin: 0; font-size: calc(13px * var(--vv-text-scale, 1)); line-height: calc(20px * var(--vv-text-scale, 1)); color: var(--vv-ink-2); }
    vv-outline-empty label { display: grid; gap: 4px; justify-self: stretch; font-size: calc(12px * var(--vv-text-scale, 1)); font-weight: 600; color: var(--vv-ink-2); }
    vv-outline-empty .de-paste { box-sizing: border-box; width: 100%; padding: 10px; border: 1px solid var(--vv-line-2); border-radius: 8px; background: var(--vv-raised); color: var(--vv-ink); font-family: var(--vv-font-prose); font-size: calc(13px * var(--vv-text-scale, 1)); line-height: calc(19px * var(--vv-text-scale, 1)); font-weight: 400; resize: vertical; }
    vv-outline-empty .de-preview { margin: 0; padding-left: 18px; font-size: calc(13px * var(--vv-text-scale, 1)); line-height: calc(20px * var(--vv-text-scale, 1)); color: var(--vv-ink); }
    vv-outline-empty .de-preview ul { color: var(--vv-ink-2); }
    vv-outline-empty .de-buttons { display: flex; gap: 6px; margin-top: 6px; }
  `,
})
export class OutlineEmpty {
  readonly outline = input.required<OutlineView>();
  protected readonly copy = es.outlineViews;
  private readonly edit = inject(OutlineEditStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly pasting = signal(false);
  protected readonly busy = signal(false);
  protected readonly text = signal('');
  protected readonly scheme = computed(() => parseScheme(this.text()));
  private readonly type = computed(() => this.outline().stationType);
  protected readonly title = computed(() => fill(this.copy.emptyTitle, { name: capitalized(documentName(this.openWork.work()?.documents, 'outline')) }));
  protected readonly body = computed(() => fill(agree(this.copy.emptyBody, this.type().gender), { noun: this.type().noun }));
  protected readonly firstLabel = computed(() => fill(agree(this.copy.firstStation, this.type().gender), { noun: this.type().noun }));
  protected readonly hint = computed(() => fill(this.copy.pasteHint, { noun: this.type().noun, units: this.outline().unitType.plural }));

  protected async first(): Promise<void> {
    this.busy.set(true);
    await this.edit.change({ kind: 'addStation' });
    this.busy.set(false);
  }

  protected async accept(): Promise<void> {
    this.busy.set(true);
    await this.edit.change({ kind: 'scheme', stations: this.scheme() });
    this.busy.set(false);
  }
}
