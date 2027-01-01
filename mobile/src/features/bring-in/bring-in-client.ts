// How the phone brings a folder in: it copies the picked folder and reads it itself, and asks the Mac every other step, trying its
// addresses in order. A Mac that does not answer is `away`, and the copy stays to travel later. The channel is the Rust bridge's;
// here it is a port, so Jest runs it.
import type { BringInCall, Migration, MigrationOffer } from '@engine/bindings';

import { refusedSync } from '../team/ai-client';
import { type LinkParts, type LinkSource } from '../phone/link';
import { parseReply, type BringInReply, type CopiedFolder } from './bring-in';
import { problemOfError } from '../phone/link';

/** What the Rust bridge's `Space` offers for this (`crates/mobile/src/bring_in.rs`). */
export interface BringInSpace {
  bringInCopy(source: string, shownAs: string): Promise<string>;
  bringInOffers(): string;
  bringInView(folder: string): string;
  broughtFrom(): string;
  bringInAsk(link: LinkParts, callJson: string, syncFirst: boolean): Promise<string>;
}

/** A step for the Mac, as the engine takes it. */
export type { BringInCall } from '@engine/bindings';

export type Answer = { readonly kind: 'reply'; readonly reply: BringInReply } | { readonly kind: 'away' };

export class BringInClient {
  /** What the last failed try said, for a journey to read back; the screens never show it. */
  lastError: string | null = null;

  constructor(
    private readonly space: BringInSpace,
    private readonly links: LinkSource,
  ) {}

  async copy(source: string, shownAs: string): Promise<CopiedFolder> {
    return JSON.parse(await this.space.bringInCopy(source, shownAs)) as CopiedFolder;
  }

  /** The folders of this phone's space that wait to be brought in. */
  offers(): MigrationOffer[] {
    return JSON.parse(this.space.bringInOffers()) as MigrationOffer[];
  }

  /** What the phone reads of a folder itself, writing nothing; null when it is not there. */
  local(folder: string): Migration | null {
    try {
      return JSON.parse(this.space.bringInView(folder)) as Migration;
    } catch {
      return null;
    }
  }

  /** Where each copied folder came from, as the screen names it. */
  from(): Readonly<Record<string, string>> {
    try {
      return JSON.parse(this.space.broughtFrom()) as Record<string, string>;
    } catch {
      return {};
    }
  }

  /** One step of the Mac; `away` when no address answers. */
  async ask(call: BringInCall, syncFirst: boolean): Promise<Answer> {
    const options = await this.links();
    if (!options) return { kind: 'away' };
    for (const link of options) {
      try {
        return { kind: 'reply', reply: await this.space.bringInAsk(link, JSON.stringify(call), syncFirst).then(parseReply, refusedSync) };
      } catch (error) {
        this.lastError = String(error);
        if (problemOfError(error) !== 'unreachable') return { kind: 'away' };
      }
    }
    return { kind: 'away' };
  }
}
