// Métricas (P13): «La historia», who appears and when, and «La escritura», how a part sounds. The engine counts it in the text with
// code; nothing is scored and nothing is asked of a model. What she sets aside is kept in the work's own file, which travels.
import { router, useLocalSearchParams } from 'expo-router';
import { useState, type ReactNode } from 'react';
import { Text, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import { firstOf, oneOf, type PartWords, type Picked } from '@ui/rules/story/metrics-board';
import type { AsideChange, BoardPart, WorkMetrics } from '@engine/bindings';

import { ask } from '../../../space/asked';
import { openPart } from '../../../space/routes';
import { usePartNotes } from './use-part-notes';
import { useNarrative } from '../../../space/use-narrative';
import { useRead } from '../../../space/use-read';
import { useWork } from '../../../space/use-work';
import { NamedEarly } from '../discoveries/named-early';
import { notebook } from '../../../copy/notebook-copy';
import { partWords } from '@ui/rules/story/metrics-board';
import { useSide } from '../../../ui/side';
import { usePalette } from '../../../theme/palette';
import { NoticeBar, useNotice, useWide } from '../../../ui/board';
import { Icon } from '../../../ui/Icon';
import { Btn } from '../../../ui/kit';
import { MetricsGaps } from '../../../ui/skeletons';
import { Page } from '../../../shell/page';
import { Quiet, Seg } from '../../../ui/page-parts';
import { StoryDetail, type StoryPorts } from './metrics-detail';
import { HowTo, Story } from './metrics-story';
import { columnOf, Parts, partsTitle, Writing, type Chosen, type WritingPorts } from './metrics-writing';

type Tab = 'roots' | 'craft';

/** The head of the iPad's list of parts. */
function PartsHead({ words }: { words: PartWords }) {
  const p = usePalette();
  return <Text accessibilityRole="header" style={{ marginBottom: 6, fontSize: 12, fontWeight: '600', color: p.ink3 }}>{partsTitle(words)}</Text>;
}

/** The parts that could not be read, said above the rest, which stays in sight. */
function Unread({ parts, words, onRetry }: { parts: readonly BoardPart[]; words: PartWords; onRetry: () => void }) {
  const p = usePalette();
  const one = oneOf(words).replace(/^./u, (first) => first.toLocaleUpperCase('es'));
  return (
    <>
      {parts.map((part) => (
        <View key={part.id} testID={`unread-${part.id}`} style={{ marginBottom: 12, padding: 12, borderRadius: 12, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised }}>
          <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{fill(es.board.unread, { place: part.place || fill(es.board.unreadIn, { one, holder: part.name }) })}</Text>
          <Text style={{ marginBottom: 8, fontSize: 14, color: p.ink2 }}>{es.board.rest}</Text>
          <Btn small variant="secondary" label={es.board.again} onPress={onRetry} style={{ alignSelf: 'flex-start' }} />
        </View>
      ))}
    </>
  );
}

/** Why there is nothing to draw, in the middle, with the way to begin when there is one. */
function Nothing({ title, detail, children }: { title: string; detail: string; children?: ReactNode }) {
  const p = usePalette();
  return (
    <View testID="metrics-empty" style={{ alignItems: 'center', gap: 10, paddingTop: 56, paddingHorizontal: 24 }}>
      <Icon name="chart-column" size={28} color={p.ink3} />
      <Text accessibilityRole="header" style={{ textAlign: 'center', fontSize: 19, fontWeight: '600', color: p.ink }}>{title}</Text>
      <Text style={{ textAlign: 'center', fontSize: 15, lineHeight: 22, color: p.ink2 }}>{detail}</Text>
      {children}
    </View>
  );
}

/** With no text yet there is nothing to draw, and nothing to fill in either. */
function NoParts({ first, words, work }: { first: BoardPart | undefined; words: PartWords; work: string }) {
  return (
    <Nothing title={es.board.emptyTitle} detail={fill(es.board.emptyDetail, { first: firstOf(words) })}>
      {first ? <Btn small variant="secondary" label={fill(es.board.writeFirst, { first: firstOf(words) })} onPress={() => openPart(work, first.id, first.name)} testID="write-first" /> : null}
    </Nothing>
  );
}

export function Metrics() {
  const { space, work, view } = useWork();
  const wide = useWide();
  // A link may name the tab, and the root whose way is open.
  const asked = useLocalSearchParams<{ tab?: string; root?: string }>();
  const [tab, setTab] = useState<Tab>(asked.tab === 'craft' ? 'craft' : 'roots');
  const [picked, setPicked] = useState<Picked | null>(asked.root ? { kind: 'route', root: asked.root } : null);
  const [chosen, setChosen] = useState<Chosen>({ part: null, word: null, bar: null });
  const [every, setEvery] = useState(false);
  const { notice, say, hush } = useNotice();
  const sidebar = useSide().shown;
  const notes = usePartNotes();
  const workId = work?.id;
  const read = useRead<WorkMetrics>(() => (space && workId !== undefined ? JSON.parse(space.workMetrics(workId)) as WorkMetrics : undefined), [space, workId]);
  const report = read.value;
  const words = partWords(view?.types ?? []);
  const narrative = useNarrative(work?.id ?? '');
  const board = report?.board;

  const setAside = (change: AsideChange): boolean => {
    if (!space || !work) return false;
    const kept = ask<null>(() => space.setMetricsAside(work.id, JSON.stringify(change))).ok;
    if (kept) read.reload();
    return kept;
  };
  const note = (title: string, about: string | null): boolean => !!space && !!work && ask(() => space.createNote(work.id, 'decision', title, about ?? undefined)).ok;

  const seg = (
    <View style={wide && (narrative || tab === 'craft') ? { width: 250 } : undefined}>
      <Seg
        options={[
          { value: 'roots', label: narrative ? es.board.story : es.board.comesOut },
          { value: 'craft', label: es.board.writing },
        ]}
        value={tab}
        onChange={(next: Tab) => {
          setTab(next);
          setPicked(null);
        }}
        label={es.board.tabs}
      />
    </View>
  );
  const missed = board ? <Unread parts={board.unread} words={words} onRetry={read.reload} /> : null;
  const unread = (
    <>
      {missed}
      {work ? <NamedEarly work={work.id} after={read.value} /> : null}
    </>
  );
  const written = !!board && board.columns.length > 0;
  // The parts name no root: there is nobody to draw, and a grid with no rows says nothing.
  const nobody = written && !board.rows.length && !board.sharedNames.length;
  const story: StoryPorts | null = board ? { board, words, notes, pick: setPicked, setAside, note, say } : null;
  const writing: WritingPorts | null = board && work ? { work: work.id, board, words, notes, setAside, talks: view?.insert?.dash !== false } : null;

  let body: ReactNode;
  if (!report || !story || !writing) {
    body = read.failed ? (
      <View style={{ alignItems: 'center', gap: 10, marginTop: 24 }}>
        <Quiet>{es.metrics.unavailable}</Quiet>
        <Btn small variant="secondary" label={es.board.again} onPress={read.reload} />
      </View>
    ) : (
      <MetricsGaps />
    );
  } else if (!written) {
    body = <>{unread}<NoParts first={story.board.unwritten[0]} words={words} work={work?.id ?? ''} /></>;
  } else if (tab === 'craft') {
    body = <Writing ports={writing} chosen={chosen} onChosen={setChosen} tabs={seg} unread={unread} />;
  } else if (nobody) {
    body = <>{seg}{unread}<Nothing title={es.board.noRootsTitle} detail={es.board.noRootsDetail} /></>;
  } else {
    body = <Story work={work?.id ?? ''} story={narrative} ports={story} types={report.types} picked={picked} tabs={<>{seg}{missed}</>} />;
  }

  const detail = story && written && tab === 'roots' && picked ? <StoryDetail ports={story} picked={picked} /> : null;
  const column = wide && writing && written && tab === 'craft' ? columnOf(writing.board, chosen.part) : null;
  return (
    <Page
      testID="metrics"
      title={notebook.metrics}
      back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }}
      max={wide && sidebar ? 720 : 860}
      panel={wide ? (detail ?? (narrative && story && written && !nobody && tab === 'roots' ? <HowTo ports={story} /> : null)) : undefined}
      over={
        <>
          {wide ? null : detail}
          <NoticeBar notice={notice} onDone={hush} />
        </>
      }
    >
      {column && writing ? (
        <View style={{ flexDirection: 'row', gap: 24 }}>
          <View testID="parts-list" style={{ width: 200, paddingTop: 8 }}>
            <PartsHead words={words} />
            <Parts board={writing.board} words={words} chosen={column.part.id} every={every} onEvery={() => setEvery(true)} onChoose={(part) => setChosen({ part, word: null, bar: null })} />
          </View>
          <View style={{ flex: 1 }}>{body}</View>
        </View>
      ) : (
        body
      )}
    </Page>
  );
}
