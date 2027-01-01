// «Sabe», «Cómo cambia» and «Aparece» (P6): what the root knows of what others say, everything that holds from a part on, in order,
// and where the work names it.
import { es, fill } from '@ui/copy/es';
import { mentionTally, placesLine } from '@ui/rules/roots/connections';
import { changesOf, knownBy } from '@ui/rules/roots/root-page';
import { resolvePath } from '@ui/rules/roots/properties';
import { Text } from 'react-native';

import { openRoot } from '../../../space/routes';
import { useEngine } from '../../../space/use-fresh';
import { useReads } from '../../../space/use-reads';
import { appearancesOf } from '../root-card';
import { attempt, readMentions } from '../../../space/roots-reads';
import { usePalette } from '../../../theme/palette';
import { Foot, Group, Row, Sec } from '../../../ui/kit';
import { Bars } from '../../../ui/roots-kit';
import { Dot } from './editors-people';
import type { OpenRoot } from './use-root';

function connected(open: OpenRoot) {
  const own = open.state.data.connections.map((one) => ({ file: open.root, other: resolvePath(open.root, one.with) ?? '', labels: one.labels }));
  const theirs = open.state.page.incoming.map(({ from, connection }) => ({ file: from, other: from, labels: connection.labels }));
  return [...own, ...theirs].flatMap((one) => {
    const name = open.roots.find((root) => root.id === one.other)?.name;
    return name ? [{ file: one.file, name, labels: one.labels }] : [];
  });
}

export function Along({ open, show }: { open: OpenRoot; show: (property: string) => void }) {
  const p = usePalette();
  const knows = knownBy(open.root, open.state.page.knows, open.nodes, open.roots);
  const changes = changesOf({ root: open.root, properties: open.state.data.properties, connections: connected(open), knows: open.state.page.knows, nodes: open.nodes, roots: open.roots });
  return (
    <>
      {knows.length ? (
        <>
          <Sec>{es.rootPage.side.knows}</Sec>
          <Group testID="card-knows">
            {knows.map((one) => (
              <Row key={one.id} leading={<Dot state={one.dot} />} title={one.name} meta={one.said} onPress={() => openRoot(open.work, one.id)} testID={`knows-${one.id}`} />
            ))}
          </Group>
        </>
      ) : null}
      {changes.length ? (
        <>
          <Sec>{es.rootPage.side.changes}</Sec>
          <Group testID="card-changes">
            {changes.map((one, index) => (
              <Row
                key={`${one.where}:${one.text}:${index}`}
                leading={<Text style={{ width: 52, fontSize: 13, color: p.ink3 }}>{one.where}</Text>}
                title={one.text}
                onPress={one.property ? () => show(one.property ?? '') : undefined}
                testID={`change-${index}`}
              />
            ))}
          </Group>
        </>
      ) : null}
    </>
  );
}

/** Where the work names the root, by episode, with how many times and where the last one stands. */
export function Appears({ open }: { open: OpenRoot }) {
  const reads = useReads();
  const found = useEngine(() => {
    const mentions = reads ? attempt(() => readMentions(reads, open.work, open.root)) : null;
    const branches = (mentions?.rows ?? []).map((row) => row.branchId);
    return { bars: appearancesOf(open.nodes, mentions), tally: mentionTally(open.nodes, branches, es.roots.connections.plan) };
  }, [reads, open.work, open.root, open.nodes]);
  const { bars, tally } = found;
  if (!bars.length || !tally.count) return null;
  const words = es.roots.connections;
  const counted = fill(tally.count === 1 ? words.appearsOnce : words.appearsIn, { count: String(tally.count), places: placesLine(tally.places, words.and) });
  return (
    <>
      <Sec>{es.rootPage.side.appears}</Sec>
      <Bars bars={bars} testID="card-appearances" />
      <Foot>{[counted, tally.last ? fill(words.last, { label: tally.last }) : null].filter(Boolean).join(' · ')}</Foot>
    </>
  );
}
