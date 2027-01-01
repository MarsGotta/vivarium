import type { Migration } from '@engine/bindings';

import { askLine, bringLabel, canBring, copyFailure, copyingLine, fileOptions, follows, foundRows, groupDetail, groupNotes, groupOf, groupSource, groupTitle, itemRow, leftLine, listsFound, reportLines, reportRows, reportTitle, standingOf, undecided, unreadableRow, viewOf, type MacView } from '../src/features/bring-in/bring-in';
import { shownAs } from '../src/platform/file-names';
import { BringInClient, type BringInSpace } from '../src/features/bring-in/bring-in-client';
import decidedJson from './payloads/bring-in/bring-in-decided.json';
import doneJson from './payloads/bring-in/bring-in-done.json';
import localJson from './payloads/bring-in/bring-in-local.json';
import proposalJson from './payloads/bring-in/bring-in-proposal.json';

// The payloads are what the bridge returned in `crates/mobile/tests/bring_in.rs` for the invented folder of
// `fixtures/legacy-tidewater-space`: the phone's own reading, and the Mac's views with the fake Claude's proposal.
const local = JSON.parse(JSON.stringify(localJson)) as Migration;
const proposal = JSON.parse(JSON.stringify(proposalJson)) as MacView;
const decided = JSON.parse(JSON.stringify(decidedJson)) as MacView;
const done = JSON.parse(JSON.stringify(doneJson)) as MacView;

describe('«Lo que he encontrado»', () => {
  it('draws the inventory the phone read, line by line, with no group the engine did not give', () => {
    const rows = foundRows(local);
    expect(rows.map((row) => [row.title, row.detail, row.mark, row.group])).toEqual([
      ['Biblia', '5 archivos', null, null],
      ['Manuscrito', '3 archivos', null, null],
      ['Tono y skills', '2 archivos', null, null],
      ['Sin reconocer', '2 archivos', null, null],
    ]);
  });

  it('draws the Mac’s groups once it proposed, each open until she accepts it', () => {
    const rows = foundRows(proposal.migration);
    expect(rows.map((row) => [row.icon, row.title, row.detail, row.mark])).toEqual([
      ['user', 'Personajes', '3 → raíces', 'open'],
      ['link-2', 'Relaciones', '2 → raíces', 'open'],
      ['lock', 'Secretos', '1 → raíces', 'open'],
      ['git-branch', 'Ramas', '7 → ramas', 'open'],
    ]);
    expect(foundRows(decided.migration).every((row) => row.mark === 'accepted')).toBe(true);
  });

  it('says a discarded group stays as it is', () => {
    const group = { ...proposal.migration.groups[2]!, decision: 'discarded' as const };
    expect(groupDetail(group)).toBe('1 · descartado');
  });
});

describe('«Traer N archivos»', () => {
  it('counts every file the inventory found', () => {
    expect(bringLabel(local)).toBe('Importar 12 archivos');
    expect(bringLabel({ ...local, inventory: { bible: 1, manuscript: 0, toneAndSkills: 0, unrecognized: [] } })).toBe('Importar 1 archivo');
  });

  it('goes only when every group is decided and every file in question settled, as on the desktop', () => {
    expect(undecided(proposal.migration)).toBe(1);
    expect(canBring(proposal.migration)).toBe(false);
    expect(canBring(decided.migration)).toBe(true);
    expect(canBring(local)).toBe(false);
  });
});

describe('a group', () => {
  it('shows what the AI proposed word for word, and where it comes from', () => {
    const group = groupOf(proposal.migration, 'relationships')!;
    expect(groupTitle(group)).toBe('Relaciones · 2');
    expect(groupSource(group)).toBe('Extraído de bible/09-relationships.md por la IA');
    const [first, second] = group.items.map(itemRow);
    expect(first!.lines).toEqual([
      { label: 'Entre', text: 'Nora Vance · Iris Calloway' },
      { label: 'Etiqueta', text: 'la marea entre ellas' },
      { label: 'De la biblia', text: '«Comparten un barco desde los quince y nunca han hablado de quién lo paga.»' },
    ]);
    expect([first!.meta, second!.meta]).toEqual(['firme', 'borrador']);
    expect(first!.label).toBe('la marea entre ellas');
  });

  it('gives a branch its level on the right and its day among its lines', () => {
    const branches = groupOf(proposal.migration, 'branches')!;
    const row = itemRow(branches.items[2]!);
    expect([row.name, row.meta, row.dated]).toEqual(['Las luces del escenario', 'Parte (I)', true]);
    // Said in short Spanish, as the Mac says it (P18); the day to correct it from stays as the engine keeps it.
    expect(row.lines).toEqual([{ label: 'Publicada', text: '14 nov 2026' }]);
    expect(row.published).toBe('2026-11-14');
    expect(groupSource(branches)).toBe('Salen de las carpetas del árbol');
  });

  it('says where a fact that stays a draft comes from', () => {
    const notes = groupNotes(groupOf(proposal.migration, 'relationships')!);
    expect(notes).toEqual(['«Theo y Nora hacen las paces.» sale del capítulo 5, parte (II), que aún no está publicada.']);
  });
});

describe('the files in question', () => {
  it('offers what the desktop offers for a file that cannot be read', () => {
    const file = proposal.migration.unreadable[0]!;
    expect(unreadableRow(file)).toMatchObject({ title: 'bible/13-chronology.docx', settled: false });
    expect(fileOptions(file).map((option) => option.decision)).toEqual(['archive', 'skip']);
    const settled = decided.migration.unreadable[0]!;
    expect(unreadableRow(settled).detail).toBe('Se archiva tal cual');
    expect(fileOptions(settled).map((option) => option.decision)).toEqual(['archive', 'skip', null]);
  });
});

describe('where the screen stands', () => {
  it('draws the Mac’s view when it answered, and the phone’s own reading while it is away', () => {
    expect(standingOf(null, null, false)).toBe('pick');
    expect(standingOf(local, null, true)).toBe('copying');
    expect(standingOf(local, null, false)).toBe('waiting');
    expect(viewOf(local, null)).toBe(local);
    expect(viewOf(local, proposal)).toBe(proposal.migration);
    expect(standingOf(local, { ...proposal, asking: { running: true, ended: null } }, false)).toBe('asking');
    expect(standingOf(local, proposal, false)).toBe('proposal');
    expect(standingOf(local, done, false)).toBe('done');
    expect(follows('asking')).toBe(true);
    expect(follows('waiting')).toBe(false);
  });

  it('says what the AI is doing, or why the proposal did not come', () => {
    expect(askLine({ running: true, ended: null })).toBe('La IA está leyendo la biblia.');
    expect(askLine({ running: false, ended: 'done' })).toBeNull();
    expect(askLine({ running: false, ended: 'signedOut' })).toMatch(/no tiene la sesión iniciada/);
    expect(askLine({ running: false, ended: 'busy' })).toMatch(/no pudo terminar la propuesta/);
  });

  it('lists what it found only before the Mac converts, and the report after', () => {
    expect(['waiting', 'ready', 'asking', 'proposal'].every((standing) => listsFound(standing as never))).toBe(true);
    expect(['pick', 'copying', 'applying', 'interrupted', 'done'].some((standing) => listsFound(standing as never))).toBe(false);
    expect(reportRows(done.migration).map((row) => [row.title, row.meta])).toEqual([
      ['raíces', '6'],
      ['ramas', '7'],
      ['hechos en borrador', '1'],
      ['a revisar a mano', '2'],
      ['notes-loose.md', 'archivado'],
      ['bible/13-chronology.docx', 'archivado'],
    ]);
  });

  it('reports what the Mac made', () => {
    expect(reportTitle(done.migration)).toBe('«Tidewater» ya está en Vivarium');
    expect(reportLines(done.migration)).toEqual(['6 raíces', '7 ramas', '1 hechos en borrador', '2 a revisar a mano']);
  });
});

describe('the copy of the picked folder', () => {
  it('names where the folder lives as Files does', () => {
    expect(shownAs('/private/var/mobile/Library/Mobile Documents/com~apple~CloudDocs/Escritura/tidewater', 'iPhone')).toBe('iCloud Drive › tidewater');
    expect(shownAs('/private/var/mobile/Containers/Shared/AppGroup/ABC/File Provider Storage/tidewater', 'iPad')).toBe('En mi iPad › tidewater');
    expect(shownAs('/private/var/mobile/Library/CloudStorage/Otro/tidewater', 'iPhone')).toBe('tidewater');
  });

  it('says what stayed out of the copy, and how far it has got', () => {
    expect(leftLine({ folder: 'tidewater', copied: 12, left: [] })).toBeNull();
    expect(leftLine({ folder: 'tidewater', copied: 12, left: [{ path: 'bible/grabacion.m4a', why: 'tooBig' }] })).toBe(
      'Un archivo no se copió: bible/grabacion.m4a (pesa demasiado).',
    );
    expect(copyingLine({ done: 3, total: 12 })).toBe('3 de 12 archivos');
    expect(copyingLine(null)).toBe('Copiando la carpeta…');
    expect(copyFailure(new Error('invalid request: not a folder to bring in'))).toMatch(/no sabe traerla/);
    // As the bridge throws it: the message names the kind of error and the reason is inside.
    const thrown = Object.assign(new Error('MobileError.Failed'), { tag: 'Failed', inner: { detail: 'invalid request: not a folder to bring in' } });
    expect(copyFailure(thrown)).toMatch(/no sabe traerla/);
  });

  it('says what a folder that cannot travel weighs or holds, and the most there may be', () => {
    const tooBig = (bytes: bigint, files: bigint) =>
      Object.assign(new Error('MobileError.FolderTooBig'), { tag: 'FolderTooBig', inner: { bytes, files, mostBytes: 1_073_741_824n, mostFiles: 20_000n } });
    expect(copyFailure(tooBig(1_400_000_000n, 40n))).toMatch(/ocupa 1,4 GB y a tu Mac pueden viajar 1,07 GB como mucho\. No se ha copiado nada/);
    expect(copyFailure(tooBig(640_000_000n, 21_300n))).toMatch(/tendrías 21[.\s]300 archivos y a tu Mac pueden viajar 20[.\s]000 como mucho/);
  });
});

describe('the client', () => {
  const space = (ask: () => Promise<string>): BringInSpace => ({
    bringInCopy: () => Promise.resolve('{"folder":"tidewater","copied":12,"left":[]}'),
    bringInOffers: () => '[]',
    bringInView: () => {
      throw new Error('NotFound');
    },
    broughtFrom: () => '{"tidewater":"iCloud Drive › tidewater"}',
    bringInAsk: ask,
  });
  const link = { keyDer: new ArrayBuffer(0), certificateDer: new ArrayBuffer(0), fingerprint: 'f', port: 1, addresses: ['127.0.0.1'], deviceName: 'iPhone' };

  it('is away with no Mac, and reads the Mac’s answer when there is one', async () => {
    const asked: string[] = [];
    const client = new BringInClient(
      space((...args: unknown[]) => {
        asked.push(String(args[1]));
        return Promise.resolve(JSON.stringify({ type: 'started', repeated: false }));
      }),
      () => Promise.resolve([link]),
    );
    expect(await client.ask({ type: 'propose', id: 'p1', folder: 'tidewater' }, true)).toEqual({ kind: 'reply', reply: { type: 'started', repeated: false } });
    expect(JSON.parse(asked[0]!)).toEqual({ type: 'propose', id: 'p1', folder: 'tidewater' });
    const alone = new BringInClient(space(() => Promise.reject(new Error('x'))), () => Promise.resolve(null));
    expect(await alone.ask({ type: 'view', folder: 'tidewater' }, false)).toEqual({ kind: 'away' });
    expect(alone.local('tidewater')).toBeNull();
    expect(alone.from()).toEqual({ tidewater: 'iCloud Drive › tidewater' });
  });

  it('tries the next address only when the Mac does not answer', async () => {
    let tries = 0;
    const client = new BringInClient(
      space(() => {
        tries += 1;
        return Promise.reject(new Error('LinkError.Unreachable'));
      }),
      () => Promise.resolve([link, link]),
    );
    expect(await client.ask({ type: 'view', folder: 'tidewater' }, false)).toEqual({ kind: 'away' });
    expect(tries).toBe(2);
  });
});
