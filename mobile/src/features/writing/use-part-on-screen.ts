// The part the writing screen is about: what its session holds of it, where it is in the tree, and whether the page has drawn it.
import type { BranchNode } from '@engine/bindings';
import { useRef, useState } from 'react';

import type { EditorHandle } from '../../editor/EditorView';
import { useStill } from '../../platform/use-still';
import { useSpace } from '../../space/space-context';
import type { Asked } from './part-session';
import { useOpenPart } from './use-open-part';

const NO_NODES: readonly BranchNode[] = [];

export function usePartOnScreen(asked: Asked) {
  const { space, reading } = useSpace();
  const handle = useRef<EditorHandle>(null);
  const session = useOpenPart(asked, handle);
  /** The part in the page, which is still the last one while it is being saved: all of the screen is about it, and not yet about the one
   * she has pressed. */
  const { work, part: partId } = session.place.current ?? asked;
  /** The page has drawn a text: until the first one, its shape stands in its place. */
  const [shown, setShown] = useState(false);
  const part = session.opened && 'part' in session.opened ? session.opened.part : null;
  const still = useStill(`${work}/${partId}`);
  const view = reading?.views[work];
  const nodes = view?.nodes ?? NO_NODES;
  const node = nodes.find(({ id }) => id === partId);
  const published = part?.status === 'published';
  const label = part?.label ?? '';
  const gender = part?.gender ?? 'feminine';
  /** A published part keeps its image as it is. */
  const frozen = published && part?.locked === true;
  return { space, reading, view, handle, session, work, partId, hold: `${work}/${partId}`, part, label, gender, published, frozen, nodes, node, still, shown, setShown };
}

export type PartOnScreen = ReturnType<typeof usePartOnScreen>;
