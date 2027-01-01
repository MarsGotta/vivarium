import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { notes as copy } from '../../../copy/notes';
import { es, fill } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { outsideBody, outsideTitle } from '../../../rules/phrases';
import { type OpenNote, wordsOf } from '../../../rules/notebook/note-writing';
import { NotesStore } from '../../../state/notebook/notes.store';

/** The question of the documents, for a note another program changed while she had words of hers not written yet. */
@Component({
  selector: 'vv-note-conflict',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog],
  template: `
    <!-- The question cannot be put off: Escape asks it again. -->
    <ki-dialog #dialog open [heading]="title()" (ki-close)="note().state === 'conflict' && dialog.show()">
      <p>{{ body }}</p>
      @if (failed()) { <p role="status">{{ copy.choiceFailed }}</p> }
      @if (versions(); as shown) {
        <div class="versions">
          <section>
            <h2 class="vv-eyebrow">{{ words.outsideColumn }}</h2>
            @for (line of shown.theirs; track $index) { <p>{{ line }}</p> } @empty { <p>{{ words.unreadable }}</p> }
          </section>
          <section>
            <h2 class="vv-eyebrow">{{ words.mineColumn }}</h2>
            @for (line of shown.mine; track $index) { <p>{{ line }}</p> }
          </section>
        </div>
      }
      <div slot="footer">
        <ki-button variant="secondary" size="sm" autofocus (click)="follow()">{{ words.followOutside }}</ki-button>
        <ki-button variant="secondary" size="sm" (click)="keep()">{{ words.keepMine }}</ki-button>
        <ki-button variant="quaternary" size="sm" (click)="compare()">{{ versions() ? words.hideDiff : words.diff }}</ki-button>
      </div>
    </ki-dialog>
  `,
  styles: `
    p { margin: 0 0 6px; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    .versions { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; max-height: 40vh; overflow: auto; }
    [slot='footer'] { display: flex; flex-wrap: wrap; gap: 6px; }
  `,
})
export class NoteConflict {
  readonly note = input.required<OpenNote>();
  private readonly notes = inject(NotesStore);
  private readonly engine = inject(Engine);
  protected readonly words = es.outside;
  protected readonly body = outsideBody({ gender: 'feminine' }, Math.floor(Date.now() / 1000));
  protected readonly title = computed(() => outsideTitle(fill(copy.noteName, { title: this.note().title || copy.untitled })));
  /** Whether what she last chose could not be done. */
  protected readonly failed = signal(false);
  protected readonly copy = copy;
  protected readonly versions = signal<{ mine: string[]; theirs: string[] } | null>(null);

  protected follow(): void {
    void this.choose(() => this.notes.follow(this.note().key));
  }

  protected keep(): void {
    void this.choose(() => this.notes.keep(this.note().key));
  }

  private async choose(choice: () => Promise<boolean>): Promise<void> {
    this.failed.set(false);
    this.failed.set(!await choice());
  }

  protected async compare(): Promise<void> {
    const note = this.note();
    if (this.versions() || !note.id) return this.versions.set(null);
    const theirs = await this.engine.readNote(note.work, note.id).then((page) => page.parts.flatMap((part) => wordsOf(part.blocks)), () => []);
    this.versions.set({ mine: note.held.flatMap(wordsOf), theirs });
  }
}
