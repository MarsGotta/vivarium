import { Injectable, inject } from '@angular/core';
import type { EdgeOrigin, LinkRepairText } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { RootStore } from './root.store';

/** A link of a root that leads to a missing file, and the root it should lead to. */
export interface LinkRepairChoice {
  readonly owner: string;
  readonly broken: string;
  readonly newRoot: string;
}

/** The connections one root writes about another, changed from outside its page: a line of the map, or Salud's «Arreglar». */
@Injectable({ providedIn: 'root' })
export class RootLinksStore {
  private readonly engine = inject(Engine);
  private readonly roots = inject(RootStore);

  /** The words on a line: a relationship keeps them in its file, a link in the root it starts from. */
  async relabel(workId: string, origin: EdgeOrigin, words: string): Promise<void> {
    if (origin.kind === 'relationship') await this.engine.changeRelationLabel(workId, origin.rootId, words);
    else if (origin.to) await this.engine.changeLink(workId, this.linkOf(origin, origin.to), { to: null, label: words });
  }

  /**
   * Puts `next` where `old` was at one end of the line. A link that starts somewhere else is written there and then taken from
   * here: false when only the first could be done, and the link stays in both.
   */
  async changeEnd(workId: string, origin: EdgeOrigin, old: string, next: string): Promise<boolean> {
    if (origin.kind === 'relationship') {
      await this.engine.changeRelationEnd(workId, origin.rootId, old, next);
    } else if (origin.to && old === origin.to) {
      await this.engine.changeLink(workId, this.linkOf(origin, origin.to), { to: next, label: null });
    } else if (origin.to) {
      await this.engine.addLink(workId, next, origin.to, origin.label ?? '');
      return this.engine.removeLink(workId, this.linkOf(origin, origin.to)).then(() => true, () => false);
    }
    return true;
  }

  async remove(workId: string, origin: EdgeOrigin): Promise<void> {
    if (origin.to) await this.engine.removeLink(workId, this.linkOf(origin, origin.to));
  }

  /** The map stops drawing a link in a root's text; the text keeps it. */
  async hide(workId: string, origin: EdgeOrigin): Promise<void> {
    if (origin.to) await this.engine.hideTextLink(workId, origin.rootId, origin.to);
  }

  async dismiss(workId: string, origin: EdgeOrigin): Promise<void> {
    if (origin.to) await this.engine.dismissSuggestion(workId, origin.rootId, origin.to);
  }

  /** What a repair would write, without writing it. */
  preview(workId: string, choice: LinkRepairChoice): Promise<LinkRepairText[]> {
    return this.engine.repairLink(workId, choice, false);
  }

  /** Writes the repair over what she wrote in the root, saved first. False when it could not be saved: nothing is repaired. */
  async repair(workId: string, choice: LinkRepairChoice): Promise<boolean> {
    if (!(await this.roots.savedFirst(choice.owner))) return false;
    await this.engine.repairLink(workId, choice, true);
    return true;
  }

  private linkOf(origin: EdgeOrigin, to: string): { owner: string; to: string; label: string } {
    return { owner: origin.rootId, to, label: origin.label ?? '' };
  }
}
