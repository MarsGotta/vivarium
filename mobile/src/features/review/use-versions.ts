// «Ver versiones» of the text on screen, as the Mac's Versiones keeps them: «Ahora» and each version that changed it, one read at a
// time, and recovered with the text of now kept in a version first. The names and dates are the Mac's own rules.
import type { Block, VersionInfo } from '@engine/bindings';
import { NOW, versionName, versionRows, type VersionRow } from '@ui/rules/writing/versions';
import { useCallback, useEffect, useRef, useState } from 'react';

import { nowSeconds } from '../../platform/clock';
import type { ReviewPorts } from '../../editor/part-ports';

/** A version read in place of the list: its text, or why it cannot be read or recovered. */
export interface Read {
  readonly id: string;
  readonly name: string;
  readonly blocks: Block[] | null;
  readonly issue: 'unreadable' | 'notRestored' | null;
}

type Listed = { readonly rows: readonly VersionRow[]; readonly list: readonly VersionInfo[] } | 'failed' | null;

async function listed({ space, work, part, saver }: ReviewPorts): Promise<Listed> {
  if (!space) return 'failed';
  // What she typed is in the file before the list says when it last changed.
  await saver.current?.flush();
  try {
    const list = space.partVersions(work, part).map((one) => ({ id: one.id, at: one.at, subject: one.name, automatic: one.automatic }));
    return { list, rows: versionRows(list, space.partStamp(work, part).modifiedAt, nowSeconds()) };
  } catch {
    return 'failed';
  }
}

function readVersion({ space, work, part }: ReviewPorts, version: VersionInfo): Read {
  const read = { id: version.id, name: versionName(version, nowSeconds()), issue: null };
  try {
    return { ...read, blocks: JSON.parse(space!.versionBlocks(work, part, version.id)) as Block[] };
  } catch {
    return { ...read, blocks: null, issue: 'unreadable' };
  }
}

/** Saves what is typed, recovers the version and reads the file again; says whether it was done. */
async function recovered({ space, work, part, saver, reread }: ReviewPorts, id: string): Promise<boolean> {
  const current = saver.current;
  await current?.flush();
  // Words of hers the file does not hold: nothing is put over them.
  if (!space || current?.changedOutside || current?.state === 'unsaved') return false;
  try {
    space.restoreVersion(work, part, id);
  } catch {
    return false;
  }
  await reread();
  return true;
}

export function useVersions(ports: ReviewPorts, shown: boolean, close: () => void) {
  const [versions, setVersions] = useState<Listed>(null);
  const [read, setRead] = useState<Read | null>(null);
  const [busy, setBusy] = useState(false);
  const held = useRef(ports);
  held.current = ports;
  // Listed again when the panel opens or the screen holds another text, not at every change around it: what she reads stays.
  useEffect(() => {
    setRead(null);
    setVersions(null);
    if (!shown) return undefined;
    let live = true;
    void listed(held.current).then((found) => live && setVersions(found));
    return () => {
      live = false;
    };
  }, [shown, ports.work, ports.part]);
  /** «Ahora» is the text as it is, to write in; any other is read in its place. */
  const choose = useCallback(
    (id: string) => {
      if (id === NOW) return close();
      const version = versions && versions !== 'failed' ? versions.list.find((one) => one.id === id) : undefined;
      if (version) setRead(readVersion(ports, version));
    },
    [versions, ports, close],
  );
  const recover = async () => {
    if (!read?.blocks || busy) return;
    setBusy(true);
    const done = await recovered(ports, read.id);
    setBusy(false);
    if (done) close();
    else setRead({ ...read, issue: 'notRestored' });
  };
  return { versions, read, busy, choose, back: () => setRead(null), recover };
}

export type VersionsController = ReturnType<typeof useVersions>;
