// The phone's side of the hub, without the phone: what the QR code holds, how an address goes (the wifi or Tailscale), the
// order in which a remembered Mac is tried, and what the connection says about itself. Pure, so Jest can run it.

export type Route = 'wifi' | 'tailscale';

/** What the pairing QR code holds, as the Mac writes it (`PairingPayload` in `crates/engine/src/phone/link/offer.rs`). */
export interface PairingCode {
  readonly name: string;
  readonly fingerprint: string;
  readonly token: string;
  /** When the token stops working, in seconds since 1970. */
  readonly expires: number;
  readonly port: number;
  readonly addresses: readonly string[];
  readonly tailscale: readonly string[];
}

export type CodeProblem = 'notVivarium' | 'version' | 'damaged' | 'expired';

export type CodeReading = { readonly ok: true; readonly code: PairingCode } | { readonly ok: false; readonly problem: CodeProblem };

/** The version of the payload this build reads. */
export const CODE_VERSION = 1;

const MAX_LENGTH = 2048;
const IPV4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/;

/** Whether the text is an IPv4 address; IPv6 is not offered yet. */
function isAddress(text: unknown): text is string {
  if (typeof text !== 'string') return false;
  const match = IPV4.exec(text);
  return match !== null && match.slice(1).every((part) => Number(part) <= 255);
}

const isHex = (text: unknown, least: number): text is string => typeof text === 'string' && text.length >= least && /^[0-9a-fA-F]+$/.test(text);

/** Reads the text a camera found. Anything that is not a Vivarium code of this version, whole and in date, is turned away. */
export function parsePairingCode(text: string, nowSeconds: number = Date.now() / 1000): CodeReading {
  if (text.length > MAX_LENGTH) return { ok: false, problem: 'notVivarium' };
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return { ok: false, problem: 'notVivarium' };
  }
  if (value === null || typeof value !== 'object') return { ok: false, problem: 'notVivarium' };
  const fields = value as Record<string, unknown>;
  if (fields.app !== 'vivarium') return { ok: false, problem: 'notVivarium' };
  if (typeof fields.v !== 'number') return { ok: false, problem: 'damaged' };
  if (fields.v !== CODE_VERSION) return { ok: false, problem: 'version' };
  const { name, fingerprint, token, expires, port, addresses, tailscale } = fields;
  const lists = [addresses, tailscale ?? []];
  const sound =
    typeof name === 'string' &&
    name.trim() !== '' &&
    isHex(fingerprint, 64) &&
    fingerprint.length === 64 &&
    fingerprint === fingerprint.toLowerCase() &&
    // 128 bits at the least: thirty-two hexadecimal characters.
    isHex(token, 32) &&
    typeof expires === 'number' &&
    typeof port === 'number' &&
    Number.isInteger(port) &&
    port > 0 &&
    port < 65536 &&
    lists.every((list) => Array.isArray(list) && list.every(isAddress)) &&
    (addresses as unknown[]).length + (tailscale as unknown[] | undefined ?? []).length > 0;
  if (!sound) return { ok: false, problem: 'damaged' };
  if (nowSeconds >= expires) return { ok: false, problem: 'expired' };
  return {
    ok: true,
    code: {
      name,
      fingerprint,
      token,
      expires,
      port,
      addresses: addresses as string[],
      tailscale: (tailscale as string[] | undefined) ?? [],
    },
  };
}

/** The Tailscale range, 100.64.0.0/10. */
function isTailscale(address: string): boolean {
  const [first, second] = address.split('.').map(Number);
  return first === 100 && second !== undefined && second >= 64 && second < 128;
}

/** How an address reaches the Mac; `null` for an address that is no way to it. */
export function routeOf(address: string): Route | null {
  if (!isAddress(address)) return null;
  if (isTailscale(address)) return 'tailscale';
  if (address.startsWith('127.') || address.startsWith('169.254.') || address === '0.0.0.0') return null;
  return 'wifi';
}

/** The Mac as the phone remembers it after pairing. */
export interface SavedMac {
  readonly name: string;
  readonly fingerprint: string;
  readonly port: number;
  /** Every address the code gave, the wifi's first. */
  readonly addresses: readonly string[];
}

/** A Mac the phone's Bonjour found on the network. */
export interface FoundMac {
  readonly port: number;
  readonly addresses: readonly string[];
}

/** One try at the Mac: a port and the addresses to go through, in order. */
export interface Attempt {
  readonly port: number;
  readonly addresses: readonly string[];
}

const unique = (list: readonly string[]): string[] => [...new Set(list)];

/**
 * The order the phone tries a remembered Mac: what Bonjour just found, then the wifi addresses it remembers, then Tailscale's. The
 * wifi is always before Tailscale, so that nearby the phone never goes the long way round.
 */
export function attemptsFor(saved: SavedMac, found: readonly FoundMac[]): Attempt[] {
  const wifi = (list: readonly string[]) => list.filter((address) => routeOf(address) === 'wifi');
  const tailnet = (list: readonly string[]) => list.filter((address) => routeOf(address) === 'tailscale');
  const attempts: Attempt[] = [];
  for (const mac of found) {
    const addresses = wifi(mac.addresses);
    if (addresses.length > 0) attempts.push({ port: mac.port, addresses });
  }
  attempts.push({ port: saved.port, addresses: unique([...wifi(saved.addresses), ...tailnet(saved.addresses)]) });
  return attempts;
}

/** How the connection with the Mac stands. */
export type LinkState =
  | { readonly kind: 'none' }
  | { readonly kind: 'checking' }
  | { readonly kind: 'connected'; readonly route: Route }
  | { readonly kind: 'offline' }
  /** The Mac is there, but takes too long to answer. */
  | { readonly kind: 'slow' }
  /** The Mac has another version of Vivarium: neither understands the other. */
  | { readonly kind: 'version' }
  /** The Mac has another author space open: nothing passes until it opens the one this phone holds. */
  | { readonly kind: 'otherSpace' }
  /** The Mac answers and does not know this phone any more. */
  | { readonly kind: 'forgotten' };

/** What the Mac told the phone when they last met. */
export interface MacFacts {
  readonly name: string;
  /** Null while the Mac has not heard from Claude, or from Codex, itself. */
  readonly claude: boolean | null;
  readonly codex: boolean | null;
  /** The id of the author space it has open; null when it has none open or has not given it one yet. */
  readonly space?: string | null;
}

/** What a `hello` brought, or how it failed. */
export type HelloOutcome =
  | { readonly kind: 'answered'; readonly route: Route; readonly facts: MacFacts }
  | { readonly kind: 'unreachable' }
  | { readonly kind: 'notPaired' }
  | { readonly kind: 'slow' }
  | { readonly kind: 'version' }
  | { readonly kind: 'wrongMac' };

export interface LinkReading {
  readonly state: LinkState;
  readonly facts: MacFacts | null;
}

/** What the phone knows once a try is over, holding the space `held` of its Mac. A Mac that answered something else is as good as not
 * there. */
export function readingOf(outcome: HelloOutcome, held: string | null = null): LinkReading {
  switch (outcome.kind) {
    case 'answered':
      if (held && outcome.facts.space && outcome.facts.space !== held) return { state: { kind: 'otherSpace' }, facts: outcome.facts };
      return { state: { kind: 'connected', route: outcome.route }, facts: outcome.facts };
    case 'notPaired':
      return { state: { kind: 'forgotten' }, facts: null };
    case 'slow':
    case 'version':
      return { state: { kind: outcome.kind }, facts: null };
    default:
      return { state: { kind: 'offline' }, facts: null };
  }
}

/** The ways out of a refused pairing, in words the sheet shows. */
export type PairProblem = CodeProblem | 'unreachable' | 'wrongMac' | 'refused' | 'otherVersion' | 'slow' | 'dropped' | 'failed';

/** The word the Mac gave when it did not take a sync (`LinkError.Refused`), or null when the error is another. */
export function refusalOf(error: unknown): string | null {
  const { tag, inner } = (error ?? {}) as { readonly tag?: unknown; readonly inner?: { readonly reason?: unknown } };
  return tag === 'Refused' && typeof inner?.reason === 'string' ? inner.reason : null;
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

/** The Rust bridge's link errors, as the app names them. */
export function problemOfError(error: unknown): PairProblem {
  const name = error instanceof Error ? error.constructor.name : '';
  const text = `${name} ${error instanceof Error ? error.message : String(error)}`;
  if (/WrongMac/.test(text)) return 'wrongMac';
  if (/Unreachable/.test(text)) return 'unreachable';
  if (/TokenRefused|NotPaired/.test(text)) return 'refused';
  if (/BadCode/.test(text)) return 'damaged';
  if (/\bVersion\b/.test(text)) return 'otherVersion';
  if (/\bSlow\b/.test(text)) return 'slow';
  if (/\bDropped\b/.test(text)) return 'dropped';
  return 'failed';
}
