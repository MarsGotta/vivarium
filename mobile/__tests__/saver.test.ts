import { PartSaver, type Saved, type SaverPorts } from '../src/features/writing/saver';
import type { BlockEdit } from '../src/platform/blocks';

/** A clock the test turns by hand, in the shape the desktop's scheduler asks for. */
function clock() {
  let now = 0;
  const pending = new Map<number, { at: number; callback: () => void }>();
  let next = 1;
  return {
    timers: {
      set: (callback: () => void, ms: number) => {
        pending.set(next, { at: now + ms, callback });
        return next++;
      },
      clear: (handle: unknown) => void pending.delete(handle as number),
    },
    async advance(ms: number) {
      now += ms;
      for (const [id, timer] of [...pending]) {
        if (timer.at <= now) {
          pending.delete(id);
          timer.callback();
        }
      }
      for (let turn = 0; turn < 8; turn += 1) await Promise.resolve();
    },
  };
}

const EDITS = [{ type: 'paragraph', id: 'b0', runs: [] }] as unknown as BlockEdit[];

function setup(outcomes: Saved[]) {
  const time = clock();
  const saves: { edits: BlockEdit[]; revision: string; keepMine: boolean }[] = [];
  const log: string[] = [];
  const ports: SaverPorts = {
    edits: async () => EDITS,
    save: (edits, revision, keepMine) => {
      saves.push({ edits, revision, keepMine });
      return outcomes.shift() ?? { result: 'failed', detail: 'no more outcomes' };
    },
    acknowledge: () => log.push('acknowledged'),
    changed: () => log.push('changed'),
  };
  return { saver: new PartSaver(ports, 'rev-0', time.timers), time, saves, log, ports };
}

const saved = (revision: string): Saved => ({ result: 'saved', revision, readingMinutes: 6 });

describe('saving the part as the desktop does', () => {
  it('says «Guardado» until the first edit and «Sin guardar» until the save says so', async () => {
    const { saver, time, saves } = setup([saved('rev-1')]);
    expect(saver.state).toBe('saved');
    saver.edited();
    expect(saver.state).toBe('unsaved');
    await time.advance(1999);
    expect(saves).toHaveLength(0);
    await time.advance(1);
    expect(saves).toEqual([{ edits: EDITS, revision: 'rev-0', keepMine: false }]);
    expect(saver.state).toBe('saved');
    expect(saver.revision).toBe('rev-1');
    expect(saver.readingMinutes).toBe(6);
  });

  it('is saving from the moment it asks for the text until the file has it', async () => {
    const { saver, time, log } = setup([saved('rev-1')]);
    saver.edited();
    expect(saver.saving).toBe(false);
    const flushed = saver.flush();
    expect(saver.saving).toBe(true);
    await flushed;
    expect([saver.saving, saver.state]).toEqual([false, 'saved']);
    expect(log.at(-1)).toBe('changed');
    await time.advance(0);
  });
  it('waits two seconds after the last edit, not after the first', async () => {
    const { saver, time, saves } = setup([saved('rev-1')]);
    saver.edited();
    await time.advance(1500);
    saver.edited();
    await time.advance(1500);
    expect(saves).toHaveLength(0);
    await time.advance(500);
    expect(saves).toHaveLength(1);
  });

  it('makes the next save over the revision the last one returned, and acknowledges what was saved', async () => {
    const { saver, time, saves, log } = setup([saved('rev-1'), saved('rev-2')]);
    saver.edited();
    await time.advance(2000);
    saver.edited();
    await time.advance(2000);
    expect(saves.map((s) => s.revision)).toEqual(['rev-0', 'rev-1']);
    expect(log.filter((entry) => entry === 'acknowledged')).toHaveLength(2);
  });

  it('keeps the text unsaved and stops saving when the file changed on disk', async () => {
    const { saver, time, saves } = setup([{ result: 'conflict' }, saved('rev-9')]);
    saver.edited();
    await time.advance(2000);
    expect(saver.state).toBe('unsaved');
    expect(saver.changedOutside).toBe(true);
    saver.edited();
    await time.advance(5000);
    // Nothing is written while the question waits.
    expect(saves).toHaveLength(1);
    saver.keepMine('theirs-1');
    await time.advance(2000);
    expect(saves[1]).toMatchObject({ revision: 'theirs-1', keepMine: true });
    expect(saver.state).toBe('saved');
    expect(saver.changedOutside).toBe(false);
  });

  it('tries again later when the folder did not take the file', async () => {
    const { saver, time, saves } = setup([{ result: 'failed', detail: 'disk full' }, saved('rev-1')]);
    saver.edited();
    await time.advance(2000);
    expect(saver.state).toBe('unsaved');
    expect(saver.changedOutside).toBe(false);
    saver.edited();
    await time.advance(2000);
    expect(saves).toHaveLength(2);
    expect(saver.state).toBe('saved');
  });

  it('tries a save that failed again by itself, without haste, until one goes through', async () => {
    const full: Saved = { result: 'failed', detail: 'disk full' };
    const { saver, time, saves } = setup([full, full, saved('rev-1')]);
    saver.edited();
    await time.advance(2000);
    expect(saver.refusal).toBe('failed');
    await time.advance(4000);
    expect(saves).toHaveLength(1);
    await time.advance(1000);
    expect(saves).toHaveLength(2);
    expect(saver.refusal).toBe('failed');
    await time.advance(5000);
    expect([saver.state, saver.refusal]).toEqual(['saved', null]);
    await time.advance(60_000);
    expect(saves).toHaveLength(3);
  });

  it('tries nothing more once the screen is gone', async () => {
    const { saver, time, saves } = setup([{ result: 'failed', detail: 'disk full' }, saved('rev-1')]);
    saver.edited();
    await time.advance(2000);
    saver.stop();
    await time.advance(60_000);
    expect(saves).toHaveLength(1);
  });

  it('asks the page again when it could not say its text', async () => {
    const { saver, time, saves, ports } = setup([saved('rev-1')]);
    ports.edits = () => Promise.reject(new Error('the page was closed'));
    saver.edited();
    await time.advance(2000);
    expect([saver.state, saver.refusal]).toEqual(['unsaved', 'failed']);
    ports.edits = async () => EDITS;
    await time.advance(5000);
    expect(saves).toHaveLength(1);
    expect(saver.state).toBe('saved');
  });

  it('waits for her when the part is locked, and saves once she opens it again', async () => {
    const { saver, time, saves } = setup([{ result: 'locked' }, saved('rev-1')]);
    saver.edited();
    await time.advance(2000);
    expect([saver.state, saver.refusal]).toEqual(['unsaved', 'locked']);
    await time.advance(60_000);
    expect(saves).toHaveLength(1);
    await saver.flush();
    expect([saver.state, saver.refusal]).toEqual(['saved', null]);
  });

  it('saves at once when the part is about to go away', async () => {
    const { saver, saves } = setup([saved('rev-1')]);
    saver.edited();
    await saver.flush();
    expect(saves).toHaveLength(1);
    expect(saver.state).toBe('saved');
  });

  it('is saved again when the file is read again', () => {
    const { saver } = setup([]);
    saver.edited();
    saver.reread('rev-7');
    expect(saver.state).toBe('saved');
    expect(saver.revision).toBe('rev-7');
  });
});
