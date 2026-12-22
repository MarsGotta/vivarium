import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { es } from '../../copy/es';
import { RootStore } from '../../state/root.store';

/** The empty prose of a new root: the kit's hint, or the AI's proposal for it, which the author can still change. */
@Component({
  selector: 'vv-root-prose-hint',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (roots.fillState().step === 'proposal') {
      <div class="fill-prose">
        <p class="vv-meta">{{ copy.proposal }}</p>
        <textarea #prose class="vv-add" rows="4" [attr.aria-label]="copy.proseLabel" [value]="roots.fillProse()"
          (input)="roots.changeFillProse(prose.value)" spellcheck="false"></textarea>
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
      font-size: 16px;
      line-height: 27px;
      color: var(--vv-add);
      background: var(--vv-add-bg);
      border-radius: 2px;
      box-sizing: border-box;
      width: 100%;
    }

    .prose-hint {
      max-width: 640px;
      font-family: var(--vv-font-prose);
      font-size: 16px;
      line-height: 27px;
      color: var(--vv-ink-3);
    }
  `,
})
export class RootProseHint {
  readonly hint = input.required<string>();
  protected readonly roots = inject(RootStore);
  protected readonly copy = es.roots.fill;
}
