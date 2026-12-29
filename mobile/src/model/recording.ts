// The states of recording an interview, as plain rules: asking for the microphone, recording, paused by her or by what
// interrupted it, writing what was said, and asking who speaks. The sound is on the device's own folder from the first second
// on, so no state here can lose it.

/** A stretch of the interview, as the bridge takes it. */
export interface Spoken {
  readonly time: string | null;
  readonly text: string;
}

export interface Heard {
  readonly second: number;
  readonly text: string;
}

export type Recording =
  /** `unpacked` is a recording that could not be made ready for the work: it stays on the device. */
  | { readonly at: 'idle' | 'asking' | 'refused' | 'failed' | 'writing' | 'unpacked' }
  | { readonly at: 'recording' | 'paused'; readonly seconds: number; readonly levels: readonly number[]; readonly interrupted: boolean }
  /** `lines` is null when the device could not write them. */
  | { readonly at: 'who'; readonly lines: readonly Spoken[] | null; readonly notKept: boolean };

export type RecordingEvent =
  | { readonly type: 'ask' | 'denied' | 'started' | 'failed' | 'pause' | 'resume' | 'finish' | 'notPacked' | 'notKept' }
  | { readonly type: 'heard'; readonly seconds: number; readonly level: number; readonly recording: boolean }
  | { readonly type: 'written'; readonly heard: readonly Heard[] | null };

/** How many bars of sound are drawn. */
export const BARS = 24;

/** «06:12», or «1:02:03» from an hour on. */
export function clockWords(seconds: number): string {
  const whole = Math.floor(seconds);
  const two = (value: number) => String(value).padStart(2, '0');
  const rest = `${two(Math.floor(whole / 60) % 60)}:${two(whole % 60)}`;
  return whole >= 3600 ? `${Math.floor(whole / 3600)}:${rest}` : rest;
}

/** When a line begins, as the material writes it: `m:ss` or `h:mm:ss`. */
export function lineTime(second: number): string {
  return clockWords(second).replace(/^0/, '');
}

const spoken = (heard: readonly Heard[] | null): readonly Spoken[] | null =>
  heard?.length ? heard.map(({ second, text }) => ({ time: lineTime(second), text })) : null;

/** What is written into the material: what the device heard, what she typed in its place, or that it could not be written. */
export function linesToKeep(lines: readonly Spoken[] | null, typed: string, unwritten: string): readonly Spoken[] {
  if (lines) return lines;
  const hers = typed.split('\n').map((text) => text.trim()).filter(Boolean);
  return (hers.length ? hers : [unwritten]).map((text) => ({ time: null, text }));
}

type Live = Extract<Recording, { at: 'recording' | 'paused' }>;

function live(state: Live, event: RecordingEvent): Recording {
  switch (event.type) {
    case 'heard': {
      if (state.at === 'paused') return state;
      // It goes on unless something stopped it: a call, another app, a full disk.
      if (!event.recording) return { ...state, at: 'paused', interrupted: true };
      return { ...state, seconds: event.seconds, levels: [...state.levels, event.level].slice(-BARS) };
    }
    case 'pause': return { ...state, at: 'paused' };
    case 'resume': return { ...state, at: 'recording', interrupted: false };
    case 'finish': return { at: 'writing' };
    default: return state;
  }
}

export function recordingAfter(state: Recording, event: RecordingEvent): Recording {
  if (state.at === 'recording' || state.at === 'paused') return live(state, event);
  switch (event.type) {
    case 'ask': return { at: 'asking' };
    case 'denied': return { at: 'refused' };
    case 'failed': return { at: 'failed' };
    case 'notPacked': return { at: 'unpacked' };
    case 'started': return { at: 'recording', seconds: 0, levels: [], interrupted: false };
    // A recording kept from before goes straight to being written.
    case 'finish': return { at: 'writing' };
    case 'written': return { at: 'who', lines: spoken(event.heard), notKept: false };
    case 'notKept': return state.at === 'who' ? { ...state, notKept: true } : state;
    default: return state;
  }
}
