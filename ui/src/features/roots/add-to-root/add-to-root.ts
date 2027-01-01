import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { addToRoot as copy } from '../../../copy/add-to-root';
import { fill } from '../../../copy/es';
import type { AdditionOutcome } from '../../../engine/bindings';
import { AddToRoot } from '../../../state/roots/add-to-root.store';
import { EditorBridge } from '../../../state/writing/editor-bridge';
import { RootStore } from '../../../state/roots/root.store';
import { WorkStore } from '../../../state/writing/work.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { type Notice, Notices } from '../../../state/base/notices.store';
import { RootCard } from './card';
import { RootMarks } from './marks';
import { currentSelection, giveBack, letGo } from './selection';
import { SelectionOffer } from './selection-offer';

/** An addition that can still be taken back. */
interface Addition {
  readonly workId: string;
  readonly id: string;
  readonly rootId: string;
}

/**
 * «Añadir a una raíz» (P21) over the whole workspace: the card beside the selection, the notice that takes it back, the
 * marks in the margin of the part and the bar over a selection of the chat or the canon.
 */
@Component({
  selector: 'vv-add-to-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RootCard, RootMarks, SelectionOffer],
  template: `
    @if (store.request(); as request) {
      @for (one of [request]; track one) {
        <vv-root-card [request]="one" (added)="added($event.outcome, $event.open)" (closed)="close()" />
      }
    }
    <vv-selection-offer />
    <vv-root-marks [serial]="serial()" />
  `,
  styles: ':host { display: contents; }',
})
export class AddToRootHost {
  protected readonly store = inject(AddToRoot);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly bridge = inject(EditorBridge);
  private readonly notices = inject(Notices);
  /** The notice of the last addition. */
  private told: Notice | null = null;
  /** Goes up whenever what the roots keep changed from here. */
  protected readonly serial = signal(0);
  private readonly editsThen = signal(0);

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
      this.notices.act('second');
    }
  }

  /** ⌘Z is the root's while nothing was typed or opened since. */
  private undoable(): boolean {
    const offered = this.told?.second && this.notices.shown() === this.told;
    return Boolean(offered) && this.session.editSerial() === this.editsThen() && !this.store.request();
  }

  private openSelection(): void {
    const selection = currentSelection(this.roots, this.bridge);
    if (selection) void this.store.open(selection);
  }

  protected close(): void {
    this.store.close();
    giveBack(this.bridge);
  }

  protected added(outcome: AdditionOutcome & { kind: 'added' }, open: boolean): void {
    const workId = this.openWork.id();
    if (!workId) return;
    this.store.close();
    letGo(this.bridge);
    this.editsThen.set(this.session.editSerial());
    this.tell({ workId, id: outcome.id, rootId: outcome.rootId }, fill(copy.added, { name: outcome.name }));
    this.changed(outcome.rootId);
    if (open) void this.work.openMentionRoot(outcome.rootId);
  }

  private tell(addition: Addition, text: string): void {
    const action = { label: copy.open, run: () => void this.work.openMentionRoot(addition.rootId) };
    const second = { label: copy.undo, run: () => void this.undo(addition) };
    this.told = this.notices.say({ text, icon: 'check', action, second });
  }

  /** The places the root may go and the open page read the root again. */
  private changed(rootId: string): void {
    this.serial.update((serial) => serial + 1);
    if (this.roots.active() && this.roots.view()?.summary.id === rootId) void this.roots.open(rootId);
  }

  private async undo({ workId, id, rootId }: Addition): Promise<void> {
    try {
      if (await this.roots.savedFirst(rootId)) {
        await this.store.takeBack(workId, id);
        this.changed(rootId);
        return;
      }
    } catch {
      // Said below, as when the words of the root could not be saved first.
    }
    this.notices.say({ text: copy.undoFailed });
  }
}
