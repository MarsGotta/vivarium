import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, computed, effect, inject, input, untracked, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import { PracticeStore } from '../../state/practice.store';
import { SpaceStore } from '../../state/space.store';

/**
 * The practice guide and its log, as documents of the author space: written in the editor of every document, with real
 * headings and no Markdown to read, and saved as the author pauses. With a work open it stands in the centre of the
 * workspace (the lateral and the bar stay); from the library it takes the window with a bar of its own.
 */
@Component({
  selector: 'vv-practice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './practice.html',
  styleUrl: './practice.css',
  host: { '[class.vv-window]': '!framed()', '[class.framed]': 'framed()', '(keydown.escape)': 'practice.hide()' },
})
export class PracticeScreen {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly practice = inject(PracticeStore);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.practice;
  private readonly host = viewChild<ElementRef<HTMLElement>>('host');
  private prose: ProseEditor | null = null;
  private shownIn: HTMLElement | null = null;
  private detach: (() => void) | null = null;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  protected readonly isLog = computed(() => this.practice.document() === 'practiceLog');
  protected readonly title = computed(() => (this.isLog() ? this.copy.log : this.copy.guide));

  constructor() {
    inject(DestroyRef).onDestroy(() => this.stop());
    // The editor is built where the document stands, and shows its blocks again each time the document is read.
    effect(() => {
      const element = this.host()?.nativeElement ?? null;
      this.practice.loadSerial();
      untracked(() => this.show(element));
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
        onEdit: () => this.practice.edited(),
        onSelection: () => undefined,
        onComment: () => undefined,
      });
      this.prose = prose;
      this.shownIn = element;
      this.detach = this.practice.attach({ edits: () => prose.edits(), acknowledge: (edits) => prose.acknowledge(edits) });
    }
    this.prose.load(view.blocks);
  }

  private stop(): void {
    this.detach?.();
    this.detach = null;
    this.prose?.destroy();
    this.prose = null;
    this.shownIn = null;
  }
}
