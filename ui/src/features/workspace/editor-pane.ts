import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  ElementRef,
  Injector,
  afterNextRender,
  computed,
  effect,
  inject,
  untracked,
  viewChild,
} from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { es } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import { badgeWord } from '../../rules/phrases';
import { EditorBridge } from '../../state/editor-bridge';
import { WorkStore } from '../../state/work.store';
import { ResumeSection } from './resume-section';

/**
 * The editor: the branch's title and status above its prose, which is edited in place, and above
 * them what opening the work offers to pick up, while it does.
 */
@Component({
  selector: 'vv-editor-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, ResumeSection],
  templateUrl: './editor-pane.html',
  styleUrl: './editor-pane.css',
})
export class EditorPane {
  private readonly store = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly injector = inject(Injector);
  private readonly host = viewChild.required<ElementRef<HTMLElement>>('host');
  private prose: ProseEditor | null = null;
  private focused = 0;

  protected readonly view = this.store.current;
  protected readonly resuming = computed(() => this.store.resume() !== null);
  protected readonly badge = computed(() => {
    const view = this.view();
    return view ? badgeWord(view.status, view.level) : null;
  });

  constructor() {
    afterNextRender(() => this.start());
    effect(() => {
      const serial = this.store.focusSerial();
      untracked(() => this.focusOn(serial));
    });
    inject(DestroyRef).onDestroy(() => this.stop());
  }

  private start(): void {
    this.prose = new ProseEditor({
      element: this.host().nativeElement,
      label: es.editor.label,
      placeholder: es.editor.placeholder,
      onEdit: () => this.store.edited(),
    });
    this.bridge.editor = this.prose;
    const loaded = this.store.loaded();
    if (loaded) this.prose.load(loaded.view.blocks);
  }

  private stop(): void {
    this.bridge.editor = null;
    this.prose?.destroy();
    this.prose = null;
  }

  private focusOn(serial: number): void {
    if (serial <= this.focused) return;
    this.focused = serial;
    afterNextRender(() => this.prose?.focus(), { injector: this.injector });
  }
}
