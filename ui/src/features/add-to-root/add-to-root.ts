import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { Engine } from '../../engine/engine.service';
import { addToRoot as copy } from '../../copy/add-to-root';
import { fill } from '../../copy/es';
import type { AdditionOutcome } from '../../engine/bindings';
import { AddToRoot } from '../../state/add-to-root.store';
import { EditorBridge } from '../../state/editor-bridge';
import { WorkStore } from '../../state/work.store';
import { Toast } from '../../shared/toast';
import { RootCard } from './card';
import { RootMarks } from './marks';
import { currentSelection, giveBack, letGo } from './selection';
import { SelectionOffer } from './selection-offer';

/** What was just kept, while it can still be taken back. */
interface Done {
  readonly workId: string;
  /** The addition to take back; none when only a notice is left. */
  readonly id: string | null;
  readonly rootId: string;
  readonly text: string;
}

/** How long the notice stays. */
const NOTICE_MS = 10_000;

/**
 * «Añadir a una raíz» (P21) over the whole workspace: the card beside the selection, the notice that takes it back, the
 * marks in the margin of the part and the bar over a selection of the chat or the canon.
 */
@Component({
  selector: 'vv-add-to-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RootCard, RootMarks, SelectionOffer, Toast],
  template: `
    @if (store.request(); as request) {
      @for (one of [request]; track one) {
        <vv-root-card [request]="one" (added)="added($event.outcome, $event.open)" (closed)="close()" />
      }
    }
    <vv-selection-offer />
    <vv-root-marks [serial]="serial()" />
    <vv-toast [text]="done()?.text ?? null" icon="check" [action]="done()?.id ? copy.open : null" [second]="done()?.id ? copy.undo : null"
      (acted)="open()" (secondActed)="undo()" />
  `,
  styles: ':host { display: contents; }',
})
export class AddToRootHost {
  protected readonly store = inject(AddToRoot);
  private readonly work = inject(WorkStore);
  private readonly engine = inject(Engine);
  private readonly bridge = inject(EditorBridge);
  protected readonly copy = copy;
  protected readonly done = signal<Done | null>(null);
  /** Goes up whenever what the roots keep changed from here. */
  protected readonly serial = signal(0);
  private readonly editsThen = signal(0);
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    // Before the editor sees them: ⌘Z right after adding is the root's, never an earlier change of her text.
    const keys = (event: KeyboardEvent): void => this.shortcut(event);
    document.addEventListener('keydown', keys, true);
    inject(DestroyRef).onDestroy(() => document.removeEventListener('keydown', keys, true));
  }

  /** ⇧⌘A adds the selection; ⌘Z right after adding takes it back, root included. */
  private shortcut(event: KeyboardEvent): void {
    if (!event.metaKey || event.ctrlKey || event.altKey) return;
    const key = event.key.toLowerCase();
    if (key === 'a' && event.shiftKey) {
      event.preventDefault();
      this.openSelection();
    } else if (key === 'z' && !event.shiftKey && this.undoable()) {
      event.preventDefault();
      event.stopPropagation();
      void this.undo();
    }
  }

  /** ⌘Z is the root's while nothing was typed or opened since. */
  private undoable(): boolean {
    return Boolean(this.done()?.id) && this.work.editSerial() === this.editsThen() && !this.store.request();
  }

  private openSelection(): void {
    const selection = currentSelection(this.work, this.bridge);
    if (selection) void this.store.open(selection);
  }

  protected close(): void {
    this.store.close();
    giveBack(this.bridge);
  }

  protected added(outcome: AdditionOutcome & { kind: 'added' }, open: boolean): void {
    const workId = this.work.work()?.id;
    if (!workId) return;
    this.store.close();
    letGo(this.bridge);
    this.editsThen.set(this.work.editSerial());
    this.notice({ workId, id: outcome.id, rootId: outcome.rootId, text: fill(copy.added, { name: outcome.name }) });
    this.changed(outcome.rootId);
    if (open) void this.work.openMentionRoot(outcome.rootId);
  }

  private notice(done: Done): void {
    this.done.set(done);
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.done.set(null), NOTICE_MS);
  }

  /** The lists and the open page read the root again. */
  private changed(rootId: string): void {
    this.serial.update((serial) => serial + 1);
    this.work.roots.catalogue.reload();
    if (this.work.roots.active() && this.work.roots.view()?.summary.id === rootId) void this.work.roots.open(rootId);
  }

  protected open(): void {
    const done = this.done();
    if (!done) return;
    this.done.set(null);
    void this.work.openMentionRoot(done.rootId);
  }

  protected async undo(): Promise<void> {
    const done = this.done();
    if (!done?.id) return;
    this.done.set(null);
    try {
      await this.engine.undoAddition(done.workId, done.id);
      this.changed(done.rootId);
    } catch {
      this.notice({ ...done, id: null, text: copy.undoFailed });
    }
  }
}
