// The page of «Descubrimientos» and the one way it changes: each change is one version of a root, says so and can be taken back.
import { router } from 'expo-router';
import { useState } from 'react';
import { discoveries as copy } from '@ui/copy/discoveries';
import { answeredBy, type Selection } from '@ui/rules/discoveries-act';
import type { DiscoveryChange } from '@engine/bindings';

import { today } from '../model/clock';
import { readDiscoveries, type DiscoveryPage, type Receipt } from '../model/discoveries';
import { useSpace } from './space-context';
import { useEngine } from './use-fresh';

export interface Save {
  readonly secret: string;
  readonly change: DiscoveryChange;
  /** What the notice says once it is saved; none says nothing. */
  readonly said: string;
}

export interface Notice {
  readonly text: string;
  readonly action: string | null;
  readonly second: string | null;
  readonly act: () => void;
}

/** A moment just placed in a part already written, whose sentence has yet to be pointed at. */
export interface Written {
  readonly secret: string;
  readonly part: string;
}

export function useDiscoveries(work: string) {
  const { space, reading } = useSpace();
  const [changes, setChanges] = useState(0);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [written, setWritten] = useState<Written | null>(null);
  const [unsaved, setUnsaved] = useState<Save | null>(null);
  const page = useEngine<DiscoveryPage | null>(() => (space && work ? readDiscoveries(space, work, today()) : null), [space, work, changes, reading]);
  const reread = () => setChanges((count) => count + 1);
  const openPart = (part: string) => router.navigate({ pathname: '/escribir', params: { work, part } });

  const aside = (key: string, fact: string) => {
    space?.setMetricsAside(work, JSON.stringify({ kind: 'question', key, fact }));
    reread();
  };

  const takeBack = (undo: string) => {
    setNotice(null);
    try {
      space?.undoAddition(work, undo);
    } catch {
      setNotice({ text: copy.undoFailed, action: null, second: null, act: () => undefined });
    }
    reread();
  };

  /** `inPanel` says that the panel is open, which then asks for the sentence itself. */
  const told = (save: Save, receipt: Receipt, inPanel: boolean) => {
    const part = receipt.written && save.change.kind === 'place' ? save.change.part : null;
    if (part !== null && inPanel) setWritten({ secret: save.secret, part });
    else if (part !== null) {
      setNotice({ text: copy.written, action: copy.pointAt, second: copy.notNow, act: () => openPart(part) });
      return;
    }
    if (save.said) setNotice({ text: save.said, action: copy.undo, second: null, act: () => takeBack(receipt.undo) });
  };

  /** True when it was saved. */
  const save = (change: Save, inPanel: boolean): boolean => {
    if (!space || !page) return false;
    setNotice(null);
    setWritten(null);
    setUnsaved(null);
    try {
      for (const look of answeredBy(page.read, change.secret, change.change)) {
        space.setMetricsAside(work, JSON.stringify({ kind: 'question', key: look.key, fact: look.fact }));
      }
      told(change, JSON.parse(space.changeDiscovery(work, change.secret, JSON.stringify(change.change))) as Receipt, inPanel);
    } catch {
      setUnsaved(change);
      setNotice({ text: copy.saveFailed, action: copy.retry, second: null, act: () => save(change, inPanel) });
      reread();
      return false;
    }
    reread();
    return true;
  };

  /** «Quitar» of an old note; false when its file could not be taken out. */
  const removeNote = (id: string, revision: string): boolean => {
    try {
      space?.removeNote(work, id, revision);
      return true;
    } catch {
      return false;
    } finally {
      reread();
    }
  };

  const remember = (path: boolean) => {
    try {
      space?.rememberRoute(work, path);
    } catch {
      // Only which way of looking comes up first.
    }
  };

  return { work, page, notice, setNotice, written, setWritten, unsaved, save, aside, openPart, remember, removeNote };
}

export type DiscoveryController = ReturnType<typeof useDiscoveries>;
export type { Selection };
