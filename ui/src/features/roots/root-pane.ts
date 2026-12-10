import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, inject, untracked, viewChild } from '@angular/core';
import { KiAlert, KiBadge, KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import { RootStore } from '../../state/root.store';
import { RootFields } from './root-fields';
import { RootMentions } from './root-mentions';

@Component({
  selector: 'vv-root-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiBadge, KiButton, KiIcon, KiIconButton, KiTooltip, RootFields, RootMentions],
  templateUrl: './root-pane.html',
  styleUrl: './root-pane.css',
})
export class RootPane {
  protected readonly roots = inject(RootStore);
  protected readonly copy = es.roots;
  protected readonly kit = computed(() => this.roots.kitName());
  private readonly prose = viewChild<ElementRef<HTMLElement>>('prose');
  private readonly nameInput = viewChild<ElementRef<HTMLInputElement>>('nameInput');
  protected readonly eyebrow = computed(() => {
    const type = this.roots.type()?.label ?? this.roots.view()?.summary.typeId;
    if (!type) return this.copy.noType;
    return this.roots.draft() ? fill(this.copy.template, { type, kit: this.kit() }) : fill(this.copy.type, { type });
  });
  protected readonly badge = computed(() => {
    if (this.roots.draft()) return this.copy.draft;
    const status = this.roots.view()?.status;
    if (status === 'stable') return this.copy.firm;
    if (status === 'draft') return this.copy.draft;
    if (status === 'deprecated') return this.copy.deprecated;
    return status || null;
  });

  constructor() {
    effect((cleanup) => {
      const element = this.prose()?.nativeElement;
      const blocks = this.roots.loaded();
      if (!element || !blocks) return;
      const editor = new ProseEditor({
        element,
        label: this.copy.prose,
        placeholder: untracked(this.roots.type)?.proseHint ?? es.editor.placeholder,
        onEdit: () => this.roots.changeProse(),
        // A root's free text takes no comments yet: comments are anchored to branches.
        onSelection: () => undefined,
        onComment: () => undefined,
      });
      editor.load(blocks);
      editor.setEditable(!untracked(this.roots.busy));
      this.roots.editor = editor;
      cleanup(() => {
        if (this.roots.editor === editor) this.roots.editor = null;
        editor.destroy();
      });
    });
    effect(() => {
      const busy = this.roots.busy();
      this.roots.editor?.setEditable(!busy);
    });
    effect(() => this.nameInput()?.nativeElement.focus());
  }

  protected async create(event: Event): Promise<void> {
    event.preventDefault();
    await this.roots.create();
  }

  protected retry(): void {
    void this.roots.flush();
  }
}
