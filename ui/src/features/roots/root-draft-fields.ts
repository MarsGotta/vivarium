import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import type { RootField } from '../../engine/bindings';
import { RootStore } from '../../state/root.store';

/** The rows of a new root's template: each field's hint, or what the AI proposed for it, which the author can still change. */
@Component({
  selector: 'vv-root-draft-fields',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (field of fields(); track field.key) {
      <dt>{{ field.label }}</dt>
      @let proposed = roots.filled(field.key);
      @if (proposed !== undefined) {
        <dd><textarea #filled class="vv-add" rows="1" [attr.aria-label]="field.label" [value]="proposed"
          (input)="roots.changeFill(field.key, filled.value)" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea></dd>
      } @else {
        <dd>{{ field.hint }}</dd>
      }
    }
  `,
  styles: `
    :host {
      display: contents;
    }

    /* RaizNueva: the rows of the template are roomier, and what each field is for stands in the grey of a hint. */
    dt, dd {
      padding: 11px 0;
      border-color: rgba(var(--vv-ink-rgb), 0.09);
      color: var(--vv-ink-3);
    }

    textarea {
      display: block;
      field-sizing: content;
      min-height: 1lh;
      width: 100%;
      box-sizing: border-box;
      border: 0;
      padding: 0;
      resize: none;
      font: inherit;
      background: var(--vv-add-bg);
      color: var(--vv-add);
      border-radius: 2px;
    }
  `,
})
export class RootDraftFields {
  readonly fields = input.required<readonly RootField[]>();
  protected readonly roots = inject(RootStore);
}
