// What is found out in each part, said on its row, its card and its sheet (P19, P22). The words are the Mac's; moving or deleting
// a part is the engine's to follow, and the page reads again after it.
import { createContext, useContext, type ReactNode } from 'react';
import { Text } from 'react-native';
import type { Discoveries } from '@engine/bindings';
import { foundIn } from '@ui/rules/story/discoveries-scene';

import { useSpace } from '../../../space/space-context';
import { useEngine } from '../../../space/use-fresh';
import { usePalette } from '../../../theme/palette';

const Found = createContext<ReadonlyMap<string, readonly string[]>>(new Map());

/** `after` is whatever the page last read, which a change of hers reads again. */
export function FoundInParts({ work, after, children }: { work: string; after: unknown; children: ReactNode }) {
  const { space } = useSpace();
  const lines = useEngine(() => {
    try {
      const read = JSON.parse(space!.discoveries(work)) as Discoveries;
      return new Map(read.parts.map((part, at) => [part.id, foundIn(read, at)]));
    } catch {
      return new Map<string, string[]>();
    }
  }, [space, work], [after]);
  return <Found.Provider value={lines}>{children}</Found.Provider>;
}

export function useFoundIn(branch: string): readonly string[] {
  return useContext(Found).get(branch) ?? [];
}

export function FoundLines({ branch, size = 13 }: { branch: string; size?: number }) {
  const p = usePalette();
  return (
    <>
      {useFoundIn(branch).map((line, at) => (
        <Text key={at} testID={`found-${branch}`} style={{ fontSize: size, lineHeight: size + 5, color: p.mossInk }}>{line}</Text>
      ))}
    </>
  );
}
