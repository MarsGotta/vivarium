import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, computed, effect, inject, input, signal, untracked, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { ProseEditor, type ProseEditorOptions } from '../../../editor/prose-editor';
import { PracticeStore } from '../../../state/voice/practice.store';
import { SpaceStore } from '../../../state/library/space.store';
import { SpellingStore } from '../../../state/language/spelling.store';
import { InsertMenuStore } from '../../../state/shell/insert-menu.store';
import { DrawnViews, DocumentFrame, type DocumentLook, ViewToggle } from '../../documents';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { type DocumentMode, DocumentViewsStore, modeKey } from '../../../state/documents/document-views.store';
import { openInEditor, type ParagraphHost } from '../../../state/writing/paragraph-host';

/**
 * The practice guide and its log, as documents of the author space: written in the editor of every document, with real
 * headings and no Markdown to read, and saved as the author pauses. With a work open it stands in the centre of the
 * workspace (the lateral and the bar stay); from the library it takes the window with a bar of its own.
 */
@Component({
  selector: 'vv-practice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, DocumentFrame, ViewToggle],
  templateUrl: './practice.html',
  styleUrl: './practice.css',
  host: { '[class.vv-window]': '!framed()', '[class.framed]': 'framed()', '(keydown.escape)': 'practice.hide()' },
})
export class PracticeScreen {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly practice = inject(PracticeStore);
  private readonly engine = inject(Engine);
  private readonly inserts = inject(InsertMenuStore);
  private readonly drawn = inject(DrawnViews);
  private readonly space = inject(SpaceStore);
  private readonly spelling = inject(SpellingStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.practice;
  protected readonly upLabel = es.titleBar.back;
  private readonly host = viewChild<ElementRef<HTMLElement>>('host');
  /** Raised each time the text changes, so that the spelling is read again after a pause. */
  private readonly revision = signal(0);
  private prose: ProseEditor | null = null;
  private shownIn: HTMLElement | null = null;
  private detach: (() => void) | null = null;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  protected readonly isLog = computed(() => this.practice.document() === 'practiceLog');
  protected readonly title = computed(() => (this.isLog() ? this.copy.log : this.copy.guide));

  private readonly views = inject(DocumentViewsStore);
  /** The guide opens in its Vista (P19); the log, which has none, in its text. */
  protected readonly mode = computed<DocumentMode | null>(() => (this.isLog() ? null : this.views.mode(modeKey(null, 'practiceGuide'))));
  protected readonly vista = computed(() => this.mode() === 'view' && this.practice.view()?.exists === true);

  protected chooseMode(look: DocumentLook): void {
    // What was typed in Texto is saved before the Vista reads the guide.
    if (look === 'view') void this.practice.flush();
    this.views.choose(modeKey(null, 'practiceGuide'), look === 'text' ? 'text' : 'view');
  }

  /** The guide's paragraphs edited in place in its Vista go through its own editor, saved as its typing is. */
  protected readonly guideParagraphs: ParagraphHost = {
    block: (blockId) => this.prose?.blockOf(blockId) ?? null,
    blocks: () => this.prose?.heldBlocks() ?? [],
    open: (place, writer) => openInEditor(this.prose, place, writer, () => this.practice.settle()),
    editable: () => this.prose !== null && this.practice.writable() && !this.practice.conflict(),
  };

  constructor() {
    inject(DestroyRef).onDestroy(() => this.stop());
    // The editor is built where the document stands, and shows its blocks again each time the document is read.
    effect(() => {
      const element = this.host()?.nativeElement ?? null;
      this.practice.loadSerial();
      untracked(() => this.show(element));
    });
    // After the one above, so that a text that was on its way is in before anything can be typed.
    effect(() => {
      const writable = this.practice.writable();
      untracked(() => this.prose?.setEditable(writable));
    });
    // The same spelling check as in every document of the work, with the work's own root names and ignored words when a work is open.
    effect((onCleanup) => {
      this.revision();
      const work = this.openWork.work();
      if (!this.prose || !this.practice.view()?.exists) return;
      // Opened from the library, with no work open, the guide has the space's words only.
      onCleanup(this.spelling.refresh(this.prose, work?.id ?? null, 0));
    });
  }

  private show(element: HTMLElement | null): void {
    const view = this.practice.view();
    if (!element || !view?.exists) {
      this.stop();
      return;
    }
    if (!this.prose || this.shownIn !== element) {
      this.stop();
      const prose = new ProseEditor({
        element,
        label: this.isLog() ? this.copy.logField : this.copy.field,
        placeholder: '',
        notes: true,
        media: this.mediaOptions(),
        drawn: this.drawn.editor,
        insert: this.inserts.options({ document: () => this.practice.view()?.path ?? null, media: () => true }),
        onEdit: () => this.practice.edited(),
        onSelection: () => undefined,
        onComment: () => undefined,
        spelling: {
          edited: (loaded) => {
            if (loaded) this.spelling.reset();
            else this.spelling.invalidate();
            this.revision.update((value) => value + 1);
          },
        },
      });
      this.prose = prose;
      this.shownIn = element;
      this.detach = this.practice.attach(prose);
    }
    this.prose.load(view.blocks);
  }

  /** The guide and the log take pictures, sounds and films: they are copied in beside the file, which the space says where it is. */
  private mediaOptions(): NonNullable<ProseEditorOptions['media']> {
    // Read when a block is drawn, which can happen inside an effect that loads the editor: never a dependency of it.
    const owner = (): string | null => untracked(() => this.practice.view()?.path ?? null);
    return {
      workId: () => null,
      owner,
      allowed: () => true,
      add: (name, bytes) => {
        const document = owner();
        return document ? this.engine.importMedia(null, document, name, bytes) : Promise.reject(new Error('no document is open'));
      },
      attach: (name, bytes) => {
        const document = owner();
        return document ? this.engine.importAttachment(null, document, name, bytes) : Promise.reject(new Error('no document is open'));
      },
    };
  }

  private stop(): void {
    this.detach?.();
    this.detach = null;
    this.spelling.reset();
    this.prose?.destroy();
    this.prose = null;
    this.shownIn = null;
  }
}
