// How the phone meets a Mac it remembers: Bonjour first, then the remembered ways, the wifi before Tailscale; the first that answers
// decides the state. Pure but for the two things it is given, so Jest can play both.
import { attemptsFor, readingOf, type Attempt, type FoundMac, type HelloOutcome, type LinkReading, type SavedMac } from './link';

export interface Meeting {
  /** The Macs Bonjour finds that answer as the remembered one. */
  readonly discover: (fingerprint: string) => Promise<FoundMac[]>;
  /** One `hello` through one attempt's addresses. */
  readonly hello: (mac: SavedMac, attempt: Attempt) => Promise<HelloOutcome>;
  /** The id of the Mac's author space the phone holds, once it has met one. */
  readonly held?: string | null;
}

export interface Met {
  readonly reading: LinkReading;
  /** The Mac with the port and addresses that just worked, when they differ from what was remembered. */
  readonly updated: SavedMac | null;
}

/** Which of two failed tries says more about the Mac: one that was slow is there, and something else at its address is not it. */
const says = (outcome: HelloOutcome): number => (outcome.kind === 'slow' ? 2 : outcome.kind === 'wrongMac' ? 1 : 0);

export async function meet(saved: SavedMac, meeting: Meeting): Promise<Met> {
  const found = await meeting.discover(saved.fingerprint).catch((): FoundMac[] => []);
  let failed: HelloOutcome = { kind: 'unreachable' };
  for (const attempt of attemptsFor(saved, found)) {
    const outcome = await meeting.hello(saved, attempt);
    if (outcome.kind === 'answered') {
      const known = new Set(saved.addresses);
      const fresh = attempt.addresses.filter((address) => !known.has(address));
      const changed = attempt.port !== saved.port || fresh.length > 0;
      return {
        reading: readingOf(outcome, meeting.held),
        updated: changed ? { ...saved, name: outcome.facts.name, port: attempt.port, addresses: [...attempt.addresses, ...saved.addresses.filter((a) => !attempt.addresses.includes(a))] } : null,
      };
    }
    // Bonjour only hints: something else may answer at an address it gave, and that says nothing about the others. Only the pinned
    // Mac itself can say that it no longer knows the phone or that it has another version (the channel reports them only after the
    // pinned certificate matched).
    if (outcome.kind === 'notPaired' || outcome.kind === 'version') return { reading: readingOf(outcome), updated: null };
    if (says(outcome) >= says(failed)) failed = outcome;
  }
  return { reading: readingOf(failed), updated: null };
}
