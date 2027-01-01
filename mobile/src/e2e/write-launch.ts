// What a launch of the screenshots and the journeys asks of the writing screen, where nothing can be tapped: steps on the screen, a
// menu or a review opened as it opens, words added to a root, and the proof runs. A normal build holds none of it.
import { useEffect, useEffectEvent, useRef } from 'react';
import { asName } from '@ui/rules/roots/add-to-root';

import type { WriteLaunch } from '../features/writing/Write';
import type { PartDesk } from '../features/writing/use-part-actions';
import { useRequest } from '../space/routes';
import { useLaunchAsks } from './ask';
import { useCoverLaunch } from './cover';
import { runProof } from './editor-proof';
import { runRotateProof } from './rotate-proof';
import { runSaveProof } from './save-proof';
import { runSpellingProof } from './spelling-proof';
import { useStep } from './steps';

/** The steps a plan names. */
function useScreenSteps({ screen, panels, review, actions }: PartDesk) {
  const open = screen.part !== null;
  useStep('menu', () => panels.setMenu(true), open);
  useStep('held', () => panels.setHeld({ index: 0, words: screen.label, release: 'onlyMe' }), open);
  useStep('approve', actions.approveText, screen.part?.status === 'draft');
  // The card reads the work's templates before it is asked for.
  useStep('load-roots', () => review.mentions.loadRoots(), open);
  useStep('whole', () => panels.setWhole(true), open);
}

/** The menu of a marked word, and the review, the chat or the close in front, once each. */
function useOpening({ spell, panel }: WriteLaunch, { screen, panels, review, actions }: PartDesk) {
  const spelled = useRef(false);
  const { words, goTo } = review.spelling;
  useEffect(() => {
    if (!spell || spelled.current) return;
    const index = words.indexOf(spell);
    if (index < 0) return;
    spelled.current = true;
    goTo(index);
  }, [spell, words, goTo]);
  const launch = () => {
    if (panel === 'close') panels.setClosing(true);
    else if (panel === 'chat') void actions.openChat();
    else if (panel === 'draft') void review.draft.load();
    else if (panel === 'publish') void actions.publishPart();
    else if (panel === 'approve') void review.second.approve();
    else if (panel) void actions.openPanel(panel);
  };
  useRequest(panel, launch, screen.part !== null);
}

/** «Añadir a una raíz»: the words first, and the root once the roots are there to choose. */
function useAdding(opens: WriteLaunch['opens'], { screen, review, actions }: PartDesk) {
  const { part, shown } = screen;
  const { loadRoots } = review.mentions;
  const { addition } = actions;
  const kept = useRef(false);
  const keep = useEffectEvent(() => {
    if (!opens?.keep || kept.current || !part || !shown) return;
    kept.current = true;
    loadRoots();
    void addition.open(opens.keep, opens.keepAs === 'new' ? asName(opens.keep) : null);
  });
  useEffect(() => keep(), [opens?.keep, part, shown]);
  const choose = useEffectEvent(() => {
    const root = addition.asked?.step.name === 'choose' ? addition.asked.options.roots.find((one) => one.id === opens?.keepAs) : undefined;
    if (root) addition.choose(root);
  });
  const step = addition.asked?.step.name;
  useEffect(() => choose(), [step]);
}

/** «Uno a uno», once the reading of «Revisar» is there. */
function useOneByOne(opens: WriteLaunch['opens'], { review }: PartDesk) {
  const { report, steps, oneByOne } = review.now;
  const stepped = useRef(false);
  useEffect(() => {
    if (!opens?.step || stepped.current || !report || steps.length === 0) return;
    stepped.current = true;
    oneByOne();
  }, [opens?.step, report, steps.length, oneByOne]);
}

function useProof(proof: WriteLaunch['proof'], { screen }: PartDesk) {
  const { handle, space, work, partId, part, session } = screen;
  const { saver } = session;
  const prove = useEffectEvent(() => {
    if (!proof || !space || !part) return;
    if (proof === 'save') void runSaveProof({ handle, space, work, part: partId, saver });
    else if (proof === 'rotate') void runRotateProof({ handle, space, work, part: partId, saver });
    else if (proof === 'spelling') void runSpellingProof({ handle, space, work });
    else void runProof({ handle, source: space.documentBytes(work, partId) });
  });
  useEffect(() => prove(), [proof, space, part?.id]);
}

/** Carries out a launch, and answers what it opens of the header image. */
export function useWriteLaunch(launch: WriteLaunch, desk: PartDesk, header: { readonly add: () => void; readonly save: () => void }): 'actions' | 'describe' | undefined {
  const { screen, panels, review } = desk;
  const { opens } = launch;
  useCoverLaunch(opens?.cover, review.cover, screen.part !== null, { menu: () => panels.setMenu(true), ...header });
  useLaunchAsks(launch.asks ?? {}, screen.part !== null, review.chat, review.draft, review.placement);
  useScreenSteps(desk);
  useOpening(launch, desk);
  useAdding(opens, desk);
  useOneByOne(opens, desk);
  useProof(launch.proof, desk);
  return opens?.cover?.includes('actions') ? 'actions' : opens?.cover?.includes('describe') ? 'describe' : undefined;
}
