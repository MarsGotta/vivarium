// What the page says when it has no results to list: before a search, while the first one takes long, when nothing is found
// and when the search does not answer (MovilBuscarNotas). Over any of them, what could not be looked at.
import { useState, type ReactNode } from 'react';
import { Pressable, Text, View } from 'react-native';
import type { SearchReport } from '@engine/bindings';

import { es, fill } from '@ui/copy/es';
import { totalOf } from '@ui/rules/search';
import { areaName, introWords, unreadNames } from '@ui/rules/search-faces';
import type { SearchSession, SearchState } from '../model/search';
import { usePalette } from '../theme/palette';
import { TextAction, useWide } from '../ui/board';
import { Icon } from '../ui/Icon';
import { Group, Row, Sec } from '../ui/kit';
import { HealthSheet, useHealth } from '../screens/Health';
import { useWorkViews } from '../screens/Vistas';

const words = es.search;

function First({ session, state }: { session: SearchSession; state: SearchState }) {
  const p = usePalette();
  const wide = useWide();
  const views = useWorkViews().views;
  const intro = introWords(views?.shown.includes('material') ? views.materialName : null);
  return (
    <View testID="search-first">
      <Text style={{ marginTop: wide ? 24 : 12, marginHorizontal: wide ? 0 : 4, fontSize: wide ? 14 : 15, lineHeight: wide ? 22 : 21, color: p.ink2 }}>{intro}</Text>
      {state.recent.length ? (
        <>
          <Sec more={words.forget} onMore={() => session.forget()} testID="search-forget">
            {words.recent}
          </Sec>
          <Group testID="search-recent">
            {state.recent.map((asked) => (
              <Row key={asked} icon="history" title={asked} onPress={() => void session.enter(asked)} testID={`recent-${asked}`} />
            ))}
          </Group>
        </>
      ) : null}
    </View>
  );
}

/** The shape of the results while the first answer is on its way, once it has taken long enough to say so. */
function Waiting() {
  const p = usePalette();
  const bar = (width: `${number}%`, height: number) => <View style={{ width, height, borderRadius: 5, backgroundColor: p.sunk }} />;
  return (
    <View testID="search-waiting" importantForAccessibility="no-hide-descendants" accessibilityElementsHidden style={{ marginTop: 18, gap: 18, marginHorizontal: 4 }}>
      {[['34%', '92%'], ['40%', '78%'], ['30%', '86%']].map(([name, sentence]) => (
        <View key={name} style={{ gap: 8 }}>
          {bar(name as `${number}%`, 12)}
          {bar(sentence as `${number}%`, 15)}
        </View>
      ))}
    </View>
  );
}

function Says({ title, hint, children }: { title: string; hint?: string; children?: ReactNode }) {
  const p = usePalette();
  return (
    <View testID="search-says" accessibilityLiveRegion="polite" style={{ marginTop: 16, marginHorizontal: 4 }}>
      <Text style={{ fontSize: 15, lineHeight: 21, fontWeight: '600', color: p.ink }}>{title}</Text>
      {hint ? <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{hint}</Text> : null}
      {children ? <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 18, marginTop: 4 }}>{children}</View> : null}
    </View>
  );
}

/** The project is read for its health only once she asks to see it. */
function Salud({ onClose }: { onClose: () => void }) {
  return <HealthSheet visible onClose={onClose} health={useHealth()} />;
}

function Unread({ session, report }: { session: SearchSession; report: SearchReport }) {
  const p = usePalette();
  const [open, setOpen] = useState(false);
  const said = fill(report.counts.total ? words.unread : words.unreadOne, { names: unreadNames(report.unread) });
  return (
    <View testID="search-unread" style={{ flexDirection: 'row', gap: 10, marginTop: 12, paddingVertical: 10, paddingHorizontal: 12, borderRadius: 12, backgroundColor: p.sunk }}>
      <Icon name="info" size={16} color={p.ink2} />
      <View style={{ flex: 1 }}>
        <Text accessibilityLiveRegion="polite" style={{ fontSize: 14, lineHeight: 20, color: p.ink }}>{said}</Text>
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 18 }}>
          <TextAction label={words.retry} onPress={() => void session.run()} testID="search-unread-retry" />
          <TextAction label={words.health} onPress={() => setOpen(true)} testID="search-health" />
        </View>
      </View>
      {open ? <Salud onClose={() => setOpen(false)} /> : null}
    </View>
  );
}

/** The words of a phrase that is written nowhere as it stands, each with how often it is. */
function Alone({ session, report }: { session: SearchSession; report: SearchReport }) {
  const p = usePalette();
  return (
    <Says title={words.notPhrase} hint={words.oneWord}>
      {report.words.map(({ word, count }) => (
        <Pressable key={word} testID={`word-${word}`} accessibilityRole="button" onPress={() => void session.enter(word)} style={{ minHeight: 44, justifyContent: 'center' }}>
          <Text style={{ fontSize: 15, fontWeight: '500', color: p.moss }}>{fill(words.word, { word, count: String(count) })}</Text>
        </Pressable>
      ))}
    </Says>
  );
}

function Empty({ session, state }: { session: SearchSession; state: SearchState }) {
  const { answer, filter } = state;
  const materialName = useWorkViews().views?.materialName ?? '';
  if (state.failed) {
    return (
      <Says title={words.failed} hint={words.failedHint}>
        <TextAction label={words.retry} onPress={() => void session.run()} testID="search-retry" />
      </Says>
    );
  }
  if (!answer) return state.searching ? <Waiting /> : <First session={session} state={state} />;
  const { counts } = answer.report;
  if (counts.total === 0) {
    return answer.report.words.length ? <Alone session={session} report={answer.report} /> : <Says title={fill(words.none, { words: answer.words })} hint={words.noneHint} />;
  }
  if (filter === null || totalOf(counts, filter) > 0) return null;
  const all = counts.total === 1 ? words.seeOne : fill(words.seeAll, { count: String(counts.total) });
  return (
    <Says title={fill(words.nothingIn, { area: areaName(filter, materialName) })}>
      <TextAction label={all} onPress={() => session.filterBy(null)} testID="search-see-all" />
    </Says>
  );
}

export function SearchStates({ session, state }: { session: SearchSession; state: SearchState }) {
  const report = state.answer?.report;
  return (
    <>
      {report?.unread.length ? <Unread session={session} report={report} /> : null}
      <Empty session={session} state={state} />
    </>
  );
}
