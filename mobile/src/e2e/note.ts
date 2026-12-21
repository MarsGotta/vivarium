// What a screenshot run may read back from the phone: a small file in the app's documents, written only in a build made with
// EXPO_PUBLIC_E2E=1. The discovery writes what Bonjour found, and the pairing hook says how the pairing ended.
import { File, Paths } from 'expo-file-system';

export function note(name: string, value: unknown): void {
  try {
    const file = new File(Paths.document, name);
    if (!file.exists) file.create();
    file.write(JSON.stringify(value));
  } catch {
    // A note nobody can write is a note nobody reads.
  }
}
