// What the close of a cycle shows, from what the engine holds of it (`CycleClose`): the proposals a run prepared, grouped as the board
// draws them, with what each would write. The rules and the words are the desktop's (`ui/src/features/workspace/cycle-close.ts`).
import { discoveries } from '@ui/copy/discoveries';
import { es, fill } from '@ui/copy/es';
import type { CloseDecision, CloseProposal, CycleClose } from '@engine/bindings';
import { closeDiff } from '@ui/rules/close-proposal';

import type { AiReply, Standing } from './ai';
import { close as words } from './copy';

/** The close of a part as the Mac holds it (`AiReply`). */
export type CloseReply = Extract<AiReply, { readonly type: 'close' }>;

/** What she asks of the close, as the engine's `CloseStep` writes it. */
export type CloseStep =
  | { readonly kind: 'read' }
  | { readonly kind: 'prepare' }
  | { readonly kind: 'decide'; readonly proposalId: string; readonly choice: CloseDecision }
  | { readonly kind: 'finish' };

export function closeCall(workId: string, branchId: string, id: string, step: CloseStep): string {
  return JSON.stringify({ type: 'close', id, workId, branchId, step });
}

/** Why the close cannot be opened from here now, by how the Mac stands; none when the Mac can be asked. */
export function closeAway(standing: Standing): string | null {
  return standing === 'ready' || standing === 'noAgent' ? null : words.standing[standing];
}

/** What to say of how the last preparation ended, or none when it ended well. */
export function preparedLine(reply: CloseReply): string | null {
  switch (reply.stage) {
    case null:
    case 'done':
    case 'cancelled':
      return null;
    case 'integrityError':
      return es.cycleClose.integrity;
    case 'missing':
    case 'outdated':
    case 'signedOut':
      return words.noTeam;
    default:
      return words.failed;
  }
}

export interface CloseItem {
  readonly id: string;
  readonly title: string;
  /** What the change says in the author's words: the words it adds, or what it replaces them with. */
  readonly detail: string;
  readonly status: CloseProposal['status'];
  /** The exact Markdown that would be written: the original and the proposed. */
  readonly raw: { readonly before: string; readonly after: string };
  readonly rawLine: string;
  /** A discovery is told by who finds it out and its sentence, and may be changed before it is accepted. */
  readonly found: CloseProposal | null;
}

export interface CloseGroup {
  readonly key: 'roots' | 'discovery' | 'where' | 'plan' | 'function' | 'voice';
  readonly title: string;
  readonly items: readonly CloseItem[];
  /** «Aceptar el grupo» is offered while any of its proposals is pending. */
  readonly acceptable: boolean;
}

function itemOf(proposal: CloseProposal): CloseItem {
  const replacement = proposal.edited ?? proposal.replacement;
  const change = closeDiff(proposal.quote, replacement);
  const added = change.added.trim().replace(/\s+/g, ' ');
  const title =
    proposal.voice !== null
      ? es.cycleClose.voiceGroup
      : proposal.kind === 'practice'
        ? es.cycleClose.practiceGroup
        : (proposal.title ?? proposal.section ?? proposal.target);
  const detail = [proposal.rootType, added || replacement.trim().replace(/\s+/g, ' ')].filter(Boolean).join(es.titleBar.crumbSeparator);
  return {
    id: proposal.id,
    title,
    detail,
    status: proposal.status,
    found: proposal.found ? proposal : null,
    raw: { before: proposal.quote, after: replacement },
    rawLine: fill(es.cycleClose.markdown, { before: JSON.stringify(proposal.quote), after: JSON.stringify(replacement) }),
  };
}

/** The groups of the board: the roots, where we are, the plan, what a character moves, and the voice with the practice log. */
export function closeGroups(close: CycleClose): CloseGroup[] {
  const proposals = close.proposals;
  const pick = (test: (proposal: CloseProposal) => boolean): CloseItem[] => proposals.filter(test).map(itemOf);
  const pending = (items: readonly CloseItem[]): boolean => items.some((item) => item.status === 'pending');
  const groups: { key: CloseGroup['key']; title: string; items: CloseItem[] }[] = [
    { key: 'roots', title: es.roots.tab, items: pick((p) => p.title !== null && p.kind !== 'function' && p.kind !== 'discovery') },
    { key: 'discovery', title: discoveries.property, items: pick((p) => p.kind === 'discovery') },
    { key: 'where', title: es.resume.heading, items: pick((p) => p.title === null && p.voice === null && p.kind === 'root') },
    { key: 'plan', title: close.planLabel ?? es.cycleClose.planGroup, items: pick((p) => p.kind === 'plan') },
    { key: 'function', title: es.cycleClose.functionGroup, items: pick((p) => p.kind === 'function') },
    { key: 'voice', title: 'Voz y práctica', items: pick((p) => p.voice !== null || p.kind === 'practice') },
  ];
  return groups.filter((group) => group.items.length > 0).map((group) => ({ ...group, acceptable: pending(group.items) }));
}

/** «Parte (III) publicada. Esto es lo que cambió.» for the phone; the tablet adds which version is saved. */
/** Whether approving a text opens the close of its cycle (E154). Where no Mac was ever paired the close has nothing to show and would
 * stand over the «Deshacer» of the approval: it stays in «⋯». */
export const opensCycle = (together: boolean, standing: Standing): boolean => together && standing !== 'none';

export function subLine(label: string, published: boolean, gender: 'masculine' | 'feminine', approved: string | null = null): string {
  if (approved) return fill(es.cycle.closeApproved, { label, approved });
  const word = gender === 'masculine' ? es.cycleClose.gender.masculine : es.cycleClose.gender.feminine;
  return published ? `${label} ${word}. Esto es lo que cambió.` : fill(es.cycle.closeDraft, { label });
}

export function versionLine(label: string, published: boolean, gender: 'masculine' | 'feminine', version: string): string {
  const word = gender === 'masculine' ? es.cycleClose.gender.masculine : es.cycleClose.gender.feminine;
  return `${published ? `${label} ${word}. ` : ''}Al terminar se guarda la versión «${version}».`;
}

/** «2 de 5 aceptadas · lo que dejes pendiente sigue aquí la próxima vez». */
export function countLine(close: CycleClose): string {
  return fill(es.cycleClose.count, {
    accepted: String(close.proposals.filter((item) => item.status === 'accepted').length),
    total: String(close.proposals.length),
  });
}

export type CloseState =
  /** A run prepared the proposals (on the Mac): they can be decided. */
  | 'prepared'
  /** No run has prepared them: asking for one needs the AI through the Mac. */
  | 'waiting';

export function closeState(close: CycleClose): CloseState {
  return close.prepared ? 'prepared' : 'waiting';
}

/** «Terminar» is offered: nothing prepares the close now and nothing outside Vivarium touched the files while it was prepared. */
export function mayFinish(reply: CloseReply): boolean {
  return !reply.running && reply.stage !== 'integrityError' && canFinish(reply.close);
}

/** «Terminar» saves the version: only when a run prepared the close, the space keeps versions and nothing is pending. */
export function canFinish(close: CycleClose): boolean {
  return close.prepared && close.keepsVersions && !close.proposals.some((item) => item.status === 'pending');
}
