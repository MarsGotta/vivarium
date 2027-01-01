import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { es } from '../../copy/es';
import { NewRootStore } from '../../state/roots/new-root.store';

/** The empty prose of a new root: the kit's hint, or the AI's proposal for it, which the author can still change. */
@Component({
  selector: 'vv-root-prose-hint',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (form.fillState().step === 'proposal') {
      <div class="fill-prose">
        <p class="vv-meta">{{ copy.proposal }}</p>
        <textarea #prose class="vv-add" rows="4" [attr.aria-label]="copy.proseLabel" [value]="form.fillProse()"
          (input)="form.changeFillProse(prose.value)" spellcheck="false"></textarea>
      </div>
    } @else {
      <div class="prose-hint">{{ hint() }}</div>
    }
  `,
  styles: `
    .fill-prose {
      display: flex;
      flex-direction: column;
      gap: 6px;
      max-width: 640px;
    }

    textarea {
      border: 0;
      resize: vertical;
      font-family: var(--vv-font-prose);
      font-size: calc(16px * var(--vv-text-scale, 1));
      line-height: calc(27px * var(--vv-text-scale, 1));
      color: var(--vv-add);
      background: var(--vv-add-bg);
      border-radius: 2px;
      box-sizing: border-box;
      width: 100%;
    }

    .prose-hint {
      max-width: calc(640px * var(--vv-text-scale, 1));
      font-family: var(--vv-font-prose);
      font-size: calc(16px * var(--vv-text-scale, 1));
      line-height: calc(27px * var(--vv-text-scale, 1));
      color: var(--vv-ink-3);
    }
  `,
})
export class RootProseHint {
  readonly hint = input.required<string>();
  protected readonly form = inject(NewRootStore);
  protected readonly copy = es.roots.fill;
}
