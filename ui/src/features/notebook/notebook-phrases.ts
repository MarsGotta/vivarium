import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { type HeldPlace, heldForm } from '../../state/library/held-forms';
import { withPhrase, withoutPhrase } from '../../rules/notebook/entries';

/** The retired phrases of an entry as chips, each with the way to take it away, and a field to add one. */
@Component({
  selector: 'vv-notebook-phrases',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  template: `
    @if (phrases().length) {
      <span class="chips" role="list" [attr.aria-label]="copy.phrases">
        @for (phrase of phrases(); track phrase) {
          <span class="chip" role="listitem" data-phrase>
            {{ phrase }}
            <ki-icon-button variant="quaternary" size="xs" [label]="removeLabel(phrase)" (click)="remove(phrase)"><ki-icon name="x" /></ki-icon-button>
          </span>
        }
      </span>
    } @else {
      <span class="vv-meta">{{ copy.phrasesNone }}</span>
    }
    <form class="add" (submit)="add($event)">
      <input [attr.aria-label]="copy.addPhrase" [placeholder]="copy.addPhrase" [value]="draft()" (input)="typed($event)"
        spellcheck="false" autocorrect="off" autocapitalize="off" />
      <ki-button variant="quaternary" size="xs" type="submit">{{ copy.addPhraseButton }}</ki-button>
    </form>
    <span class="vv-meta">{{ copy.phrasesHelp }}</span>
  `,
  styleUrl: './notebook-phrases.css',
})
export class NotebookPhrases {
  readonly phrases = input.required<readonly string[]>();
  /** The entry they are for, and the way back to it. */
  readonly heldAt = input.required<{ readonly key: string; readonly place: HeldPlace }>();
  readonly changed = output<readonly string[]>();
  protected readonly copy = es.notebook.entry;
  protected readonly draft = heldForm(() => `entry-phrase/${this.heldAt().key}`, () => this.heldAt().place, '');

  protected typed(event: Event): void {
    this.draft.set((event.currentTarget as HTMLInputElement).value);
  }

  protected add(event: Event): void {
    event.preventDefault();
    this.changed.emit(withPhrase(this.phrases(), this.draft()));
    this.draft.drop();
  }

  protected remove(phrase: string): void {
    this.changed.emit(withoutPhrase(this.phrases(), phrase));
  }

  protected removeLabel(phrase: string): string {
    return fill(this.copy.removePhrase, { phrase });
  }
}
