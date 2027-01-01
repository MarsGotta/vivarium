// A connection with no root of its own (P11): every thing it says with since when, the scenes the two share, and what can be
// done with it. With a relationship of its own too, that one opens from here.
import { es, fill } from '@ui/copy/es';
import { sharedSaid, togetherSaid } from '@ui/rules/roots/connections';
import type { Joined } from '@ui/rules/roots/root-page';
import type { PlainConnection } from '@ui/rules/roots/root-page';
import { Text, View } from 'react-native';

import { openRoot } from '../../../space/routes';
import { useEngine } from '../../../space/use-fresh';
import { attempt, readEdge, readTogether } from '../../../space/roots-reads';
import { usePalette } from '../../../theme/palette';
import { Labelled } from '../../../ui/field';
import { Btn, Card } from '../../../ui/kit';
import { Panel } from '../../../ui/panel';
import type { Ends } from './shown';
import { usePagesSpace, type OpenRoot } from './use-root';

/** A connection as the page lists it. */
export interface Line extends Joined {
  readonly said: string;
  /** «38 escenas», when they have some together. */
  readonly scenes: string | null;
}

function useScenes(open: OpenRoot, line: Line): string | null {
  const space = usePagesSpace();
  return useEngine(() => {
    if (!space) return null;
    if (line.relationId) return attempt(() => togetherSaid(readTogether(space, open.work, line.relationId ?? ''), open.nodes));
    return attempt(() => sharedSaid(readEdge(space, open.work, open.root, line.id)));
  }, [space, open.work, open.root, line.id, line.relationId, open.nodes]);
}

function Said({ label, value, note }: { label: string; value: string; note?: string }) {
  const p = usePalette();
  return (
    <Labelled label={label} note={note}>
      <Text style={{ fontSize: 17, color: p.ink }}>{value}</Text>
    </Labelled>
  );
}

interface Props {
  readonly open: OpenRoot;
  readonly line: Line;
  readonly change: (ends: Ends) => void;
  readonly close: () => void;
}

/** What can be done with one of the connections the two have. */
function Actions({ open, line, one, change, close }: Props & { one: PlainConnection }) {
  const copy = es.rootPage.connect;
  const relation = line.relationId;
  const make = () => {
    close();
    const made = open.session.makeRoot(one.file, one.reference);
    if (made) openRoot(open.work, made);
  };
  return (
    <View style={{ marginTop: 14, gap: 8 }}>
      {relation ? (
        <Btn small variant="secondary" label={es.roots.connections.openRoot} onPress={() => (close(), openRoot(open.work, relation))} testID="open-relation" />
      ) : (
        <Btn small variant="secondary" label={copy.makeRoot} onPress={make} testID="make-root" />
      )}
      <Btn small variant="quiet" label={es.rootPage.since.change} onPress={() => change({ file: one.file, other: one.file === open.root ? one.id : open.root })} testID="connection-change" />
      <Btn small variant="quiet" label={copy.disconnect} onPress={() => (close(), open.session.disconnect(one.file, one.reference))} testID="disconnect" />
    </View>
  );
}

export function ConnectionDetail(props: Props) {
  const { open, line, close } = props;
  const copy = es.rootPage.connect;
  const scenes = useScenes(open, line);
  const p = usePalette();
  return (
    <Panel testID="connection-panel" title={fill(es.roots.connections.pair, { name: open.name, other: line.name })} close={{ label: es.rootPage.properties.close, onPress: close }} grouped>
      {line.plain.map((one, at) => (
        <Card key={`${one.file}:${one.reference}`} style={{ marginTop: 10, paddingTop: 2 }}>
          {one.labels.map((given) => (
            <View key={`${given.label}:${given.since}`}>
              <Said label={copy.label} value={given.label} />
              <Said label={copy.popoverValid} value={given.since} />
            </View>
          ))}
          {at === line.plain.length - 1 && scenes ? <Said label={copy.together} value={scenes} /> : null}
          {line.relationId ? null : <Text style={{ marginTop: 8, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{copy.more}</Text>}
          <Actions {...props} one={one} />
        </Card>
      ))}
    </Panel>
  );
}
