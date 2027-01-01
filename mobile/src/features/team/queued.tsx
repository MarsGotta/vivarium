// Something she asked the Mac while it is still in the queue: over which part it is seen, and what she can do with it (take it back, and
// ask again for what was refused).
import { Pressable, Text } from 'react-native';

import { useAi } from './ai-context';
import { useSpace } from '../../space/space-context';
import type { Queued } from './ai';
import { ai as words } from '../../copy/copy';
import { DOCUMENT_FILES } from '../documents/docs';
import { usePalette } from '../../theme/palette';

const DOCUMENTS: readonly string[] = Object.values(DOCUMENT_FILES);

/** What she asked for over this part. What is about one the tree no longer has is seen from any part of its work: it has no other place. */
export function useQueued(kind: Queued['kind'], { work, part }: { readonly work: string; readonly part: string }): readonly Queued[] {
  const { queue } = useAi();
  const nodes = useSpace().reading?.views[work]?.nodes;
  const gone = (id: string) => nodes !== undefined && !DOCUMENTS.includes(id) && !nodes.some((node) => node.id === id);
  return queue.filter((item) => item.kind === kind && item.workId === work && (item.branchId === part || gone(item.branchId)));
}

export function QueuedWays({ item, onAgain }: { item: Queued; onAgain?: () => void }) {
  const p = usePalette();
  const { client, refresh } = useAi();
  const way = (label: string, act: () => void) => (
    <Pressable accessibilityRole="button" accessibilityLabel={label} hitSlop={8} onPress={() => { act(); refresh(); }}>
      <Text style={{ fontSize: 13, color: p.moss }}>{label}</Text>
    </Pressable>
  );
  return (
    <>
      {way(words.discard, () => client?.discard(item.id))}
      {item.state === 'refused' ? way(words.retry, () => { client?.askAgain(item.id); onAgain?.(); }) : null}
    </>
  );
}
