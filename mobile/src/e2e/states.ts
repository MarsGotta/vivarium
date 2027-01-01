// The states a simulator cannot be brought to by hand, for the pictures: the copy as the plan says it is, a device that records
// without a microphone, and the Welcome over a space that has trees. Only a build made with EXPO_PUBLIC_E2E=1 holds this.
import { File, Paths } from 'expo-file-system';
import { useEffect, useMemo } from 'react';

import { type DeviceModule, deviceModule } from '../platform/device';
import { newRecording } from '../features/material/recordings';
import { useSpace } from '../space/space-context';
import { note } from './note';
import { type LaunchPlan, parsePlan } from './plan';

function plan(): LaunchPlan {
  const file = new File(Paths.document, 'e2e.json');
  return file.exists ? parsePlan(file.textSync()) : {};
}

/** A device that records nothing and answers what the plan's state needs, so that no microphone is ever opened. */
export function plantedDevice(): DeviceModule | null {
  const state = plan().record;
  if (!state) return null;
  return {
    copy: () => undefined,
    pdfPages: async () => null,
    askMicrophone: async () => state !== 'denied',
    askSpeech: async () => true,
    start: async () => undefined,
    pause: () => undefined,
    resume: () => true,
    status: () => ({ seconds: 372, level: 0.04 + Math.random() * 0.2, recording: true }),
    stop: () => undefined,
    pack: async () => undefined,
    transcribe: async () => (state === 'unwritten' ? null : [{ second: 2, text: 'La marea subía antes de cenar.' }]),
  };
}

/** The real module, asked about two files of the space: it says whether it is in the build and what it reads of them. */
async function probe(work: string, files: { pdf: string; sound: string }, at: (path: string) => string): Promise<void> {
  const device = deviceModule();
  if (!device) return note('device.json', { module: false });
  const pages = await device.pdfPages(at(`${work}/${files.pdf}`));
  const packed = at(`${work}/${files.sound}.m4a`);
  await device.pack(at(`${work}/${files.sound}`), packed).then(
    () => note('device.json', { module: true, pages, packed: new File(`file://${encodeURI(packed)}`).size }),
    (problem: unknown) => note('device.json', { module: true, pages, problem: String(problem) }),
  );
}

export function useStates(): LaunchPlan {
  const { space } = useSpace();
  const asked = useMemo(plan, []);
  // While it renders, so that the copy is never asked before the plan's answers are in place.
  useMemo(() => {
    for (const [name, answer] of Object.entries(asked.cloud ?? {})) {
      const answered = name === 'githubSignIn' ? () => answer : async () => answer;
      if (space) Object.assign(space, { [name]: answered });
    }
  }, [space, asked]);
  useEffect(() => {
    if (asked.record === 'kept') new File(`file://${encodeURI(newRecording(asked.work ?? '', 1).sound)}`).create({ overwrite: true });
    const inSpace = (path: string) => decodeURIComponent(new File(Paths.document, 'Espacio de autoría', path).uri.replace('file://', ''));
    if (asked.probe) void probe(asked.work ?? '', asked.probe, inSpace);
  }, [asked]);
  return asked;
}
