// The phone's side of the hub as one piece of state: the Mac it paired with, how they stand, and what the Mac said about Claude and
// Codex. Pairing and meeting go through the Rust bridge; the key never leaves the Keychain except to be handed to it.
import * as Device from 'expo-device';
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { checkPairingCode, confirmationDigits, helloMac, newDeviceIdentity, pairWithMac } from 'vivarium-bridge';

import { problemOfError, parsePairingCode, readingOf, routeOf, type HelloOutcome, type LinkState, type MacFacts, type PairProblem, type SavedMac } from './link';
import { meet } from './meet';
import { gaveUp, noticed } from '../../platform/record';
import { discoverMac } from './discovery';
import { keepKeys, keepMac, readKeys, readMac, type Keys } from './keep';
import { useSpace } from '../../space/space-context';

export type PairResult = { readonly ok: true } | { readonly ok: false; readonly problem: PairProblem };

interface Hub {
  readonly mac: SavedMac | null;
  readonly state: LinkState;
  readonly facts: MacFacts | null;
  /** Pairs with the Mac a scanned code describes. */
  readonly pair: (text: string, onCode?: (digits: string) => void) => Promise<PairResult>;
  /** Meets the remembered Mac again. */
  readonly refresh: (quietly?: boolean) => Promise<void>;
}

const HubContext = createContext<Hub>({
  mac: null,
  state: { kind: 'none' },
  facts: null,
  pair: () => Promise.resolve({ ok: false, problem: 'failed' }),
  refresh: () => Promise.resolve(),
});

export const useHub = (): Hub => useContext(HubContext);

export const deviceName = (): string => Device.deviceName ?? Device.modelName ?? 'iPhone';

export async function ownKeys(): Promise<Keys> {
  const kept = await readKeys();
  if (kept) return kept;
  const made = newDeviceIdentity(deviceName());
  const keys: Keys = { keyDer: made.keyDer, certificateDer: made.certificateDer, fingerprint: made.fingerprint };
  await keepKeys(keys);
  return keys;
}

export async function helloThrough(keys: Keys, mac: SavedMac, attempt: { port: number; addresses: readonly string[] }): Promise<HelloOutcome> {
  try {
    const status = await noticed('helloMac', [], () => helloMac(keys.keyDer, keys.certificateDer, mac.fingerprint, attempt.port, [...attempt.addresses]));
    const route = routeOf(status.via) ?? 'wifi';
    const facts = { name: status.name, claude: status.known ? status.claude : null, codex: status.known ? status.codex : null, space: status.space ?? null };
    return { kind: 'answered', route, facts };
  } catch (error) {
    const problem = problemOfError(error);
    if (problem === 'wrongMac') return { kind: 'wrongMac' };
    if (problem === 'refused') return { kind: 'notPaired' };
    if (problem === 'otherVersion') return { kind: 'version' };
    if (problem === 'slow') return { kind: 'slow' };
    return { kind: 'unreachable' };
  }
}

const sameLink = (one: LinkState, other: LinkState): boolean =>
  one.kind === other.kind && (one.kind !== 'connected' || other.kind !== 'connected' || one.route === other.route);

export function HubProvider({ children }: { children: ReactNode }) {
  const [mac, setMac] = useState<SavedMac | null>(null);
  const [state, setState] = useState<LinkState>({ kind: 'none' });
  const [facts, setFacts] = useState<MacFacts | null>(null);
  const { space } = useSpace();
  // Read each time the Mac is met: the first sync is what gives the phone the id.
  const held = useCallback((): string | null => {
    try {
      return space?.linkedSpace() ?? null;
    } catch {
      return null;
    }
  }, [space]);
  const meeting = useRef(false);
  // One more each time she pairs: what a meeting with the Mac of before says is nothing by then.
  const pairings = useRef(0);

  // `quietly` leaves what the screens say of the Mac until there is something new to say.
  const refreshFor = useCallback(async (saved: SavedMac | null, quietly = false) => {
    if (!saved) {
      setState({ kind: 'none' });
      setFacts(null);
      return;
    }
    if (meeting.current) return;
    meeting.current = true;
    const pairing = pairings.current;
    if (!quietly) setState({ kind: 'checking' });
    try {
      const keys = await ownKeys();
      const met = await meet(saved, { discover: discoverMac, hello: (known, attempt) => helloThrough(keys, known, attempt), held: held() });
      if (pairing !== pairings.current) return;
      setState((was) => (sameLink(was, met.reading.state) ? was : met.reading.state));
      setFacts(met.reading.facts);
      if (met.updated) {
        await keepMac(met.updated);
        setMac(met.updated);
      }
    } catch {
      gaveUp('mac-meet');
      if (pairing === pairings.current) setState({ kind: 'offline' });
    } finally {
      meeting.current = false;
    }
  }, [held]);

  useEffect(() => {
    void readMac().then((saved) => {
      setMac(saved);
      return refreshFor(saved);
    });
  }, [refreshFor]);

  const pair = useCallback(
    async (text: string, onCode?: (digits: string) => void): Promise<PairResult> => {
      const reading = parsePairingCode(text);
      if (!reading.ok) return { ok: false, problem: reading.problem };
      try {
        checkPairingCode(text);
        const keys = await ownKeys();
        // The Mac shows the same six digits and waits for the author to say yes; this call returns when she has.
        onCode?.(confirmationDigits(keys.certificateDer, text));
        const linked = await noticed('pairWithMac', [], () => pairWithMac(keys.keyDer, keys.certificateDer, text, deviceName()));
        const saved: SavedMac = { name: linked.name, fingerprint: linked.fingerprint, port: linked.port, addresses: linked.addresses };
        pairings.current += 1;
        await keepMac(saved);
        setMac(saved);
        setState({ kind: 'connected', route: routeOf(linked.via) ?? 'wifi' });
        // Claude and Codex are asked right away, so that the screen after the pairing already says how the Mac stands.
        const hello = await helloThrough(keys, saved, { port: saved.port, addresses: [linked.via] });
        const reading = readingOf(hello, held());
        setState(reading.state);
        setFacts(reading.facts);
        return { ok: true };
      } catch (error) {
        return { ok: false, problem: problemOfError(error) };
      }
    },
    [held],
  );

  const refresh = useCallback((quietly = false) => refreshFor(mac, quietly), [mac, refreshFor]);
  const value = useMemo<Hub>(() => ({ mac, state, facts, pair, refresh }), [mac, state, facts, pair, refresh]);
  return <HubContext.Provider value={value}>{children}</HubContext.Provider>;
}

