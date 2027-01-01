// «Eliminar…» is the Mac's to do: the phone has no Trash like it, and a folder it erased would be erased on the Mac by the next
// sync. The phone asks its Mac, trying its addresses in order; the channel is the Rust bridge's, a port here so Jest runs it.
import { es } from '@ui/copy/es';

import { refusalText } from '../team/ai';
import type { LinkParts, LinkSource } from '../phone/link';
import { library, sync } from '../../copy/copy';
import { chooseText } from '../phone/sync';
import { problemOfError, refusalOf } from '../phone/link';

export interface TrashSpace {
  trashTreeOnMac(link: LinkParts, workId: string): Promise<string>;
}

/** `done`, the Mac's word for why the tree stays, or `away` when no address answers. */
export async function askToTrash(space: TrashSpace, links: LinkSource, workId: string): Promise<string> {
  for (const link of (await links()) ?? []) {
    try {
      return await space.trashTreeOnMac(link, workId);
    } catch (error) {
      const refused = refusalOf(error);
      if (refused !== null) return refused;
      const problem = problemOfError(error);
      if (problem !== 'unreachable') return reasonOfProblem(problem);
    }
  }
  return 'away';
}

function reasonOfProblem(problem: ReturnType<typeof problemOfError>): string {
  if (problem === 'otherVersion') return 'version';
  if (problem === 'refused') return 'forgotten';
  return problem === 'failed' ? 'bad' : 'away';
}

/** Why a tree is still in its place, in words the app and the desktop already say. */
export function stayedBecause(reason: string, conflicts = 1): string {
  const removal = es.library.removal;
  const said: Readonly<Record<string, string>> = {
    away: library.away,
    busy: removal.working,
    open: removal.held,
    held: removal.held,
    conflict: chooseText(Math.max(conflicts, 1)),
    otherSpace: library.otherSpace,
    version: sync.link.version,
    forgotten: sync.link.forgotten,
  };
  return said[reason] ?? refusalText(reason);
}
