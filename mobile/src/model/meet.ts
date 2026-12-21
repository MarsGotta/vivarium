// How the phone meets a Mac it remembers: Bonjour first, then the remembered ways, the wifi before Tailscale; the first that answers
// decides the state. Pure but for the two things it is given, so Jest can play both.
import { attemptsFor, readingOf, type Attempt, type FoundMac, type HelloOutcome, type LinkReading, type SavedMac } from './link';

export interface Meeting {
  /** The Macs Bonjour finds that answer as the remembered one. */
  readonly discover: (fingerprint: string) => Promise<FoundMac[]>;
  /** One `hello` through one attempt's addresses. */
  readonly hello: (mac: SavedMac, attempt: Attempt) => Promise<HelloOutcome>;
}

export interface Met {
  readonly reading: LinkReading;
  /** The Mac with the port and addresses that just worked, when they differ from what was remembered. */
  readonly updated: SavedMac | null;
}

export async function meet(saved: SavedMac, meeting: Meeting): Promise<Met> {
  const found = await meeting.discover(saved.fingerprint).catch((): FoundMac[] => []);
  let outcome: HelloOutcome = { kind: 'unreachable' };
  let impostor = false;
  for (const attempt of attemptsFor(saved, found)) {
    outcome = await meeting.hello(saved, attempt);
    if (outcome.kind === 'answered') {
      const known = new Set(saved.addresses);
      const fresh = attempt.addresses.filter((address) => !known.has(address));
      const changed = attempt.port !== saved.port || fresh.length > 0;
      return {
        reading: readingOf(outcome),
        updated: changed ? { ...saved, name: outcome.facts.name, port: attempt.port, addresses: [...attempt.addresses, ...saved.addresses.filter((a) => !attempt.addresses.includes(a))] } : null,
      };
    }
    // Bonjour only hints: something else may answer at an address it gave, and that says nothing about the others. Only the pinned
    // Mac itself can say it no longer knows the phone (the channel reports `notPaired` only after the pinned certificate matched).
    if (outcome.kind === 'notPaired') break;
    impostor ||= outcome.kind === 'wrongMac';
  }
  return { reading: readingOf(outcome.kind === 'unreachable' && impostor ? { kind: 'wrongMac' } : outcome), updated: null };
}
