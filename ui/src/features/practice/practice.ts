import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, computed, effect, inject, input, signal, untracked, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { ProseEditor, type ProseEditorOptions } from '../../editor/prose-editor';
import type { SpellingTarget } from '../../editor/spelling-marks';
import { SpellingMenu } from '../../shared/spelling-menu';
import { PracticeStore } from '../../state/practice.store';
import { SpaceStore } from '../../state/space.store';
import { SpellingStore } from '../../state/spelling.store';
import { WorkStore } from '../../state/work.store';
import { DocumentFrame, ViewToggle } from '../documents';
import { type DocumentMode, DocumentViewsStore, modeKey } from '../../state/document-views.store';
import type { ParagraphHost } from '../../state/paragraph-host';

/**
 * The practice guide and its log, as documents of the author space: written in the editor of every document, with real
 * headings and no Markdown to read, and saved as the author pauses. With a work open it stands in the centre of the
 * workspace (the lateral and the bar stay); from the library it takes the window with a bar of its own.
 */
@Component({
  selector: 'vv-practice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, SpellingMenu, DocumentFrame, ViewToggle],
  templateUrl: './practice.html',
  styleUrl: './practice.css',
  host: { '[class.vv-window]': '!framed()', '[class.framed]': 'framed()', '(keydown.escape)': 'practice.hide()' },
})
export class PracticeScreen {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly practice = inject(PracticeStore);
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly spelling = inject(SpellingStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.practice;
  private readonly host = viewChild<ElementRef<HTMLElement>>('host');
  private readonly menu = viewChild(SpellingMenu);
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

  protected chooseMode(mode: DocumentMode): void {
    // What was typed in Texto is saved before the Vista reads the guide.
    if (mode === 'view') void this.practice.flush();
    this.views.choose(modeKey(null, 'practiceGuide'), mode);
  }

  /** The guide's paragraphs edited in place in its Vista go through its own editor, saved as its typing is. */
  protected readonly guideParagraphs: ParagraphHost = {
    block: (blockId) => this.prose?.blockOf(blockId) ?? null,
    put: async (blocks, at) => {
      if (!this.prose?.putBlocks(blocks, at)) return false;
      await this.practice.flush();
      return !this.practice.dirty() && !this.practice.failed() && !this.practice.conflict();
    },
    editable: () => this.prose !== null && !this.practice.conflict(),
  };

  constructor() {
    inject(DestroyRef).onDestroy(() => this.stop());
    // The editor is built where the document stands, and shows its blocks again each time the document is read.
    effect(() => {
      const element = this.host()?.nativeElement ?? null;
      this.practice.loadSerial();
      untracked(() => this.show(element));
    });
    // The same spelling check as in every document of the work, with the work's own root names and ignored words when a work is open.
    effect((onCleanup) => {
      this.revision();
      const work = this.work.work();
      if (!this.prose || !this.practice.view()?.exists) return;
      // Opened from the library, with no work open, the guide has the space's words only.
      onCleanup(this.spelling.refresh(this.prose, work?.id ?? null, 0));
    });
  }

  protected focusProse(): void {
    this.prose?.focusCaret();
  }

  protected replaceSpelled(target: SpellingTarget, text: string): void {
    this.prose?.replaceSpelled(target, text);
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
        onEdit: () => this.practice.edited(),
        onSelection: () => undefined,
        onComment: () => undefined,
        spelling: {
          open: (target) => void this.menu()?.open(target),
          edited: (loaded) => {
            if (loaded) this.spelling.reset();
            else this.spelling.invalidate();
            this.menu()?.dismiss();
            this.revision.update((value) => value + 1);
          },
        },
      });
      this.prose = prose;
      this.shownIn = element;
      this.detach = this.practice.attach({ edits: () => prose.edits(), acknowledge: (edits) => prose.acknowledge(edits) });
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
