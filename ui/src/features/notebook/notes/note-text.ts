import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterNextRender, booleanAttribute, effect, inject, input, output, signal, untracked, viewChild } from '@angular/core';
import { ProseEditor, type ProseEditorOptions } from '../../../editor/prose-editor';
import type { Block, BlockEdit } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { InsertMenuStore } from '../../../state/shell/insert-menu.store';
import { SpellingStore } from '../../../state/language/spelling.store';
import { DrawnViews } from '../../documents';

/** What is written in one place of a note: the edits that say it, and the blocks the editor holds. */
export interface NoteWords {
  readonly edits: readonly BlockEdit[];
  readonly held: readonly Block[];
}

/**
 * The text of a note, or of one message of a saved conversation, in the editor of the work's own documents: «/», «+», the
 * shortcuts and what is typed as Markdown become what they are, and no sign of it is seen.
 */
@Component({
  selector: 'vv-note-text',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '<div #host></div>',
  styles: ':host { display: block; min-width: 0; }',
})
export class NoteText {
  readonly workId = input.required<string>();
  /** The note's file, which its pictures sit beside; none until it has one. */
  readonly noteId = input.required<string | null>();
  /** The blocks of the file, and the ones to show. They are read once, when the editor is made. */
  readonly base = input.required<readonly Block[]>();
  readonly held = input.required<readonly Block[]>();
  readonly label = input.required<string>();
  readonly placeholder = input('');
  /** A message has no block handles; a note of her own has them, and the spelling is read in it. */
  readonly message = input(false, { transform: booleanAttribute });
  readonly written = output<NoteWords>();
  /** The selection changed, or the editor lost the keyboard. */
  readonly selected = output<NoteText>();
  private readonly engine = inject(Engine);
  private readonly inserts = inject(InsertMenuStore);
  private readonly drawn = inject(DrawnViews);
  private readonly spelling = inject(SpellingStore);
  private readonly host = viewChild.required<ElementRef<HTMLElement>>('host');
  private readonly revision = signal(0);
  prose: ProseEditor | null = null;

  constructor() {
    afterNextRender(() => this.make());
    inject(DestroyRef).onDestroy(() => this.stop());
    effect((onCleanup) => {
      this.revision();
      if (!this.prose || this.message()) return;
      onCleanup(this.spelling.refresh(this.prose, this.workId(), 0));
    });
  }

  focus(): void {
    this.prose?.focusCaret();
  }

  private make(): void {
    const prose = new ProseEditor({
      element: this.host().nativeElement,
      label: this.label(),
      placeholder: this.placeholder(),
      media: this.media(),
      drawn: this.drawn.editor,
      insert: this.inserts.options({ document: () => untracked(this.noteId), media: () => untracked(this.noteId) !== null }),
      ...(this.message() ? { blocks: false as const } : { spelling: { edited: (loaded?: boolean) => this.spelled(loaded) } }),
      onEdit: () => this.written.emit({ edits: prose.edits(), held: prose.heldBlocks() }),
      onSelection: () => this.selected.emit(this),
      onComment: () => undefined,
    });
    this.prose = prose;
    prose.restore(untracked(this.base), untracked(this.held));
    this.revision.update((value) => value + 1);
  }

  private spelled(loaded?: boolean): void {
    if (loaded) this.spelling.reset();
    else this.spelling.invalidate();
    this.revision.update((value) => value + 1);
  }

  private media(): NonNullable<ProseEditorOptions['media']> {
    const owner = (): string | null => untracked(this.noteId);
    const work = (): string => untracked(this.workId);
    const beside = (add: (document: string) => Promise<string>): Promise<string> => {
      const document = owner();
      return document ? add(document) : Promise.reject(new Error('the note has no file yet'));
    };
    return {
      workId: work,
      owner,
      allowed: () => owner() !== null,
      add: (name, bytes) => beside((document) => this.engine.importMedia(work(), document, name, bytes)),
      attach: (name, bytes) => beside((document) => this.engine.importAttachment(work(), document, name, bytes)),
    };
  }

  private stop(): void {
    if (!this.message()) this.spelling.reset();
    this.prose?.destroy();
    this.prose = null;
  }
}
