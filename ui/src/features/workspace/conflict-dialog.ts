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
  protected readonly versions = signal<Versions | 'unreadable' | null>(null);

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

  constructor() {
    afterNextRender(() => this.root.nativeElement.querySelector<HTMLElement>('ki-button')?.focus(), { injector: inject(Injector) });
  }

  protected follow(): void {
    void this.store.followOutside();
  }

  protected keep(): void {
    void this.store.keepMine();
  }

  protected async toggleDifferences(): Promise<void> {
    if (this.versions() !== null) {
      this.versions.set(null);
      return;
    }
    try {
      const theirs = await this.store.peekOutside();
      const mine = this.bridge.editor?.texts() ?? [];
      this.versions.set(theirs ? differing(mine, textsOf(theirs.blocks)) : 'unreadable');
    } catch {
      this.versions.set('unreadable');
    }
  }
}
