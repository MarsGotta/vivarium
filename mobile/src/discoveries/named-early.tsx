// «… sale en 1.2 y no se explica hasta 2.2.» (E160), wherever it is said: in Métricas, in Dónde estamos and on reviewing the part
// where it is named. «Está bien así» sets it aside in all of them, and in Descubrimientos.
import { router } from 'expo-router';
import { useState } from 'react';
import { Text, View } from 'react-native';
import type { Discoveries, DiscoveryLook } from '@engine/bindings';
import { discoveries as copy } from '@ui/copy/discoveries';
import { namedEarly, type EarlyName } from '@ui/rules/discoveries';

import { useSpace } from '../lib/space-context';
import { useEngine } from '../lib/use-fresh';
import { usePalette } from '../theme/palette';
import { Link } from './bits';

/** What is named before it is explained: in `part` alone, or in the whole work. `after` reads it again when it changes. */
export function useNamedEarly(work: string, part: string | null, after?: unknown): readonly EarlyName[] {
  const { space } = useSpace();
  return useEngine(() => {
    try {
      return namedEarly(JSON.parse(space!.discoveries(work)) as Discoveries, part);
    } catch {
      return [];
    }
  }, [space, work, part, after]);
}

/** The lines and what «Está bien así» does, for a page that draws them among its own. */
export function useEarlyLines(work: string, part: string | null, after?: unknown) {
  const { space } = useSpace();
  const [aside, setAside] = useState(0);
  const lines = useNamedEarly(work, part, `${aside} ${JSON.stringify(after ?? null)}`);
  const fine = (look: DiscoveryLook) => {
    space?.setMetricsAside(work, JSON.stringify({ kind: 'question', key: look.key, fact: look.fact }));
    setAside((count) => count + 1);
  };
  return { lines, fine };
}

export const seeNamed = (work: string, line: EarlyName) => router.navigate({ pathname: '/escribir', params: { work, part: line.part } });

/** `part` keeps only what is named there; `after` is whatever the page last read. */
export function NamedEarly({ work, part = null, after }: { work: string; part?: string | null; after?: unknown }) {
  const p = usePalette();
  const { lines, fine } = useEarlyLines(work, part, after);
  if (!lines.length) return null;
  return (
    <View testID="named-early" style={{ marginVertical: 8 }}>
      {lines.map((line) => (
        <View key={line.look.key} style={{ paddingVertical: 8, borderBottomWidth: 1, borderBottomColor: p.line }}>
          <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink }}>
            <Text style={{ fontWeight: '600' }}>{line.name}</Text>
            {line.rest}
          </Text>
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 20 }}>
            <Link label={copy.see} onPress={() => seeNamed(work, line)} testID={`named-see-${line.look.key}`} />
            <Link label={copy.fine} onPress={() => fine(line.look)} testID={`named-fine-${line.look.key}`} />
          </View>
        </View>
      ))}
    </View>
  );
}
