// Records an interview and puts it in the work: the device does the sound and the writing, `features/material/recording.ts` says what state it
// is in, and the engine's single write path keeps it.
import { useEffect, useReducer, useRef } from 'react';
import { AppState } from 'react-native';

import { linesToKeep, type Recording, recordingAfter } from './recording';
import { recordCopy } from '../../copy/record-copy';
import { type DeviceModule, deviceModule } from '../../platform/device';
import { dropRecording, type Kept, newRecording } from './recordings';
import { useSpace } from '../../space/space-context';
import { gaveUp } from '../../platform/record';

/** The language the recording is written in: the app's own. */
const LANGUAGE = 'es-ES';
const HEARD_EVERY_MS = 200;

type Send = (event: Parameters<typeof recordingAfter>[1]) => void;

/** `open` says whether the sheet is still there: one she closed while the device was asking her must not begin to record. */
async function begin(device: DeviceModule, kept: Kept, send: Send, open: () => boolean): Promise<void> {
  send({ type: 'ask' });
  try {
    if (!(await device.askMicrophone())) return send({ type: 'denied' });
    // Without the permission to write it, it is still recorded.
    await device.askSpeech();
    if (!open()) return;
    await device.start(kept.sound);
    if (open()) return send({ type: 'started' });
    device.stop();
    dropRecording(kept);
  } catch {
    // Nothing was recorded, so there is nothing to offer next time.
    gaveUp('recording-start');
    dropRecording(kept);
    send({ type: 'failed' });
  }
}

/** Packs the sound for the work and writes what was said; what cannot be written is left to her. */
async function write(device: DeviceModule, kept: Kept, send: Send): Promise<void> {
  send({ type: 'finish' });
  try {
    device.stop();
    await device.pack(kept.sound, kept.packed);
  } catch {
    gaveUp('recording-pack');
    return send({ type: 'notPacked' });
  }
  const heard = await device.transcribe(kept.sound, LANGUAGE).catch(() => {
    gaveUp('recording-transcribe');
    return null;
  });
  send({ type: 'written', heard });
}

/** While it records, how long and how loud; when the app leaves the front, it pauses. */
function useHearing(device: DeviceModule | null, at: Recording['at'], send: Send) {
  useEffect(() => {
    if (!device || at !== 'recording') return undefined;
    const timer = setInterval(() => {
      const heard = device.status();
      if (heard) send({ type: 'heard', ...heard });
    }, HEARD_EVERY_MS);
    const app = AppState.addEventListener('change', (next) => {
      if (next !== 'background') return;
      device.pause();
      send({ type: 'pause' });
    });
    return () => {
      clearInterval(timer);
      app?.remove();
    };
  }, [device, at, send]);
}

/** `before` is a recording left from another time, to be kept now. */
export function useRecording(work: string, before: Kept | null) {
  const { space } = useSpace();
  const device = useRef(deviceModule()).current;
  const [state, send] = useReducer(recordingAfter, { at: 'idle' });
  const kept = useRef(before);
  const started = useRef(false);
  const open = useRef(true);
  // Closing the sheet closes the microphone, and keeps what there is to be offered again.
  useEffect(() => {
    open.current = true;
    return () => {
      open.current = false;
      device?.stop();
    };
  }, [device]);
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    if (!device) return send({ type: 'failed' });
    if (kept.current) return void write(device, kept.current, send);
    kept.current = newRecording(work, Date.now());
    void begin(device, kept.current, send, () => open.current);
  }, [device, work]);
  useHearing(device, state.at, send);
  const keep = (who: string, typed: string): string | null => {
    if (!space || !kept.current || state.at !== 'who') return null;
    const lines = linesToKeep(state.lines, typed, recordCopy.unwrittenLine);
    let id: string;
    try {
      id = space.addMaterialRecording(work, who, JSON.stringify(lines), kept.current.packed);
    } catch {
      send({ type: 'notKept' });
      return null;
    }
    try {
      dropRecording(kept.current);
    } catch {
      // It is in the work already. The device's own copy stays, and is offered again.
    }
    return id;
  };
  return {
    state,
    pause: () => {
      device?.pause();
      send({ type: 'pause' });
    },
    resume: () => {
      if (device?.resume()) send({ type: 'resume' });
    },
    finish: () => void (device && kept.current && write(device, kept.current, send)),
    keep,
  };
}
