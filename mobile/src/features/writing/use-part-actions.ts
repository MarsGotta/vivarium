// What she does with the part as a whole, or takes from it: approving and marking it published, «Insertar», «Añadir a una raíz», its
// versions and opening it again when it is locked. The review reads it again by itself once a change of hers is saved.
import { useCallback, useEffect, useEffectEvent } from 'react';
import { useWindowDimensions } from 'react-native';

import type { InsertId, InsertRow } from '@ui/rules/writing/insert';
import { relativeLink } from '@ui/rules/roots/roots';

import { useBarFit } from '../../platform/bar-fit';
import { outcomeOfCall } from '../../space/reviewed';
import { openRoot } from '../../space/routes';
import { usePartBar } from '../../ui/side';
import { useVersions } from '../review/use-versions';
import { useAddition } from '../roots/use-addition';
import type { PanelActions } from './use-panel-actions';
import type { PartOnScreen } from './use-part-on-screen';
import type { PartPanels } from './use-part-panels';
import type { PartReview } from './use-part-review';
import { useTextMenu } from './use-text-menu';

function useApproving({ work, part, node, published, still }: PartOnScreen, { setMenu, setPanel, setClosing }: PartPanels, { together, publish, second }: PartReview, { closePanel }: PanelActions) {
  /** A work that comes out together approves each text and is published whole. */
  const textMenu = useTextMenu({
    work,
    together,
    label: part?.label ?? '',
    status: part?.status ?? null,
    level: node?.level ?? null,
    gender: part?.gender ?? 'feminine',
    copy: publish.copy,
    close: () => setMenu(false),
    closeCycle: () => setClosing(true),
  });
  const approveText = () => {
    setMenu(false);
    closePanel();
    void second.approve();
  };
  /** «Marcar como publicada» from «⋯»: what is said first; a published part opens the close of its cycle. */
  const publishPart = async () => {
    setMenu(false);
    if (published) {
      setClosing(true);
      return;
    }
    const read = await publish.read();
    if (!still()) return;
    if (read === 'done') setPanel('publish');
    else textMenu.notMarked(read);
  };
  /** The part may be marked published from here: a part of the publishable level that is not yet. */
  const markable = part !== null && !published && !together && (node?.publishable ?? false);
  const { cancel: cancelPublishing } = publish;
  /** The part was marked published: its panel closes and the close of its cycle opens. */
  const afterMarking = useCallback(() => {
    cancelPublishing();
    setPanel(null);
    setClosing(true);
  }, [cancelPublishing, setPanel, setClosing]);
  return { textMenu, approveText, publishPart, markable, afterMarking };
}

/** «Insertar» and «Añadir a una raíz»: what goes into the text, or out of it into a root. */
function useInserting({ view, handle, work, partId, node, nodes }: PartOnScreen, { setPanel }: PartPanels, { mentions, ports, standing }: PartReview, { press, openPanel, openChat, askDraft }: PanelActions) {
  const addition = useAddition(ports, (rootId) => openRoot(work, rootId), () => void mentions.refresh(), () => void press('comment'));
  /** «Añadir a una raíz» over the words she has selected. */
  const addSelection = async () => {
    mentions.loadRoots();
    const answer = await handle.current?.ask({ kind: 'selection' });
    if (answer?.selection) await addition.open(answer.selection.quote);
  };
  const newRoot = (name: string) => {
    mentions.loadRoots();
    void addition.open('', name);
  };
  /** A block chosen in «Insertar»: the ones that are the screen's open their own place, the others go into the text. */
  const insertBlock = (id: InsertRow['id'], name: string) => {
    if (id === 'mention') return void openPanel('mention');
    if (id === 'ask') return void openChat();
    setPanel(null);
    const ownPlace: Partial<Record<InsertRow['id'], () => void>> = {
      comment: () => void press('comment'),
      draft: askDraft,
      dictate: () => void press('dictate'),
      root: () => newRoot(''),
      createRoot: () => newRoot(name),
    };
    const open = ownPlace[id];
    if (open) return open();
    if (id !== 'leave' && id !== 'part' && !id.startsWith('pick:')) handle.current?.send({ type: 'block', id: id as InsertId });
  };
  const insert = {
    at: { group: view?.insert?.group ?? null, leaf: node?.level ?? null, scenes: node?.level.hasScenes === true, draft: node?.publishable ?? true, connected: standing !== 'none' },
    parts: nodes.filter((other) => !other.container && other.id !== partId).map(({ id, label }) => ({ id, label })),
    onBlock: insertBlock,
    onPart: (id: string, label: string) => {
      setPanel(null);
      handle.current?.send({ type: 'link', label, href: relativeLink(partId, id) });
    },
  };
  return { addition, addSelection, insert };
}

/** The text was saved while «Revisar» is open: it is read again by itself, as the desktop's panel does. */
function useReadAgain({ session }: PartOnScreen, { panel }: PartPanels, { now }: PartReview) {
  const { report, run: readNow } = now;
  const current = session.saver.current;
  const readAgain = useEffectEvent(() => {
    if (panel === 'review' && report && current?.revision && report.revision !== current.revision && current.state === 'saved') void readNow();
  });
  useEffect(() => readAgain(), [panel, current?.revision, current?.state]);
}

/** The room of the iPad's bar, and what it leaves out as it gets tight. */
function useBar({ partId }: PartOnScreen, { panel }: PartPanels, approve: string | undefined) {
  const { width } = useWindowDimensions();
  const barRoom = usePartBar(panel !== null, approve);
  const barFit = useBarFit(`${partId}|${width}|${panel !== null}|${barRoom.words}`);
  return { barRoom, barFit };
}

export function usePartActions(screen: PartOnScreen, panels: PartPanels, review: PartReview, acts: PanelActions) {
  const { space, work, partId, session } = screen;
  const approving = useApproving(screen, panels, review, acts);
  const bar = useBar(screen, panels, approving.textMenu.approve);
  const versions = useVersions(review.ports, panels.panel === 'versions', acts.closePanel);
  /** «Editar igualmente»: the engine writes it down, and the text is read again, open to her. */
  const unlock = async () => {
    const done = space !== null && outcomeOfCall(() => space.unlockPart(work, partId)).kind === 'done';
    if (done) await session.reread();
    return done;
  };
  useReadAgain(screen, panels, review);
  const inserting = useInserting(screen, panels, review, acts);
  return { ...acts, ...approving, ...bar, ...inserting, versions, unlock };
}

export type PartActions = ReturnType<typeof usePartActions>;

/** The screen's three: what it is about, what is open over it, and what is read and done with it. */
export interface PartDesk {
  readonly screen: PartOnScreen;
  readonly panels: PartPanels;
  readonly review: PartReview;
  readonly actions: PartActions;
}
