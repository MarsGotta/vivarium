// The keys of the copy, in the iOS Keychain: readable on this device only, after its first unlock, so that the turns in the background
// can ask for them. A key is handed to the engine and nowhere else: nothing here logs it, shows it or writes it down.
import * as SecureStore from 'expo-secure-store';
import type { PhoneKeys } from 'vivarium-bridge';
import { gaveUp } from '../../platform/record';

const OPTIONS = { keychainAccessible: SecureStore.AFTER_FIRST_UNLOCK_THIS_DEVICE_ONLY };

/** The Keychain takes letters, digits, `.`, `-` and `_` as names: the address and the user are written as the codes of their characters. */
export function keyName(address: string, user: string): string {
  const coded = (text: string) => Array.from(text, (character) => (character.codePointAt(0) ?? 0).toString(16)).join('-');
  return `vivarium.copy.${coded(address)}_${coded(user)}`;
}

export const phoneKeys: PhoneKeys = {
  key(address: string, user: string) {
    try {
      return SecureStore.getItem(keyName(address, user), OPTIONS) || undefined;
    } catch {
      gaveUp('cloud-key-read');
      return undefined;
    }
  },
  keep(address: string, user: string, key: string) {
    try {
      SecureStore.setItem(keyName(address, user), key, OPTIONS);
      return true;
    } catch {
      gaveUp('cloud-key-keep');
      return false;
    }
  },
  // Kept as nothing, at once: a new one may be kept right after, and an empty one counts as none.
  forget(address: string, user: string) {
    try {
      SecureStore.setItem(keyName(address, user), '', OPTIONS);
    } catch {
      // It stays until another takes its place.
      gaveUp('cloud-key-forget');
    }
  },
};
