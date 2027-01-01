// What the iPhone and the iPad say of the copy. The rules are the Mac's own (`ui/src/rules/cloud`); what differs is the name of the
// device where the Mac names itself, and how short the word beside the row of «Tú» is.
import type { CloudStatus } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { type BarView, barView, stateView, type StateView } from '@ui/rules/cloud/cloud';

import { phoneCloud } from '../../copy/cloud-copy';
import type { Device } from '../../copy/copy';

export const NO_COPY: CloudStatus = { state: { type: 'notConnected' }, cut: null, address: null, user: null, github: false, caughtUpAt: null, pending: 0, leftOut: [], questions: [], devices: [] };

/** A sentence of the Mac's as this device says it: «este Mac» is «este iPhone». Never for the author's own words. */
export function onDevice(text: string, device: Device): string {
  return text.replace(/\b([Ee])ste Mac\b/g, (_, e: string) => `${e}ste ${device}`);
}

/** What the page with no copy says on this device. */
export function offerIntro(device: Device): string {
  return fill(phoneCloud.intro, { device, other: device === 'iPad' ? 'iPhone' : 'iPad' });
}

/** The line that says how the copy is; null while there is none. */
export function phoneState(status: CloudStatus, now: number, device: Device): StateView | null {
  const view = stateView(status, now);
  if (!view) return null;
  if (status.state.type === 'noRoom') return { ...view, title: fill(phoneCloud.noRoomTitle, { device }), detail: phoneCloud.noRoomWhy };
  return { ...view, title: onDevice(view.title, device), detail: onDevice(view.detail, device) };
}

/** The word on the row of «Copia en la nube», and whether it carries the dot: only «Revisar» does. */
export function rowWord(status: CloudStatus): { readonly word: string; readonly warns: boolean } {
  const bar: BarView | null = barView(status);
  if (bar?.warns) return { word: phoneCloud.review, warns: true };
  if (status.questions.length > 0) return { word: phoneCloud.twoVersions, warns: false };
  if (!bar) return { word: phoneCloud.notConnected, warns: false };
  if (status.state.type === 'upToDate') return { word: es.cloud.state.upToDate, warns: false };
  return { word: bar.text, warns: false };
}

/** The branches of a work where a passage waits to be decided, by id. */
export function askedBranches(status: CloudStatus, workId: string): ReadonlySet<string> {
  return new Set(status.questions.flatMap((question) => (question.kind !== 'deleted' && question.workId === workId && question.branchId ? [question.branchId] : [])));
}
