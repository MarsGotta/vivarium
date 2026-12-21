// What the phone keeps about the Mac: its own key and certificate, and the Mac it paired with. Both go to the iOS Keychain through
// expo-secure-store, readable only on this device and only after its first unlock; nothing goes to a file or to iCloud.
import * as SecureStore from 'expo-secure-store';

import type { SavedMac } from '../model/link';
import { fromBase64, toBase64 } from './base64';

const OPTIONS: SecureStore.SecureStoreOptions = { keychainAccessible: SecureStore.AFTER_FIRST_UNLOCK_THIS_DEVICE_ONLY };
const IDENTITY = 'vivarium.device.identity';
const MAC = 'vivarium.paired.mac';

export interface Keys {
  readonly keyDer: ArrayBuffer;
  readonly certificateDer: ArrayBuffer;
  readonly fingerprint: string;
}

export async function readKeys(): Promise<Keys | null> {
  const text = await SecureStore.getItemAsync(IDENTITY, OPTIONS);
  if (!text) return null;
  try {
    const saved = JSON.parse(text) as { key: string; certificate: string; fingerprint: string };
    return { keyDer: fromBase64(saved.key), certificateDer: fromBase64(saved.certificate), fingerprint: saved.fingerprint };
  } catch {
    return null;
  }
}

export async function keepKeys(keys: Keys): Promise<void> {
  const saved = { key: toBase64(keys.keyDer), certificate: toBase64(keys.certificateDer), fingerprint: keys.fingerprint };
  await SecureStore.setItemAsync(IDENTITY, JSON.stringify(saved), OPTIONS);
}

export async function readMac(): Promise<SavedMac | null> {
  const text = await SecureStore.getItemAsync(MAC, OPTIONS);
  if (!text) return null;
  try {
    const mac = JSON.parse(text) as SavedMac;
    return typeof mac.fingerprint === 'string' && typeof mac.port === 'number' && Array.isArray(mac.addresses) ? mac : null;
  } catch {
    return null;
  }
}

export async function keepMac(mac: SavedMac): Promise<void> {
  await SecureStore.setItemAsync(MAC, JSON.stringify(mac), OPTIONS);
}

export async function forgetMac(): Promise<void> {
  await SecureStore.deleteItemAsync(MAC, OPTIONS);
}
