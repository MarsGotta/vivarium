// The rules of what takes time: when something is said, how a button's work ends and what the button says then.
import { appearsAtEnd, LONG_AFTER, nextLook, REST, settled, SHOW_AFTER, stageOf, STUCK_AFTER, wordOf } from '../src/platform/waits';

describe('where a wait stands', () => {
  it('says nothing before 200 milliseconds, then draws what comes, and over ten seconds says what it is doing', () => {
    expect([0, SHOW_AFTER - 1].map((time) => stageOf(time))).toEqual(['quiet', 'quiet']);
    expect([SHOW_AFTER, LONG_AFTER - 1].map((time) => stageOf(time))).toEqual(['waiting', 'waiting']);
    expect([LONG_AFTER, STUCK_AFTER - 1].map((time) => stageOf(time))).toEqual(['long', 'long']);
  });
  it('says at thirty seconds that nobody answers, counted from the last sign of life and not from the start', () => {
    expect(stageOf(STUCK_AFTER)).toBe('stuck');
    expect(stageOf(STUCK_AFTER * 3, 2_000)).toBe('long');
    expect(stageOf(STUCK_AFTER * 3, STUCK_AFTER)).toBe('stuck');
  });
  it('looks again exactly when something may change, and no more once only an answer can', () => {
    expect(nextLook(0)).toBe(SHOW_AFTER);
    expect(nextLook(SHOW_AFTER)).toBe(LONG_AFTER - SHOW_AFTER);
    expect(nextLook(LONG_AFTER)).toBe(STUCK_AFTER - LONG_AFTER);
    expect(nextLook(STUCK_AFTER * 2, 1_000)).toBe(STUCK_AFTER - 1_000);
    expect(nextLook(STUCK_AFTER)).toBeNull();
  });
  it('keeps a gap hidden until its time has come', () => {
    expect([0, 0.5, 0.999].map(appearsAtEnd)).toEqual([0, 0, 0]);
    expect(appearsAtEnd(1)).toBe(1);
  });
});

describe('how a button’s work ends', () => {
  it('is itself again, says what it did, or offers to try again', () => {
    expect(wordOf(settled(undefined), 'Crear', 'Volver a intentarlo')).toBe('Crear');
    expect(wordOf(settled({ done: 'Copiado' }), 'Copiar', 'Volver a intentarlo')).toBe('Copiado');
    expect(wordOf(settled({ failed: 'Tu Mac no responde.' }), 'Crear', 'Volver a intentarlo')).toBe('Volver a intentarlo');
    expect(settled(undefined)).toBe(REST);
  });
});
