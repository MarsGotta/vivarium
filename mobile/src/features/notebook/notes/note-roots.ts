// «Añadir a una raíz» over the words she has selected in a note, born with the note as its source.
import { useRef, useState } from 'react';
import type { RootCatalogue } from '@engine/bindings';
import type { OpenNote } from '@ui/rules/notebook/note-writing';

import type { NoteStore } from '../note-store';
import { openRoot } from '../../../space/routes';
import { useSpace } from '../../../space/space-context';
import { useAddition } from '../../roots/use-addition';

export function useNoteRoots(note: OpenNote, store: NoteStore) {
  const { space } = useSpace();
  const [catalogue, setCatalogue] = useState<RootCatalogue | null>(null);
  const latest = useRef(note);
  latest.current = note;
  const saver = useRef({
    flush: async () => void store.flush(latest.current.work, latest.current.key),
    get state() {
      return store.note(latest.current.work, latest.current.key)?.state === 'rest' ? 'saved' : 'unsaved';
    },
  });
  const ports = { space, work: note.work, part: note.id ?? '', saver };
  const ctl = useAddition(ports, (rootId) => openRoot(note.work, rootId), () => undefined, () => undefined);
  const open = (selected: string, create: string | null = null) => {
    try {
      setCatalogue(space ? (JSON.parse(space.roots(note.work)) as RootCatalogue) : null);
    } catch {
      setCatalogue(null);
    }
    // A new note gets its file here, and with it the name the addition keeps; one that cannot be saved is said there.
    store.flush(note.work, note.key);
    const saved = store.note(note.work, note.key) ?? note;
    void ctl.open(selected, create, saved.title || null, saved.id ?? '');
  };
  return { ctl, catalogue, open };
}
