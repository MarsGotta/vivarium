import type { LinkState } from '../src/model/link';
import {
  AFTER_SAVE_MS,
  NO_SYNC,
  SyncSchedule,
  conflictOf,
  conflictName,
  firstCopyLine,
  mayRun,
  parseProgress,
  parseSyncState,
  sheetItem,
  startsFirstCopy,
  syncLine,
  syncProblemOf,
  type ConflictView,
  type Names,
  type Situation,
  type SyncStateView,
} from '../src/model/sync';

const wifi: LinkState = { kind: 'connected', route: 'wifi' };
const offline: LinkState = { kind: 'offline' };
const state = (over: Partial<SyncStateView> = {}): SyncStateView => ({ ...NO_SYNC, based: true, ...over });
const conflict = (over: Partial<ConflictView> = {}): ConflictView => ({
  path: 'tidewater/branches/ep1/ch-01/part-1.md',
  binary: false,
  hunks: [{ base: 'Antes.\n', mac: 'La del Mac.\n', phone: 'La mía.\n' }],
  hasMac: true,
  ...over,
});
const names: Names = {
  workTitle: (id) => (id === 'tidewater' ? 'Mareas de Tidewater' : undefined),
  partLabel: (work, part) => (work === 'tidewater' && part === 'branches/ep1/ch-01/part-1.md' ? 'Parte (I)' : undefined),
};

describe('the line Ajustes shows', () => {
  const line = (over: Parameters<typeof syncLine>[0] extends infer T ? Partial<T> : never) => syncLine({ state: state(), running: false, progress: null, link: wifi, ...over });

  it('is silent without a Mac', () => {
    expect(line({ link: { kind: 'none' } })).toEqual({ kind: 'none', text: '' });
  });
  it('says Al día when nothing is left to pass', () => {
    expect(line({})).toEqual({ kind: 'upToDate', text: 'Al día' });
  });
  it('says Cambios por pasar for changed files or versions the Mac lacks', () => {
    expect(line({ state: state({ files: 2 }) }).text).toBe('Cambios por pasar');
    expect(line({ state: state({ snapshots: 1 }) }).text).toBe('Cambios por pasar');
  });
  it('says Pasando cambios… while it runs, and how far when the stage counts', () => {
    expect(line({ running: true }).text).toBe('Pasando cambios…');
    expect(line({ running: true, progress: { stage: 'receiving', done: 12, total: 40 } }).text).toBe('Recibiendo 12 de 40');
    expect(line({ running: true, progress: { stage: 'sending', done: 1, total: 3 } }).text).toBe('Enviando 1 de 3');
  });
  it('counts the texts that wait for her, in singular and plural, before anything else', () => {
    expect(line({ state: state({ files: 3, conflicts: [conflict()] }) })).toEqual({ kind: 'choose', text: 'Hay que elegir en 1 texto' });
    expect(line({ state: state({ conflicts: [conflict(), conflict({ path: 'a/b.md' })] }) }).text).toBe('Hay que elegir en 2 textos');
  });
  it('uses the connection words when the Mac is out of reach and nothing waits for her', () => {
    expect(line({ link: offline })).toEqual({ kind: 'offline', text: 'Sin conexión' });
    expect(line({ link: offline, state: state({ conflicts: [conflict()] }) }).kind).toBe('choose');
  });
  it('says why nothing passes when the Mac is slow, has another version or does not know the phone', () => {
    expect(line({ link: { kind: 'slow' } }).detail).toContain('tarda en contestar');
    expect(line({ link: { kind: 'version' } }).detail).toContain('otra versión');
    expect(line({ link: { kind: 'forgotten' } }).detail).toContain('ya no conoce');
    expect(line({ link: { kind: 'otherSpace' } }).detail).toContain('otro espacio');
  });
  it('says why the last sync did not finish, whatever waits, and lets a choice of hers go first', () => {
    const failed = line({ problem: 'otherCopy', state: state({ files: 2 }) });
    expect(failed).toEqual({ kind: 'problem', text: 'Cambios sin pasar', detail: expect.stringContaining('otra copia') });
    expect(line({ problem: 'dropped', running: true }).kind).toBe('running');
    expect(line({ problem: 'dropped', state: state({ conflicts: [conflict()] }) }).kind).toBe('choose');
    expect(line({ problem: null }).kind).toBe('upToDate');
  });
});

describe('why a sync did not finish', () => {
  const refused = (reason: string) => Object.assign(new Error('LinkError.Refused'), { tag: 'Refused', inner: { reason } });
  it('keeps the word the Mac gave, and says that something failed for one it does not know', () => {
    for (const reason of ['otherSpace', 'otherCopy', 'noSpace', 'noVersions', 'tooBig', 'path', 'busy'] as const) expect(syncProblemOf(refused(reason))).toBe(reason);
    expect(syncProblemOf(refused('something new'))).toBe('failed');
  });
  it('tells a cut and a text that changed meanwhile, and leaves to the link what is about the Mac', () => {
    expect(syncProblemOf(new Error('LinkError.Dropped'))).toBe('dropped');
    expect(syncProblemOf(new Error('LinkError.Changed'))).toBe('changed');
    expect(syncProblemOf(new Error('LinkError.Failed'))).toBe('failed');
    for (const about of ['Unreachable', 'NotPaired', 'Version', 'Slow', 'WrongMac']) expect(syncProblemOf(new Error(`LinkError.${about}`))).toBeNull();
  });
});

describe('what the engine says', () => {
  it('reads the state and the progress, and shrugs at nonsense', () => {
    expect(parseSyncState('{"files":2,"snapshots":1,"based":true,"conflicts":[]}')).toEqual({ files: 2, snapshots: 1, based: true, conflicts: [] });
    expect(parseSyncState('nope')).toEqual(NO_SYNC);
    expect(parseProgress('{"stage":"receiving","done":3,"total":40}')).toEqual({ stage: 'receiving', done: 3, total: 40 });
    expect(parseProgress(undefined)).toBeNull();
    expect(parseProgress('{}')).toBeNull();
  });
});

describe('the sheet', () => {
  it('names the text by its part, then by its work, then by its file', () => {
    expect(conflictName('tidewater/branches/ep1/ch-01/part-1.md', names)).toBe('Parte (I)');
    expect(conflictName('tidewater/index.md', names)).toBe('Mareas de Tidewater');
    expect(conflictName('otra/notas/idea.md', names)).toBe('idea');
  });
  it('lays out her version and the Mac’s of each paragraph without the line break that ends it', () => {
    const item = sheetItem(conflict(), names);
    expect(item.title).toBe('Dos versiones de «Parte (I)»');
    expect(item.rows).toEqual([{ key: '0', mine: 'La mía.', mac: 'La del Mac.' }]);
    expect(item.note).toBeNull();
    expect(item.canKeepMac).toBe(true);
  });
  it('says a text that cannot be drawn can only be kept whole, and that the Mac’s may be missing', () => {
    const item = sheetItem(conflict({ binary: true, hunks: [], hasMac: false }), names);
    expect(item.rows).toEqual([]);
    expect(item.note).toBe('No se puede mostrar: elige una de las dos');
    expect(item.canKeepMac).toBe(false);
  });
  it('lays out a note both changed: her words beside the Mac’s, how each stands, and which note her choice settles', () => {
    const note = { id: 'n1', mine: { rationale: 'Revisar el ritmo.\n', status: 'resolved' as const }, mac: { rationale: 'Revisar el ritmo.', status: 'rejected' as const } };
    const item = sheetItem(conflict({ hunks: [], note }), names);
    expect(item.title).toBe('Dos versiones de una nota de «Parte (I)»');
    expect(item.lead).toBe('Cambiaste la misma nota aquí y en el Mac. No se ha perdido nada: elige con cuál seguir.');
    expect(item.hint).toBe('Si cierras esto, la nota espera aquí hasta que elijas.');
    expect(item.rows).toEqual([{ key: 'n1', mine: 'Revisar el ritmo. · Resuelta', mac: 'Revisar el ritmo. · Rechazada' }]);
    expect(item.noteId).toBe('n1');
    expect(item.canKeepMac).toBe(true);
  });
  it('says which side deleted a note, and leaves an open one without a standing', () => {
    const deleted = sheetItem(conflict({ hunks: [], note: { id: 'n2', mine: null, mac: { rationale: 'Sigue abierta.', status: 'open' } } }), names);
    expect(deleted.rows).toEqual([{ key: 'n2', mine: 'La borraste aquí.', mac: 'Sigue abierta.' }]);
    const gone = sheetItem(conflict({ hunks: [], note: { id: 'n3', mine: { rationale: 'Mía.', status: 'open' }, mac: null } }), names);
    expect(gone.rows[0]?.mac).toBe('Se borró en el Mac.');
  });
  it('keeps the text’s own words and settles the text, not a note, for a text', () => {
    const item = sheetItem(conflict(), names);
    expect(item.noteId).toBeNull();
    expect(item.lead).toBe('Cambiaste el mismo párrafo aquí y en el Mac. No se ha perdido ninguna palabra: elige con cuál seguir.');
  });
  it('marks a part for its text only, not for one of its notes', () => {
    const note = { id: 'n1', mine: null, mac: null };
    const s = state({ conflicts: [conflict({ hunks: [], note })] });
    expect(conflictOf(s, 'tidewater', 'branches/ep1/ch-01/part-1.md')).toBeUndefined();
    expect(syncLine({ state: s, running: false, progress: null, link: wifi }).kind).toBe('choose');
  });
  it('finds the conflict of a part for its mark', () => {
    const s = state({ conflicts: [conflict()] });
    expect(conflictOf(s, 'tidewater', 'branches/ep1/ch-01/part-1.md')?.path).toBe('tidewater/branches/ep1/ch-01/part-1.md');
    expect(conflictOf(s, 'tidewater', 'branches/other.md')).toBeUndefined();
  });
});

describe('when a sync runs', () => {
  const ready: Situation = { running: false, link: wifi, paired: true };
  it('runs only paired, reachable and alone', () => {
    expect(mayRun(ready)).toBe(true);
    expect(mayRun({ ...ready, running: true })).toBe(false);
    expect(mayRun({ ...ready, link: offline })).toBe(false);
    expect(mayRun({ ...ready, link: { kind: 'checking' } })).toBe(false);
    expect(mayRun({ ...ready, paired: false })).toBe(false);
  });

  function harness(situation = ready) {
    const runs: string[] = [];
    const timers: { at: number; action: () => void; live: boolean }[] = [];
    let now = 0;
    const current: { -readonly [K in keyof Situation]: Situation[K] } = { ...situation };
    const schedule = new SyncSchedule(
      (why) => runs.push(why),
      () => current,
      { set: (action, ms) => timers.push({ at: now + ms, action, live: true }) && timers[timers.length - 1], clear: (handle) => void ((handle as { live: boolean }).live = false) },
    );
    const advance = (ms: number) => {
      now += ms;
      for (const timer of timers) if (timer.live && timer.at <= now) { timer.live = false; timer.action(); }
    };
    return { schedule, runs, advance, current };
  }

  it('runs at once when the app comes forward', () => {
    const { schedule, runs } = harness();
    schedule.ask('foreground');
    expect(runs).toEqual(['foreground']);
  });
  it('waits a few seconds after a save, and the last save restarts the wait', () => {
    const { schedule, runs, advance } = harness();
    schedule.ask('saved');
    advance(AFTER_SAVE_MS - 1);
    schedule.ask('saved');
    advance(AFTER_SAVE_MS - 1);
    expect(runs).toEqual([]);
    advance(1);
    expect(runs).toEqual(['saved']);
  });
  it('does not run when the Mac is not reachable or one is running, and does not remember it', () => {
    const { schedule, runs, advance, current } = harness({ ...ready, link: offline });
    schedule.ask('foreground');
    schedule.ask('saved');
    advance(AFTER_SAVE_MS);
    expect(runs).toEqual([]);
    current.link = wifi;
    current.running = true;
    schedule.ask('foreground');
    expect(runs).toEqual([]);
  });
});

describe('the first copy', () => {
  const now = { paired: true, works: 0, based: false, running: false, link: wifi };
  it('starts by itself on a phone with no works and a reachable paired Mac', () => {
    expect(startsFirstCopy(now)).toBe(true);
  });
  it('does not start with works, with a base, without a Mac, offline or while a sync runs', () => {
    expect(startsFirstCopy({ ...now, works: 1 })).toBe(false);
    expect(startsFirstCopy({ ...now, based: true })).toBe(false);
    expect(startsFirstCopy({ ...now, paired: false })).toBe(false);
    expect(startsFirstCopy({ ...now, link: offline })).toBe(false);
    expect(startsFirstCopy({ ...now, running: true })).toBe(false);
  });
  it('says one quiet line while it runs', () => {
    expect(firstCopyLine({ paired: true, works: 0, running: true, progress: null })).toBe('Trayendo tus obras desde el Mac…');
    expect(firstCopyLine({ paired: true, works: 0, running: true, progress: { stage: 'receiving', done: 12, total: 40 } })).toBe('Recibiendo 12 de 40');
    expect(firstCopyLine({ paired: true, works: 2, running: true, progress: null })).toBeNull();
    expect(firstCopyLine({ paired: true, works: 0, running: false, progress: null })).toBeNull();
    expect(firstCopyLine({ paired: false, works: 0, running: true, progress: null })).toBeNull();
  });
});
