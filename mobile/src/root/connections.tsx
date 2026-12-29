// «Conexiones» (P6): one line for each other root, joined as on the Mac; a connection with no root of its own says what it is.
import { es, fill } from '@ui/copy/es';
import { joinedLines, joinedSaid, linkedNow, plainConnections, scenesSaid, sinceLabel, type Joined, type RootLink } from '@ui/rules/root-page';
import { branchChoices, referenceTo, resolvePath, sinceOf } from '@ui/rules/properties';
import type { RootRelation } from '@engine/bindings';
import { router } from 'expo-router';
import { useState } from 'react';
import { View } from 'react-native';

import { useEngine } from '../lib/use-fresh';
import { rootPageWords as phone } from '../model/copy';
import { attempt, readRelations, readTogether, type RootsReads } from '../model/roots-reads';
import { openRoot } from '../screens/Roots';
import { Box, Labelled } from '../ui/field';
import { Btn, Group, Row, Sec } from '../ui/kit';
import { Panel } from '../ui/panel';
import { ConnectionDetail, type Ends } from './connection-detail';
import { RootChooser } from './editors-linked';
import type { Shown } from './page';
import { usePagesSpace, type OpenRoot } from './use-root';

const FIRST = 3;

export interface Line extends Joined {
  readonly said: string;
  /** «38 escenas», when they have some together. */
  readonly scenes: string | null;
}

/** Every connection of this root, whichever of the two files writes it. */
function linksOf(open: OpenRoot): RootLink[] {
  const own = open.state.data.connections.map((one) => ({ file: open.root, with: one.with, other: resolvePath(open.root, one.with) ?? '', labels: one.labels }));
  const theirs = open.state.page.incoming.map(({ from, connection }) => ({ file: from, with: connection.with, other: from, labels: connection.labels }));
  return [...own, ...theirs];
}

export function useLines(open: OpenRoot): Line[] {
  const space = usePagesSpace();
  return useEngine(() => {
    const reads = space as unknown as RootsReads;
    const relations: RootRelation[] = attempt(() => readRelations(reads, open.work, open.root)) ?? [];
    const lines = joinedLines({
      relations,
      plain: plainConnections(linksOf(open), open.nodes, open.roots),
      linked: [...linkedNow(open.root, open.state.data.properties, open.nodes, open.roots), ...open.state.page.linkedFrom],
      roots: open.roots,
    });
    return lines.map((line) => {
      const scenes = line.relationId ? attempt(() => readTogether(reads, open.work, line.relationId ?? ''))?.scenes ?? null : null;
      return { ...line, said: joinedSaid(line), scenes: scenesSaid(scenes) };
    });
  }, [space, open.work, open.root, open.state.data, open.state.page, open.nodes]);
}

/** The connections of the page; what a line opens is drawn where the page draws its details. */
export function Connections({ open, show }: { open: OpenRoot; show: (next: Shown) => void }) {
  const lines = useLines(open);
  const [all, setAll] = useState(false);
  const shown = all ? lines : lines.slice(0, FIRST);
  const press = (line: Line) => {
    if (line.plain.length) show({ kind: 'connection', id: line.id });
    else openRoot(open.work, line.relationId ?? line.id);
  };
  return (
    <>
      <Sec more={es.roots.viewOnMap} onMore={() => router.push({ pathname: '/mapa', params: { work: open.work, centre: open.root } })} testID="see-on-map">
        {es.rootPage.side.relations}
      </Sec>
      <Group testID="card-connections">
        {shown.map((line) => (
          <Row key={line.id} title={line.name} detail={line.said} meta={line.scenes ?? undefined} chevron="right" onPress={() => press(line)} testID={`connection-${line.id}`} />
        ))}
        {lines.length > shown.length ? <Row title={fill(phone.more, { count: String(lines.length - shown.length) })} chevron="right" onPress={() => setAll(true)} testID="connections-more" /> : null}
        <Row title={es.rootPage.side.connect} onPress={() => show({ kind: 'connect', ends: { file: open.root, other: null } })} testID="connect" />
      </Group>
    </>
  );
}

/** The connection she opened, while the page still has it. */
export function ShownConnection({ open, id, change, close }: { open: OpenRoot; id: string; change: (ends: Ends) => void; close: () => void }) {
  const line = useLines(open).find((one) => one.id === id);
  return line?.plain.length ? <ConnectionDetail open={open} line={line} change={change} close={close} /> : null;
}

export function ConnectPanel({ open, ends, close }: { open: OpenRoot; ends: Ends; close: () => void }) {
  const copy = es.rootPage.connect;
  const [other, setOther] = useState<string | null>(ends.other);
  const [label, setLabel] = useState('');
  const [since, setSince] = useState<string | null>(null);
  const connect = () => {
    if (!other || !label.trim()) return;
    close();
    const { file } = ends;
    const to = file === open.root ? other : open.root;
    open.session.changeIn(file, { kind: 'connect', with: referenceTo(file, to), label: label.trim(), since: since ? referenceTo(file, since) : null });
  };
  const said = sinceLabel(since ? sinceOf(open.root, referenceTo(open.root, since), open.nodes) : { kind: 'always' });
  return (
    <Panel testID="connect-panel" title={copy.title} close={{ label: copy.cancel, onPress: close }}>
      <Labelled label={copy.and}>
        <RootChooser open={open} accepts={[]} chosen={other ? [other] : []} choose={setOther} />
      </Labelled>
      <Labelled label={copy.label} note={copy.labelHelp}>
        <Box testID="connect-label" accessibilityLabel={copy.label} value={label} onChangeText={setLabel} />
      </Labelled>
      <SinceChoice open={open} said={said} choose={setSince} />
      <Btn wide label={copy.confirm} disabled={!other || !label.trim()} onPress={connect} style={{ marginTop: 14 }} testID="connect-confirm" />
    </Panel>
  );
}

function SinceChoice({ open, said, choose }: { open: OpenRoot; said: string; choose: (branch: string | null) => void }) {
  const [picking, setPicking] = useState(false);
  const pick = (branch: string | null) => (setPicking(false), choose(branch));
  return (
    <View style={{ marginTop: 12, gap: 6 }}>
      <Group>
        <Row title={es.rootPage.connect.valid} meta={said} chevron="down" onPress={() => setPicking(!picking)} testID="connect-since" />
      </Group>
      {picking ? (
        <Group>
          <Row title={es.rootPage.since.always} onPress={() => pick(null)} testID="connect-always" />
          {branchChoices(open.nodes, null).slice(0, 8).map((node) => (
            <Row key={node.id} title={node.code} onPress={() => pick(node.id)} testID={`connect-${node.id}`} />
          ))}
        </Group>
      ) : null}
    </View>
  );
}
