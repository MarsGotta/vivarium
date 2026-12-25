// The ways to reach the Mac this device paired with, for the calls only the Mac can answer.
import type { LinkParts } from '../model/ai-client';
import { attemptsFor, type SavedMac } from '../model/link';
import { deviceName, ownKeys } from './hub-context';

export async function linksFor(saved: SavedMac | null): Promise<readonly LinkParts[] | null> {
  if (!saved) return null;
  const keys = await ownKeys();
  return attemptsFor(saved, []).map((attempt) => ({
    keyDer: keys.keyDer,
    certificateDer: keys.certificateDer,
    fingerprint: saved.fingerprint,
    port: attempt.port,
    addresses: [...attempt.addresses],
    deviceName: deviceName(),
  }));
}
