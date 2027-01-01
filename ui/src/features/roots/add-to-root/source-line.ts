import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { addToRoot as copy } from '../../../copy/add-to-root';
import { fill } from '../../../copy/es';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** What is said of where the words come from, as the work's release has it. */
function sourceWords(draft: boolean, together: boolean) {
  if (draft) return together ? copy.fromDraftTogether : copy.fromDraft;
  return together ? copy.fromApproved : copy.fromPublished;
}

/** Where the words come from, and whether what is kept starts as a draft. */
@Component({
  selector: 'vv-source-line',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (text(); as said) {
      <span class="vv-st" [attr.data-st]="draft() ? 'bor' : 'pub'"></span>{{ said }}
    }
  `,
  styles: ':host { display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--vv-ink-2); } :host:empty { display: none; }',
})
export class SourceLine {
  readonly label = input<string | null>(null);
  readonly draft = input(false);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly text = computed(() => {
    const label = this.label();
    if (!label) return '';
    const words = sourceWords(this.draft(), this.openWork.work()?.installments === false);
    return fill(words[this.session.current()?.level.gender ?? 'feminine'], { label });
  });
}
