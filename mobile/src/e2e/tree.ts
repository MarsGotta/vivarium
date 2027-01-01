// The journeys' way through «Nuevo árbol» without a finger: a launch can name the tree and choose its kind, send a turn, write the
// Semilla by hand, accept every root a reply proposed and create the tree, and it notes how the screen stood for the run to read
// back. It exists only in a build made with `EXPO_PUBLIC_E2E=1`; a normal build holds none of it.
import { File, Paths } from 'expo-file-system';
import { useEffect, useEffectEvent, useRef } from 'react';

import { useAi } from '../features/team/ai-context';
import { useHub } from '../features/phone/hub-context';
import type { NewTreeController } from '../features/library/new-tree/use-new-tree';
import { hasZeed } from '../features/library/new-tree/new-tree';
import { note } from './note';

/** What this process already did: a launch's screen may be mounted twice, and the Mac is asked and the tree created once. Each
 * mount names its conversation, chooses its kind and writes its Semilla by itself, so that whichever mount stays can go on. */
const already = new Set<string>();

/** The steps this launch took, kept in a file the run clears before each launch: a second mount may not share this module's memory. */
function taken(key: string): boolean {
  const file = new File(Paths.document, 'e2e-once.json');
  try {
    const keys = file.exists ? (JSON.parse(file.textSync()) as string[]) : [];
    if (keys.includes(key)) return true;
    if (!file.exists) file.create();
    file.write(JSON.stringify([...keys, key]));
  } catch {
    // A step nobody can remember is taken once in memory.
  }
  return false;
}

function once(key: string | undefined, run: () => void): void {
  if (!key || already.has(key)) return;
  already.add(key);
  if (taken(key)) return;
  run();
}

export function useTreeLaunch(params: Record<string, string | undefined>, ctl: NewTreeController, done: () => void): void {
  const ai = useAi();
  const hub = useHub();
  const named = useRef(false);
  const written = useRef(false);
  const { draft, options } = ctl;
  useEffect(() => {
    if (!options || !draft || named.current) return;
    named.current = true;
    if (params.name) ctl.setName(params.name);
    const [kitId, form] = (params.form ?? '').split(':');
    if (kitId && form) ctl.chooseForm(kitId, form);
    if (params.manual === '1') ctl.setManual(true);
  }, [options, draft, params, ctl]);
  const askAtLaunch = useEffectEvent(() => {
    if (!ctl.ready) return;
    if (params.premise && !written.current) {
      written.current = true;
      ctl.editZeed('premise', params.premise);
    }
    once(params.ask && `ask:${params.ask}`, () => void ctl.send(params.ask ?? ''));
  });
  useEffect(() => askAtLaunch(), [ctl.ready, params, ctl]);
  useEffect(() => {
    if (params.accept !== 'all' || !draft) return;
    draft.roots.forEach((root, index) => root.decision === 'pending' && ctl.decide(index, 'accepted'));
  }, [params.accept, draft, ctl]);
  const createAtLaunch = useEffectEvent(() => {
    if (params.create !== '1' || !draft || ctl.sending !== null || !(ctl.manual || hasZeed(draft))) return;
    if (draft.roots.some((root) => root.decision === 'pending') && params.accept === 'all') return;
    once(`create:${params.name ?? draft.id}`, () => void ctl.create().then(({ created, reason }) => {
      note('new-tree.json', { created, error: reason ?? ctl.error });
      if (created) done();
    }));
  });
  useEffect(() => createAtLaunch(), [params.create, params.accept, draft, ctl, done]);
  // What the Mac's side last said, for the run to read back: the screens never show it.
  useEffect(() => {
    const timer = setInterval(() => note('new-tree-link.json', { link: hub.state, mac: hub.mac !== null, queue: ai.queue.length, lastError: ai.client?.lastError ?? null }), 3000);
    return () => clearInterval(timer);
  }, [ai, hub]);
  useEffect(() => {
    if (!draft) return;
    note('new-tree-state.json', { id: draft.id, name: draft.details.name, turns: draft.turns.length, roots: draft.roots, zeed: draft.zeed, waiting: ctl.waiting.map((item) => ({ state: item.state, text: item.text })), standing: ctl.standing, sending: ctl.sending });
  }, [draft, ctl.waiting, ctl.standing, ctl.sending]);
}
