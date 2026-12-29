// What is this device's own: held notes and root texts, recordings not yet in a work, the last searches and what the copy keeps here.
// It stays in the app's container and out of its documents, which Files shows, so that she neither sees nor deletes it there. It was
// in the documents before: what is found there is brought over once, before anything reads the folder, and nothing is deleted.
import { Directory, File, Paths } from 'expo-file-system';
import { gaveUp } from './record';

const support = (): Directory => new Directory(Paths.document.parentDirectory, 'Library', 'Application Support');

/** Moves into `home` the files it lacks; what it already has stays where it was. */
function moveLacking(from: Directory, home: Directory): void {
  home.create({ intermediates: true, idempotent: true });
  for (const entry of from.list()) {
    if (entry instanceof Directory) moveLacking(entry, new Directory(home, entry.name));
    else if (!new File(home, entry.name).exists) entry.moveSync(new File(home, entry.name));
  }
}

export function deviceFolder(): Directory {
  const home = new Directory(support(), 'device');
  const old = new Directory(Paths.document, 'device');
  if (!old.exists) return home;
  try {
    support().create({ intermediates: true, idempotent: true });
    if (!home.exists) {
      old.moveSync(home);
    } else {
      moveLacking(old, home);
      // What both had is kept too, out of sight and aside, so that what she drops later does not come back from it.
      new Directory(Paths.document, 'device').moveSync(new Directory(support(), `device-before-${Date.now()}`));
    }
    return home;
  } catch {
    // Not moved: it is read where it is, and tried again the next time.
    gaveUp('device-folder-move');
    return home.exists ? home : new Directory(Paths.document, 'device');
  }
}
