import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { agree, es } from '../../copy/es';
import { differing, textsOf } from '../../rules/blocks';
import { outsideBody, outsideTitle } from '../../rules/phrases';
import { EditorBridge } from '../../state/editor-bridge';
import { WorkStore } from '../../state/work.store';

interface Versions {
  mine: string[];
  theirs: string[];
}

/** The question when another program changed the open branch while the author has text unsaved. */
@Component({
  selector: 'vv-conflict-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './conflict-dialog.html',
  styleUrl: './conflict-dialog.css',
})
export class ConflictDialog {
  private readonly store = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly copy = es.outside;
  private readonly differences = signal(false);
  private readonly mine = signal<string[]>([]);

  private readonly view = this.store.current;
  private readonly gender = computed(() => this.view()?.level.gender ?? 'feminine');
  protected readonly title = computed(() => {
    const view = this.view();
    return view ? outsideTitle(view.label, view.level) : '';
  });
  protected readonly body = computed(() => {
    const view = this.view();
    const conflict = this.store.conflict();
    return view && conflict ? outsideBody(view.level, conflict.modifiedAt) : '';
  });
  protected readonly followLabel = computed(() => agree(es.outside.followOutside, this.gender()));
  protected readonly keepLabel = computed(() => agree(es.outside.keepMine, this.gender()));
  protected readonly mineLabel = computed(() => agree(es.outside.mineColumn, this.gender()));

  /**
   * What differs between the author's text and the other program's version, when the author asked to
   * see it. It follows the question: when the file changes again, the newer version is what shows.
   */
  protected readonly versions = computed<Versions | 'unreadable' | null>(() => {
    if (!this.differences()) return null;
    const theirs = this.store.conflict()?.theirs;
    return theirs ? differing(this.mine(), textsOf(theirs.blocks)) : 'unreadable';
  });

  constructor() {
    afterNextRender(() => this.root.nativeElement.querySelector<HTMLElement>('ki-button')?.focus(), { injector: inject(Injector) });
  }

  protected follow(): void {
    void this.store.followOutside();
  }

  protected keep(): void {
    void this.store.keepMine();
  }

  protected toggleDifferences(): void {
    if (this.differences()) {
      this.differences.set(false);
      return;
    }
    this.mine.set(this.bridge.editor?.texts() ?? []);
    this.differences.set(true);
  }
}
