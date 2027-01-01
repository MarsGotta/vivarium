// A Mac that is away and comes back while she goes on writing: the phone looks for it by itself, and what she saved passes without her
// leaving the app. And a Mac met before does not undo the pairing with a new one.
import { AppState } from 'react-native';
import renderer, { act } from 'react-test-renderer';

import { HubProvider, useHub } from '../src/features/phone/hub-context';
import { notifySaved } from '../src/space/sync-events';
import { SyncProvider } from '../src/features/phone/sync-context';
import { AFTER_SAVE_MS, NO_SYNC, RETRY_MS } from '../src/features/phone/sync';

type Answer = 'there' | 'away';
let mockAnswer: Answer = 'there';
let mockHello: () => Promise<unknown>;
let mockKept: { fingerprint: string }[] = [];
const mockSync = jest.fn<Promise<string>, []>();
const OLD = { name: 'El de antes', fingerprint: 'old', port: 1, addresses: ['10.0.0.1'] };

jest.mock('vivarium-bridge', () => ({
  syncProgress: () => undefined,
  checkPairingCode: () => undefined,
  confirmationDigits: () => '123456',
  helloMac: () => mockHello(),
  pairWithMac: () => Promise.resolve({ name: 'El nuevo', fingerprint: 'new', port: 2, addresses: ['10.0.0.2'], via: '10.0.0.2' }),
}));
jest.mock('expo-device', () => ({ deviceName: 'iPhone de prueba' }));
jest.mock('../src/features/phone/discovery', () => ({ discoverMac: () => Promise.resolve([]) }));
jest.mock('../src/features/phone/keep', () => ({
  readMac: () => Promise.resolve(OLD),
  readKeys: () => Promise.resolve({ keyDer: '', certificateDer: '', fingerprint: 'me' }),
  keepKeys: () => Promise.resolve(),
  keepMac: (mac: { fingerprint: string }) => Promise.resolve(void mockKept.push(mac)),
}));
jest.mock('../src/features/phone/link', () => ({ ...jest.requireActual<object>('../src/features/phone/link'), parsePairingCode: () => ({ ok: true }) }));
const mockSpace = {
  linkedSpace: () => 'a',
  syncState: () => JSON.stringify({ ...NO_SYNC, based: true }),
  syncWithMac: () => mockSync(),
};
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: { works: [{ id: 'faro' }] }, reload: () => undefined, arrivals: 0 }) }));

const said = { name: 'Mac', via: '10.0.0.1', known: true, claude: true, codex: true, space: 'a' };
let hub: ReturnType<typeof useHub>;
const seen: string[] = [];
function Screen() {
  hub = useHub();
  if (seen.at(-1) !== hub.state.kind) seen.push(hub.state.kind);
  return null;
}

const pass = (ms: number) => act(async () => void (await jest.advanceTimersByTimeAsync(ms)));
let tree: renderer.ReactTestRenderer;
async function open(answer: Answer) {
  mockAnswer = answer;
  await act(async () => {
    tree = renderer.create(
      <HubProvider>
        <SyncProvider>
          <Screen />
        </SyncProvider>
      </HubProvider>,
    );
  });
  await pass(10);
}

const front = (state: 'active' | 'background') => Object.defineProperty(AppState, 'currentState', { value: state, configurable: true });

beforeEach(() => {
  jest.useFakeTimers();
  front('active');
  seen.length = 0;
  mockKept = [];
  mockSync.mockReset().mockResolvedValue('{}');
  mockHello = () => (mockAnswer === 'there' ? Promise.resolve(said) : Promise.reject(new Error('Unreachable')));
});
afterEach(() => {
  act(() => tree.unmount());
  jest.useRealTimers();
});

test('what she saves while the Mac is away passes when it is back, with the app open all along', async () => {
  await open('away');
  expect(hub.state.kind).toBe('offline');
  seen.length = 0;
  notifySaved();
  await pass(AFTER_SAVE_MS + RETRY_MS);
  expect(mockSync).not.toHaveBeenCalled();
  // Looking for it says nothing on the screens while there is nothing new.
  expect(seen).toEqual([]);
  mockAnswer = 'there';
  await pass(RETRY_MS);
  expect(hub.state.kind).toBe('connected');
  expect(mockSync).toHaveBeenCalledTimes(1);
  // With nothing owed, nothing is asked again.
  await pass(RETRY_MS * 3);
  expect(mockSync).toHaveBeenCalledTimes(1);
});

test('nothing is looked for while the app is not in front', async () => {
  await open('away');
  front('background');
  mockAnswer = 'there';
  await pass(RETRY_MS * 2);
  expect(hub.state.kind).toBe('offline');
});

test('a sync the Mac was too busy for is tried again by itself, and not at once', async () => {
  mockSync.mockRejectedValueOnce(Object.assign(new Error('LinkError.Refused'), { tag: 'Refused', inner: { reason: 'busy' } }));
  await open('there');
  expect(mockSync).toHaveBeenCalledTimes(1);
  await pass(1_000);
  expect(mockSync).toHaveBeenCalledTimes(1);
  await pass(RETRY_MS);
  expect(mockSync).toHaveBeenCalledTimes(2);
  await pass(RETRY_MS * 2);
  expect(mockSync).toHaveBeenCalledTimes(2);
});

test('what the Mac of before says late does not undo a new pairing', async () => {
  let late: (error: Error) => void = () => undefined;
  mockHello = () => new Promise((_unused, reject) => void (late = reject));
  await open('away');
  const meeting = late;
  mockHello = () => Promise.resolve({ ...said, via: '10.0.0.2' });
  await act(async () => void (await hub.pair('code')));
  expect(hub.state.kind).toBe('connected');
  await act(async () => meeting(new Error('Unreachable')));
  await pass(10);
  expect(hub.state.kind).toBe('connected');
  expect(hub.mac?.fingerprint).toBe('new');
  expect(mockKept.map((mac) => mac.fingerprint)).toEqual(['new']);
});
