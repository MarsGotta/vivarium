import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ChatRootProposal, CloseRootProposal } from '../../engine/bindings';
import { CloseStore } from '../../state/review/close.store';
import { ChatStore } from '../../state/team/chat.store';
import { RootStore } from '../../state/roots/root.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';

/** One proposal as the strip shows it: the change, where it came from, and how to decide it. */
interface Strip {
  readonly key: string;
  readonly text: string;
  /** Where it comes from, who proposes it and what it will be. */
  readonly note: string;
  readonly draft: boolean;
  readonly field: string | null;
  readonly accept: () => Promise<void>;
  readonly reject: () => Promise<void>;
}

/**
 * What the AI proposed for this root and the author has not decided, as the root card draws it
 * (EstadosPropiedades «Propuesta de la IA»): the change under the field it touches, where it comes from, with
 * Aceptar and Descartar. Both go through the stores the chat card and the close use, so there is still one write path.
 */
@Component({
  selector: 'vv-root-proposals',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './root-proposals.html',
  styleUrl: './root-proposals.css',
})
export class RootProposals {
  /** The root. Empty while the card is a new root. */
  readonly rootId = input.required<string>();
  /** The field the strip sits in, or none for the proposals that change the root's text. */
  readonly field = input.required<string | null>();
  private readonly chat = inject(ChatStore);
  private readonly runs = inject(CloseStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  protected readonly copy = es.roots.proposals;
  protected readonly failed = signal(false);

  protected readonly strips = computed<Strip[]>(() => {
    const found = this.roots.proposals.hasValue() ? this.roots.proposals.value() : undefined;
    if (!found) return [];
    const { chat, close } = found;
    const all = [...chat.map((item) => this.fromChat(item)), ...close.map((item) => this.fromClose(item))];
    return all.filter((strip) => strip.field === this.field());
  });

  private fromChat(item: ChatRootProposal): Strip {
    const { proposal } = item;
    const workId = () => this.openWork.id() ?? '';
    return {
      key: proposal.id,
      text: proposal.replacement,
      note: this.noteOf(item.part, item.by, item.draft),
      draft: item.draft,
      field: proposal.field,
      accept: () => this.decide(() => this.chat.decideFor(workId(), item.conversationId, proposal.id,
        { kind: 'accept', shown: proposal, replacement: proposal.replacement })),
      reject: () => this.decide(() => this.chat.decideFor(workId(), item.conversationId, proposal.id, { kind: 'reject', reason: null })),
    };
  }

  private fromClose(item: CloseRootProposal): Strip {
    const { proposal } = item;
    const workId = () => this.openWork.id() ?? '';
    return {
      key: proposal.id,
      text: proposal.replacement,
      note: this.noteOf(item.branchId, proposal.by ?? '', item.draft),
      draft: item.draft,
      field: null,
      accept: () => this.decide(() => this.runs.decide(workId(), item.branchId, proposal.id, { kind: 'accept', edited: null })),
      reject: () => this.decide(() => this.runs.decide(workId(), item.branchId, proposal.id, { kind: 'reject', reason: null })),
    };
  }

  /** «de 1 (I) · Claude», with «quedará como borrador» when the part it comes from is not published. */
  private noteOf(part: string | null, by: string, draft: boolean): string {
    const node = this.openWork.work()?.nodes.find((one) => one.id === part);
    return [node ? fill(this.copy.from, { where: node.code }) : '', by, draft ? this.copy.draft : ''].filter(Boolean).join(' · ');
  }

  /** Decides as the chat or the close do, once what she typed is saved, and reads the root again. */
  private async decide(run: () => Promise<unknown>): Promise<void> {
    this.failed.set(false);
    const id = this.rootId();
    try {
      await this.work.enterRoots(async () => {
        await run();
        await this.roots.open(id);
      });
    } catch {
      this.failed.set(true);
    }
  }
}
