// P2 Biblioteca: the author's trees as cards, the one in progress ringed in moss; «Nuevo árbol» and «Traer un árbol» wait for a later wave.
import { KiButton } from '@kimen/react-native/ki-button';
import { KiIcon } from '@kimen/react-native/ki-icon';
import { KiProgress } from '@kimen/react-native/ki-progress';
import { router } from 'expo-router';
import { useState } from 'react';
import { Text, View, useWindowDimensions } from 'react-native';

import { useHub } from '../lib/hub-context';
import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { library } from '../model/copy';
import { shellFor } from '../model/layout';
import { firstCopyLine } from '../model/sync';
import { libraryCards, type LibraryCard } from '../model/library';
import { usePalette } from '../theme/palette';
import '../ui/icons';
import { Card, Group, Row, Sec, prose } from '../ui/kit';
import { Detail } from '../shell/wide';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../shell/phone';

function Cover({ card, wide }: { card: LibraryCard; wide: boolean }) {
  const p = usePalette();
  return (
    <View
      style={{
        width: wide ? 64 : 52,
        height: wide ? 84 : 68,
        borderRadius: 8,
        backgroundColor: p.hiloBg[card.tone],
        alignItems: 'center',
        justifyContent: 'center',
      }}
    >
      <Text style={[prose(false), { fontSize: 30, color: p.hilo[card.tone] }]}>{card.initial}</Text>
    </View>
  );
}

function TreeCard({ card, wide, onOpen, width }: { card: LibraryCard; wide: boolean; onOpen: () => void; width?: number }) {
  const p = usePalette();
  return (
    <Card testID={`tree-${card.id}`} ring={card.current} onPress={onOpen} style={{ flexDirection: 'row', gap: 14, width }}>
      <Cover card={card} wide={wide} />
      <View style={{ flex: 1, minWidth: 0 }}>
        <Text style={[prose(), { fontSize: 19, lineHeight: 24, color: p.ink }]}>{card.title}</Text>
        {card.kind ? <Text style={{ fontSize: 13, lineHeight: 21, marginTop: 2, color: p.ink2 }}>{card.kind}</Text> : null}
        {card.progress ? <Text style={{ fontSize: 13, lineHeight: 21, marginTop: 4, color: p.ink3 }}>{card.progress}</Text> : null}
        {card.total > 0 ? (
          <View style={{ marginTop: 8 }}>
            <KiProgress value={card.published} max={card.total} label={library.progress} />
          </View>
        ) : null}
      </View>
    </Card>
  );
}

function useCards(): { cards: LibraryCard[]; ready: boolean; open: (id: string) => void } {
  const { reading, choose } = useSpace();
  const cards = reading ? libraryCards(reading.works, reading.views, reading.resumes) : [];
  return {
    cards,
    ready: reading !== null,
    open: (id) => {
      choose(id);
      router.navigate('/ramas');
    },
  };
}

/** The quiet line of the first copy: the phone has no works yet and its Mac is sending them. */
function useFirstCopyLine(): string | null {
  const { mac } = useHub();
  const { reading } = useSpace();
  const { running, progress } = useSync();
  return firstCopyLine({ paired: mac !== null, works: reading?.works.length ?? 0, running, progress });
}

function FirstCopy({ line }: { line: string | null }) {
  const p = usePalette();
  if (!line) return null;
  return (
    <Text testID="sync-first-copy" style={{ fontSize: 15, lineHeight: 21, color: p.ink3, marginBottom: 10 }}>
      {line}
    </Text>
  );
}

/** A library with no trees says so and invites her to start one by talking; while the first copy runs it stays quiet instead. */
export function EmptyLibrary({ wide }: { wide: boolean }) {
  const p = usePalette();
  return (
    <View testID="library-empty" style={{ alignItems: wide ? 'flex-start' : 'center', paddingVertical: wide ? 12 : 28, paddingHorizontal: 4 }}>
      <Text accessibilityRole="header" style={[prose(), { fontSize: 19, lineHeight: 24, color: p.ink }]}>
        {library.noTrees.title}
      </Text>
      <Text style={{ fontSize: 15, lineHeight: 21, marginTop: 4, color: p.ink3 }}>{library.noTrees.line}</Text>
    </View>
  );
}

function PhoneLibrary() {
  const p = usePalette();
  const { cards, ready, open } = useCards();
  const line = useFirstCopyLine();
  const empty = ready && cards.length === 0 && line === null;
  return (
    <PhoneScreen testID="library">
      <NavBar back={{ label: 'Tú', onPress: () => router.navigate('/tu') }} />
      <LargeTitle>{library.title}</LargeTitle>
      <PhoneBody>
        <FirstCopy line={line} />
        {empty ? <EmptyLibrary wide={false} /> : null}
        <View style={{ gap: 10 }}>
          {cards.map((card) => (
            <TreeCard key={card.id} card={card} wide={false} onOpen={() => open(card.id)} />
          ))}
        </View>
        <Sec>{cards.length === 0 ? library.startOne : library.more}</Sec>
        <Group>
          <Row dimmed icon="plus" title={library.newTree.name} detail={library.newTree.detail} testID="new-tree" />
          <Row dimmed icon="folder-down" title={library.bringTree.name} detail={library.bringTree.detail} testID="bring-tree" />
        </Group>
        <View style={{ height: 0, backgroundColor: p.window }} />
      </PhoneBody>
    </PhoneScreen>
  );
}

function WideLibrary() {
  const p = usePalette();
  const { cards, ready, open } = useCards();
  const line = useFirstCopyLine();
  const [inner, setInner] = useState(0);
  const cardWidth = inner > 0 ? (inner - 28) / 3 : undefined;
  return (
    <Detail tone="window" testID="library">
      <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
        <Text accessibilityRole="header" style={[prose(), { paddingLeft: 16, fontSize: 24, color: p.ink }]}>
          {library.title}
        </Text>
        <View style={{ flex: 1 }} />
        <KiButton variant="quaternary" size="sm" disabled start={<KiIcon name="folder-down" />} testID="bring-tree">
          {library.bringTree.name}
        </KiButton>
        <KiButton variant="primary" size="sm" disabled start={<KiIcon name="plus" />} testID="new-tree">
          {library.newTree.name}
        </KiButton>
      </View>
      <View style={{ paddingHorizontal: 28 }}>
        <FirstCopy line={line} />
        {ready && cards.length === 0 && line === null ? <EmptyLibrary wide /> : null}
      </View>
      <View style={{ paddingHorizontal: 28 }} onLayout={(event) => setInner(event.nativeEvent.layout.width - 56)}>
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 14, marginTop: 8 }}>
          {cards.map((card) => (
            <TreeCard key={card.id} card={card} wide onOpen={() => open(card.id)} width={cardWidth} />
          ))}
        </View>
      </View>
    </Detail>
  );
}

export function Library() {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar' ? <WideLibrary /> : <PhoneLibrary />;
}
