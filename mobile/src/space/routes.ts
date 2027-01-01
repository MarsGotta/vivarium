// The ways to a part, a root's page, the map and a thing of the material from the rest of the app. There is one of each screen and it stays
// mounted, so going there again changes only its address: what is asked of it goes with a number that is new each time, and the screen does it
// once (`useRequest`). A tab of the shell takes `push` as `navigate`.
import { router } from 'expo-router';
import { useLayoutEffect, useRef } from 'react';

/** What another screen asks of the part it opens: to be approved, or its versions. */
export type Show = 'approve' | 'versions';

let requests = 0;
const asking = <What extends object>(what: What) => ({ ...what, asked: String(++requests) });

/** The writing screen on a part, or on a document of the work with the name it is called by. */
export function openPart(work: string, part: string, title?: string, show?: Show): void {
  router.push({ pathname: '/escribir', params: { work, part, ...(title === undefined ? {} : { title }), ...(show ? asking({ show }) : {}) } });
}

/** A conversation with the team, over the part it was about. */
export function openConversation(work: string, part: string, title: string, conversation: string): void {
  router.push({ pathname: '/escribir', params: { work, part, title, ...asking({ conversation }) } });
}

/** A root's page, on the property it is asked for when there is one. */
export function openRoot(work: string, root: string, property?: string): void {
  router.push({ pathname: '/raiz', params: { work, root, ...(property ? asking({ property }) : {}) } });
}

/** A note of a work, on the page of the notes. */
export function openNote(work: string, note: string): void {
  router.push({ pathname: '/notas', params: asking({ work, note }) });
}

/** The map, around a root when there is one. */
export function openMap(work: string, centre?: string): void {
  router.push({ pathname: '/mapa', params: { work, ...(centre ? asking({ centre }) : {}) } });
}

/** A thing of the material, on the line a result of the search is in when it comes from there. */
export function openMaterial(work: string, doc: string, line?: string | null): void {
  router.push({ pathname: '/canon', params: { work, ...asking({ doc, ...(line ? { line } : {}) }) } });
}

/** Does what the address of this screen asks, once for each request, as soon as the screen is `ready` for it, and before it is painted. */
export function useRequest(asked: string | undefined, run: () => void, ready = true): void {
  const done = useRef<string | undefined>(undefined);
  const latest = useRef(run);
  latest.current = run;
  useLayoutEffect(() => {
    if (!asked || !ready || done.current === asked) return;
    done.current = asked;
    latest.current();
  }, [asked, ready]);
}
