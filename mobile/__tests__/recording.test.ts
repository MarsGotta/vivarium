// The states of recording an interview, as plain rules.
import { BARS, clockWords, linesToKeep, lineTime, type Recording, recordingAfter, type RecordingEvent } from '../src/features/material/recording';

const after = (...events: RecordingEvent[]) => events.reduce<Recording>(recordingAfter, { at: 'idle' });
const heard = (seconds: number, recording = true): RecordingEvent => ({ type: 'heard', seconds, level: 0.1, recording });

describe('recording an interview', () => {
  it('E166 · asks before it records, and a refusal or a failure records nothing', () => {
    expect(after({ type: 'ask' })).toEqual({ at: 'asking' });
    expect(after({ type: 'ask' }, { type: 'denied' })).toEqual({ at: 'refused' });
    expect(after({ type: 'ask' }, { type: 'failed' })).toEqual({ at: 'failed' });
    expect(after({ type: 'ask' }, { type: 'started' })).toMatchObject({ at: 'recording', seconds: 0 });
  });

  it('E166 · pauses by her hand or because something interrupted it, and goes on', () => {
    const going = after({ type: 'started' }, heard(3));
    expect(recordingAfter(going, { type: 'pause' })).toMatchObject({ at: 'paused', seconds: 3, interrupted: false });
    const cut = recordingAfter(going, heard(0, false));
    expect(cut).toMatchObject({ at: 'paused', seconds: 3, interrupted: true });
    expect(recordingAfter(cut, heard(8))).toBe(cut);
    expect(recordingAfter(cut, { type: 'resume' })).toMatchObject({ at: 'recording', interrupted: false });
  });

  it('E166 · keeps only the last bars of sound', () => {
    const long = after({ type: 'started' }, ...Array.from({ length: BARS + 5 }, (_, at) => heard(at)));
    expect(long).toMatchObject({ levels: expect.any(Array) });
    expect((long as unknown as { levels: number[] }).levels).toHaveLength(BARS);
  });

  it('E166 · finishing writes it and asks who speaks, with no lines when it could not be written', () => {
    const written = after({ type: 'started' }, { type: 'finish' }, { type: 'written', heard: [{ second: 3725, text: 'Tarde.' }] });
    expect(written).toEqual({ at: 'who', lines: [{ time: '1:02:05', text: 'Tarde.' }], notKept: false });
    expect(after({ type: 'finish' }, { type: 'written', heard: null })).toMatchObject({ at: 'who', lines: null });
    expect(after({ type: 'finish' }, { type: 'written', heard: [] })).toMatchObject({ at: 'who', lines: null });
    expect(recordingAfter(written, { type: 'notKept' })).toMatchObject({ at: 'who', notKept: true });
  });

  it('E166 · says the clock and the time of a line', () => {
    expect([clockWords(372.9), lineTime(2), lineTime(372), clockWords(3661)]).toEqual(['06:12', '0:02', '6:12', '1:01:01']);
  });

  it('E166 · a line that nobody could write says so', () => {
    expect(linesToKeep(null, '  \n', 'No escrito.')).toEqual([{ time: null, text: 'No escrito.' }]);
  });
});
