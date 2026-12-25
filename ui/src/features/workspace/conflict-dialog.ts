import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, input, output, viewChild } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es } from '../../copy/es';
import { type Shown, differing, shownBlocks } from '../../rules/blocks';
import { documentPhrase, ofPhrase } from '../../rules/outside-files';
import { outsideBody, outsideTitle } from '../../rules/phrases';
import { EditorBridge } from '../../state/editor-bridge';
import { WorkStore } from '../../state/work.store';
import { RichView } from './rich-view';

interface Versions {
  mine: Shown[];
  theirs: Shown[];
}

/** The question when another program changed the open branch while the author has text unsaved. */
@Component({
  selector: 'vv-conflict-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, NgTemplateOutlet, RichView],
  templateUrl: './conflict-dialog.html',
  styleUrl: './conflict-dialog.css',
})
export class ConflictDialog {
  readonly embedded = input(false);
  readonly resolved = output<void>();
  private readonly store = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly dialog = viewChild<string, ElementRef<HTMLKiDialogElement>>('dialog', { read: ElementRef });
  protected readonly copy = es.outside;
  private readonly view = this.store.current;
  protected readonly title = computed(() => {
    const view = this.view();
    if (!view) return '';
    const work = this.store.work();
    const document = work?.documents.find((one) => one.id === view.id);
    const short = work?.nodes.find((node) => node.id === view.id)?.short ?? view.label;
    return ofPhrase(outsideTitle(document ? documentPhrase(document.name, document.kind) : short));
  });
  protected readonly body = computed(() => {
    const view = this.view();
    const conflict = this.store.conflict();
    return view && conflict ? outsideBody(view.level, conflict.modifiedAt, this.store.keepsVersions()) : '';
  });

  /**
   * What differs between the author's text and the other program's version, when the question shows
   * it. It follows the question: when the file changes again, the newer version is what shows.
   */
  protected readonly versions = computed<Versions | 'unreadable' | null>(() => {
    const conflict = this.store.conflict();
    if (!conflict?.differences) return null;
    return conflict.theirs ? differing(shownBlocks(this.bridge.editor?.edits() ?? []), shownBlocks(conflict.theirs.blocks), (block) => block.text) : 'unreadable';
  });

  constructor() {
    afterNextRender(() => this.root.nativeElement.querySelector<HTMLElement>('ki-button')?.focus(), { injector: inject(Injector) });
  }

  protected async follow(): Promise<void> {
    await this.store.followOutside();
    if (!this.store.conflict()) this.resolved.emit();
  }

  protected async keep(): Promise<void> {
    await this.store.keepMine();
    if (!this.store.conflict()) this.resolved.emit();
  }

  protected askAgain(): void {
    if (this.store.conflict()) void this.dialog()?.nativeElement.show();
  }

  protected toggleDifferences(): void {
    this.store.showDifferences(this.store.conflict()?.differences !== true);
  }
}
