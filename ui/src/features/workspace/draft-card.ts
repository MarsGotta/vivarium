import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterNextRender, computed, effect, inject, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { groupMentions } from '../../editor/mention-marks';
import { ProseEditor } from '../../editor/prose-editor';
import type { DraftVersion } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { DraftStore } from '../../state/draft.store';
import { WorkStore } from '../../state/work.store';

@Component({
  selector: 'vv-draft-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './draft-card.html',
  styleUrl: './draft-card.css',
})
export class DraftCard {
  protected readonly drafts = inject(DraftStore);
  private readonly work = inject(WorkStore);
  private readonly engine = inject(Engine);
  private readonly host = viewChild.required<ElementRef<HTMLElement>>('host');
  private readonly destroy = inject(DestroyRef);
  private editor: ProseEditor | null = null;
  private showing: string | null = null;
  private mentionRequest = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private readonly ready = signal(false);
  protected readonly copy = es.drafts;
  /** Who wrote the draft: Codex when it did, Claude otherwise (the versions kept before the choice existed). */
  protected title(model: 'claude' | 'codex' | null): string {
    return fill(this.copy.model, { model: es.settings.modelNames[model ?? 'claude'] });
  }

  protected readonly versionLabel = computed(() => fill(this.copy.version, {
    current: String(this.drafts.activeIndex() + 1), total: String(this.drafts.versions().length),
  }));
  protected readonly disabled = computed(() => this.drafts.busy() || this.drafts.changing() || this.work.editorBusy());
  protected readonly hasText = signal(false);

  constructor() {
    afterNextRender(() => this.start());
    effect(() => {
      const shown = this.drafts.active();
      if (shown && this.ready() && shown.id !== this.showing) this.load(shown);
    });
    effect(() => this.editor?.setEditable(!this.disabled()));
    this.destroy.onDestroy(() => {
      clearTimeout(this.timer);
      this.editor?.destroy();
    });
  }

  private start(): void {
    this.editor = new ProseEditor({
      element: this.host().nativeElement,
      label: this.copy.label,
      placeholder: '',
      blocks: false,
      onEdit: () => this.edited(),
      onSelection: () => undefined,
      onComment: () => undefined,
      mentionsChanged: () => this.markMentions(),
    });
    this.editor.setEditable(!this.disabled());
    this.ready.set(true);
  }

  private load(shown: DraftVersion): void {
    this.showing = shown.id;
    this.editor?.load(shown.paragraphs.map((runs, index) => ({ kind: 'paragraph', runs, id: `draft-${index}` })));
    this.hasText.set(shown.paragraphs.some((runs) => runs.some((run) => run.text.trim())));
    this.markMentions();
  }

  private edited(): void {
    if (!this.showing || !this.editor) return;
    const paragraphs = this.editor.edits().flatMap((edit) => edit.kind === 'paragraph' ? [edit.runs] : []);
    this.hasText.set(paragraphs.some((runs) => runs.some((run) => run.text.trim())));
    this.drafts.edited(this.showing, paragraphs);
  }

  private markMentions(): void {
    clearTimeout(this.timer);
    const request = ++this.mentionRequest;
    this.timer = setTimeout(() => void this.refreshMentions(request), 70);
  }

  private async refreshMentions(request: number): Promise<void> {
    const workId = this.work.work()?.id;
    const branchId = this.work.current()?.id;
    if (!workId || !branchId || !this.editor) return;
    const marks = await this.engine.branchMentions(workId, branchId, this.editor.mentionParagraphs()).catch(() => []);
    if (!this.destroy.destroyed && request === this.mentionRequest) this.editor.showMentions(groupMentions(marks));
  }

  protected step(offset: number): void {
    const version = this.drafts.versions()[this.drafts.activeIndex() + offset];
    if (version) void this.drafts.restore(version.id);
  }
}
