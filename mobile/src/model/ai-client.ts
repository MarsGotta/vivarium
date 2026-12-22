// How the phone asks its Mac for the AI: what she asks is kept first (so that nothing she wrote is lost), the Mac is tried at its
// addresses in order, and the request leaves the queue only when the Mac says it took it. The Mac knows each request by its id, so one
// whose answer was lost is asked again and never runs twice. The channel is the Rust bridge's; here it is a port, so Jest runs it.
import { problemOfError, refusalOf } from './link';
import { parseQueue, parseReply, type AiReply, type Queued } from './ai';

/** What the Rust bridge's `Space` offers for this (`crates/mobile/src/ai.rs`). */
export interface AiSpace {
  aiQueue(): string;
  aiEnqueue(callJson: string, branchId: string): string;
  aiDequeue(id: string, again: boolean): void;
  aiFlush(link: LinkParts): Promise<string>;
  aiAsk(link: LinkParts, callJson: string, syncFirst: boolean): Promise<string>;
}

/** The record of the bridge that says how to reach the Mac (`MacLink`). */
export interface LinkParts {
  keyDer: ArrayBuffer;
  certificateDer: ArrayBuffer;
  fingerprint: string;
  port: number;
  addresses: string[];
  deviceName: string;
}

/** Where the Mac may be, in the order to try. */
export type LinkSource = () => Promise<readonly LinkParts[] | null>;

export interface Flushed {
  readonly sent: readonly { readonly id: string; readonly conversationId: string; readonly workId: string; readonly branchId: string }[];
  readonly waiting: number;
  readonly busy: boolean;
}

export type Submitted =
  /** The Mac took it and started it. */
  | { readonly kind: 'sent'; readonly item: Queued; readonly conversationId: string }
  /** It waits in the queue, with its state. */
  | { readonly kind: 'waiting'; readonly item: Queued };

export type Asked = { readonly kind: 'reply'; readonly reply: AiReply } | { readonly kind: 'away' };

/** The phone's own id for a request that changes something on the Mac, which the Mac carries out once. */
export const newRequestId = (): string => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;

/** The answer of a Mac that did not take the sync a step needs. */
export function refusedSync(error: unknown): { readonly type: 'refused'; readonly reason: string; readonly detail: string } {
  const reason = refusalOf(error);
  if (reason === null) throw error;
  return { type: 'refused', reason, detail: '' };
}

export class AiClient {
  /** What the last failed try said, for a journey to read back; the screens never show it. */
  lastError: string | null = null;

  constructor(
    private readonly space: AiSpace,
    private readonly links: LinkSource,
  ) {}

  queue(): Queued[] {
    return parseQueue(this.space.aiQueue());
  }

  discard(id: string): void {
    this.space.aiDequeue(id, false);
  }

  askAgain(id: string): void {
    this.space.aiDequeue(id, true);
  }

  /** Keeps what she asked, then tries the Mac once. Nothing she wrote is lost if the Mac does not answer. */
  async submit(callJson: string, branchId: string): Promise<Submitted> {
    const item = JSON.parse(this.space.aiEnqueue(callJson, branchId)) as Queued;
    const flushed = await this.flush();
    const mine = flushed?.sent.find((sent) => sent.id === item.id);
    return mine ? { kind: 'sent', item, conversationId: mine.conversationId } : { kind: 'waiting', item: this.queue().find((queued) => queued.id === item.id) ?? item };
  }

  /** Sends what waits, if the Mac can be reached; null when it cannot. */
  async flush(): Promise<Flushed | null> {
    return this.through((link) => this.space.aiFlush(link).then((text) => JSON.parse(text) as Flushed));
  }

  /** One step that is not kept: following a run, reading, deciding. `away` when no address answers. A Mac that is there and does not
   * take the sync before it is not away: its reason is the answer. */
  async ask(callJson: string, syncFirst: boolean): Promise<Asked> {
    const reply = await this.through((link) => this.space.aiAsk(link, callJson, syncFirst).then(parseReply, refusedSync));
    return reply ? { kind: 'reply', reply } : { kind: 'away' };
  }

  /** Tries each address of the Mac; only a Mac that does not answer sends the next try, anything else is the answer. */
  private async through<T>(call: (link: LinkParts) => Promise<T>): Promise<T | null> {
    const options = await this.links();
    if (!options) return null;
    for (const link of options) {
      try {
        return await call(link);
      } catch (error) {
        this.lastError = String(error);
        if (problemOfError(error) !== 'unreachable') return null;
      }
    }
    return null;
  }
}
