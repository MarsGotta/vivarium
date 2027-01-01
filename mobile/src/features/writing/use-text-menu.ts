// What «⋯» does with a text and its tree (MovilLibre «El menú ··· de un tema»): «Aprobar el tema» and «Copiar el tema» where
// the work comes out together, the close of an approved text's cycle, «Ajustes del árbol» and «Publicar la obra…».
import { lowerFirst } from '@ui/rules/phrases';
import { router } from 'expo-router';
import { useState } from 'react';
import type { CopyReceipt, Gender, TypeInfo } from '@engine/bindings';
import { bookCopy } from '@ui/copy/book';
import { agree, es, fill } from '@ui/copy/es';
import { copyNotice, publishWords } from '@ui/rules/phrases';

import { useLaunchStep } from '../../platform/launch-step';
import { review as words, textMenu } from '../../copy/copy';
import { useNotice } from '../../ui/board';
import type { MenuItem } from './part-menu';
import type { Trouble, usePublish } from '../review/use-review';

export interface TextMenuOf {
  readonly work: string;
  readonly together: boolean;
  /** The open text: its name, its state and what its level is called. */
  readonly label: string;
  readonly status: string | null;
  readonly level: TypeInfo | null;
  readonly gender: Gender;
  readonly copy: ReturnType<typeof usePublish>['copy'];
  readonly close: () => void;
  readonly closeCycle: () => void;
}

const named = (pattern: string, level: TypeInfo): string => {
  const article = agree(es.outside.article, level.gender);
  return fill(pattern, { article: lowerFirst(article), noun: level.noun });
};

export function useTextMenu(of: TextMenuOf) {
  const { notice, say, hush } = useNotice();
  const [publishing, setPublishing] = useState(false);
  useLaunchStep('publish', () => setPublishing(true));
  const unit = of.together && of.level?.noun ? of.level : null;
  const branch = { label: of.label, level: { gender: of.gender, noun: of.level?.noun ?? '' } } as Parameters<typeof copyNotice>[0];
  const copyText = async () => {
    const out = await of.copy();
    if (out.kind !== 'done') return say({ text: copyNotice(branch, out.kind === 'stale' ? 'outside' : 'failed') });
    say({ text: copyNotice(branch, out.receipt as CopyReceipt, false), done: true });
  };
  const item = (id: string, label: string, act: () => void): MenuItem => ({ id, label, onPress: () => (of.close(), act()) });
  const more: MenuItem[] = [
    ...(unit ? [item('copy', named(textMenu.copy, unit), () => void copyText())] : []),
    ...(of.together && of.status === 'approved' ? [item('cycle', words.publish.closeCycle, of.closeCycle)] : []),
    item('settings', es.treeSettings.menu, () => router.push({ pathname: '/ajustes-arbol', params: { work: of.work, from: 'write' } })),
    item('publish-work', bookCopy.menu, () => setPublishing(true)),
  ];
  return {
    /** «Aprobar el tema», for a draft of a work that comes out together. */
    approve: unit && of.status === 'draft' ? named(bookCopy.approve, unit) : undefined,
    more,
    /** «Marcar como publicada» could not begin, and why. */
    notMarked: (why: Trouble) => say({ text: publishWords(branch, es.publish[why === 'stale' ? 'outside' : 'failed']) }),
    notice,
    hush,
    publishing,
    donePublishing: () => setPublishing(false),
  };
}
