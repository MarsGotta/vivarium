import { toBase64, fromBase64 } from '../src/platform/base64';
import { attemptsFor, parsePairingCode, problemOfError, readingOf, routeOf, type SavedMac } from '../src/features/phone/link';
import { meet } from '../src/features/phone/meet';
import { stateText } from '../src/features/phone/status';

const NOW = 1_800_000_000;

/** What the Mac's engine writes (`PairingPayload::encode`), with the fields a test changes. */
function code(changes: Record<string, unknown> = {}): string {
  return JSON.stringify({
    app: 'vivarium',
    v: 1,
    name: 'Mac de prueba',
    fingerprint: 'ab'.repeat(32),
    token: 'cd'.repeat(32),
    expires: NOW + 600,
    port: 49321,
    addresses: ['192.168.1.20'],
    tailscale: ['100.101.102.103'],
    ...changes,
  });
}

describe('the QR code of the Mac', () => {
  it('is read whole, with the wifi addresses and Tailscale\'s apart', () => {
    const reading = parsePairingCode(code(), NOW);
    expect(reading).toEqual({
      ok: true,
      code: {
        name: 'Mac de prueba',
        fingerprint: 'ab'.repeat(32),
        token: 'cd'.repeat(32),
        expires: NOW + 600,
        port: 49321,
        addresses: ['192.168.1.20'],
        tailscale: ['100.101.102.103'],
      },
    });
  });

  it('turns away what is not Vivarium\'s, another version, a damaged code and an expired one', () => {
    const problem = (text: string) => {
      const reading = parsePairingCode(text, NOW);
      return reading.ok ? 'ok' : reading.problem;
    };
    expect(problem('https://example.com')).toBe('notVivarium');
    expect(problem('{"app":"other"}')).toBe('notVivarium');
    expect(problem('null')).toBe('notVivarium');
    expect(problem('x'.repeat(3000))).toBe('notVivarium');
    expect(problem(code({ v: 2 }))).toBe('version');
    expect(problem(code({ v: undefined }))).toBe('damaged');
    expect(problem(code({ token: 'cd'.repeat(15) }))).toBe('damaged');
    expect(problem(code({ fingerprint: 'AB'.repeat(32) }))).toBe('damaged');
    expect(problem(code({ port: 0 }))).toBe('damaged');
    expect(problem(code({ addresses: ['mac.local'], tailscale: [] }))).toBe('damaged');
    expect(problem(code({ addresses: [], tailscale: [] }))).toBe('damaged');
    expect(problem(code({ addresses: ['300.1.1.1'] }))).toBe('damaged');
    expect(problem(code({ expires: NOW }))).toBe('expired');
    expect(problem(code({ expires: NOW - 1 }))).toBe('expired');
    expect(problem(code({ expires: NOW + 1 }))).toBe('ok');
  });

  it('holds a token of at least 128 bits and a name', () => {
    expect(parsePairingCode(code({ token: 'cd'.repeat(16) }), NOW).ok).toBe(true);
    expect(parsePairingCode(code({ name: '  ' }), NOW).ok).toBe(false);
  });
});

describe('how an address goes', () => {
  it('is the wifi, Tailscale or no way at all', () => {
    expect(routeOf('192.168.1.20')).toBe('wifi');
    expect(routeOf('10.0.0.7')).toBe('wifi');
    expect(routeOf('100.101.102.103')).toBe('tailscale');
    expect(routeOf('100.63.0.1')).toBe('wifi');
    expect(routeOf('100.128.0.1')).toBe('wifi');
    expect(routeOf('127.0.0.1')).toBeNull();
    expect(routeOf('169.254.1.1')).toBeNull();
    expect(routeOf('mac.local')).toBeNull();
  });
});

const saved: SavedMac = {
  name: 'Mac de prueba',
  fingerprint: 'ab'.repeat(32),
  port: 49321,
  addresses: ['100.101.102.103', '192.168.1.20'],
};

describe('meeting the Mac again', () => {
  it('tries what Bonjour found, then the wifi it remembers, and Tailscale last', () => {
    expect(attemptsFor(saved, [{ port: 50000, addresses: ['192.168.1.99'] }])).toEqual([
      { port: 50000, addresses: ['192.168.1.99'] },
      { port: 49321, addresses: ['192.168.1.20', '100.101.102.103'] },
    ]);
    expect(attemptsFor(saved, [])).toEqual([{ port: 49321, addresses: ['192.168.1.20', '100.101.102.103'] }]);
  });

  const facts = { name: 'Mac de prueba', claude: true, codex: false };

  it('says which way the Mac was reached, and what it said about Claude and Codex', async () => {
    const wifi = await meet(saved, { discover: async () => [], hello: async () => ({ kind: 'answered', route: 'wifi', facts }) });
    expect(wifi.reading).toEqual({ state: { kind: 'connected', route: 'wifi' }, facts });
    expect(stateText(wifi.reading.state)).toBe('Conectado por la wifi');
    const tailnet = await meet(saved, { discover: async () => [], hello: async () => ({ kind: 'answered', route: 'tailscale', facts }) });
    expect(stateText(tailnet.reading.state)).toBe('Conectado por Tailscale');
  });

  it('is offline when nothing answers, after trying every address once', async () => {
    const tried: number[] = [];
    const met = await meet(saved, {
      discover: async () => [{ port: 50000, addresses: ['192.168.1.99'] }],
      hello: async (_mac, attempt) => {
        tried.push(attempt.port);
        return { kind: 'unreachable' };
      },
    });
    expect(tried).toEqual([50000, 49321]);
    expect(met.reading).toEqual({ state: { kind: 'offline' }, facts: null });
    expect(stateText(met.reading.state)).toBe('Sin conexión');
  });

  it('stops at a Mac that has forgotten the phone', async () => {
    let calls = 0;
    const forgotten = await meet(saved, { discover: async () => [{ port: 50000, addresses: ['192.168.1.99'] }], hello: async () => { calls += 1; return { kind: 'notPaired' }; } });
    expect(calls).toBe(1);
    expect(forgotten.reading.state).toEqual({ kind: 'forgotten' });
    expect(stateText(forgotten.reading.state)).toBe('Sin emparejar');
    const wrong = await meet(saved, { discover: async () => [], hello: async () => ({ kind: 'wrongMac' }) });
    expect(wrong.reading.state).toEqual({ kind: 'offline' });
  });

  it('goes on to Tailscale\'s address when the wifi is not there, and remembers the port that worked', async () => {
    const met = await meet(saved, {
      discover: async () => [{ port: 50000, addresses: ['192.168.1.99'] }],
      hello: async (_mac, attempt) => (attempt.port === 50000 ? { kind: 'answered', route: 'wifi', facts } : { kind: 'unreachable' }),
    });
    expect(met.updated).toEqual({ ...saved, port: 50000, addresses: ['192.168.1.99', '100.101.102.103', '192.168.1.20'] });
    const same = await meet(saved, { discover: async () => [], hello: async () => ({ kind: 'answered', route: 'wifi', facts }) });
    expect(same.updated).toBeNull();
  });

  it('goes on past an impostor at the discovered address, to the Mac at a remembered one', async () => {
    const met = await meet(saved, {
      discover: async () => [{ port: 50000, addresses: ['192.168.1.99'] }],
      hello: async (_mac, attempt) => (attempt.port === 50000 ? { kind: 'wrongMac' } : { kind: 'answered', route: 'wifi', facts }),
    });
    expect(met.reading.state).toEqual({ kind: 'connected', route: 'wifi' });
  });

  it('is offline when every address answers with another certificate', async () => {
    let calls = 0;
    const met = await meet(saved, {
      discover: async () => [{ port: 50000, addresses: ['192.168.1.99'] }],
      hello: async () => { calls += 1; return { kind: 'wrongMac' }; },
    });
    expect(calls).toBe(2);
    expect(met.reading).toEqual({ state: { kind: 'offline' }, facts: null });
  });

  it('stops when the Mac that matched the pinned certificate says it does not know the phone', async () => {
    let calls = 0;
    const met = await meet(saved, {
      discover: async () => [{ port: 50000, addresses: ['192.168.1.99'] }],
      hello: async (_mac, attempt) => { calls += 1; return attempt.port === 50000 ? { kind: 'notPaired' } : { kind: 'unreachable' }; },
    });
    expect(calls).toBe(1);
    expect(met.reading.state).toEqual({ kind: 'forgotten' });
  });

  it('tells a slow Mac and one of another version from one that is not there', async () => {
    const from = (kinds: readonly ('unreachable' | 'wrongMac' | 'slow' | 'version')[]) => {
      let at = 0;
      return meet(saved, { discover: async () => [{ port: 50000, addresses: ['192.168.1.99'] }], hello: async () => ({ kind: kinds[at++] ?? 'unreachable' }) });
    };
    expect((await from(['slow', 'unreachable'])).reading.state).toEqual({ kind: 'slow' });
    expect((await from(['slow', 'wrongMac'])).reading.state).toEqual({ kind: 'slow' });
    expect((await from(['version', 'unreachable'])).reading.state).toEqual({ kind: 'version' });
    expect((await from(['unreachable', 'wrongMac'])).reading.state).toEqual({ kind: 'offline' });
  });

  it('says that the Mac has another space open, and is connected when the Mac has the one the phone holds or none yet', async () => {
    const on = async (space: string | null, held: string | null) =>
      (await meet(saved, { held, discover: async () => [], hello: async () => ({ kind: 'answered', route: 'wifi', facts: { ...facts, space } }) })).reading.state.kind;
    expect(await on('space-two', 'space-one')).toBe('otherSpace');
    expect(await on('space-one', 'space-one')).toBe('connected');
    expect(await on(null, 'space-one')).toBe('connected');
    expect(await on('space-two', null)).toBe('connected');
  });

  it('survives a Bonjour that fails', async () => {
    const met = await meet(saved, { discover: () => Promise.reject(new Error('no local network')), hello: async () => ({ kind: 'answered', route: 'wifi', facts }) });
    expect(met.reading.state.kind).toBe('connected');
  });

  it('reads an outcome as a state', () => {
    expect(readingOf({ kind: 'unreachable' }).state).toEqual({ kind: 'offline' });
    expect(stateText({ kind: 'checking' })).toBe('Comprobando…');
    const said = (['offline', 'slow', 'version', 'forgotten'] as const).map((kind) => stateText({ kind }));
    expect(said).toEqual(['Sin conexión', 'Tarda en contestar', 'Con otra versión', 'Sin emparejar']);
  });
});

describe('what the bridge says went wrong', () => {
  it('becomes what the sheet tells the author', () => {
    expect(problemOfError(new Error('LinkError.WrongMac'))).toBe('wrongMac');
    expect(problemOfError(new Error('the Mac did not answer (Unreachable)'))).toBe('unreachable');
    expect(problemOfError(new Error('TokenRefused'))).toBe('refused');
    expect(problemOfError(new Error('NotPaired'))).toBe('refused');
    expect(problemOfError(new Error('LinkError.Version'))).toBe('otherVersion');
    expect(problemOfError(new Error('LinkError.Slow'))).toBe('slow');
    expect(problemOfError(new Error('LinkError.Dropped'))).toBe('dropped');
    expect(problemOfError(new Error('something else'))).toBe('failed');
    expect(problemOfError('text')).toBe('failed');
  });
});

describe('the bytes kept in the Keychain', () => {
  it('come back as they went, whatever their length', () => {
    for (const length of [0, 1, 2, 3, 4, 31, 138, 256]) {
      const bytes = Uint8Array.from({ length }, (_, at) => (at * 37 + 11) % 256);
      const back = new Uint8Array(fromBase64(toBase64(bytes.buffer as ArrayBuffer)));
      expect([...back]).toEqual([...bytes]);
    }
    expect(toBase64(new TextEncoder().encode('Vivarium').buffer as ArrayBuffer)).toBe('Vml2YXJpdW0=');
  });
});
