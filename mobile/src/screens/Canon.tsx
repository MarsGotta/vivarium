// P18 Canon: the transcripts the work is built on, read by who says what to whom. It stays on this device, in the work's folder; it
// is never published or copied to the work. Asking the AI to attribute the lines waits for the Mac.
import { router, useLocalSearchParams } from 'expo-router';
import { useMemo, useState } from 'react';
import { ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { emptyQuery, isAsked } from '@ui/rules/canon';

import { useReads } from '../lib/use-roots';
import { useSpace } from '../lib/space-context';
import { episodeRows, hitRow, reader, resultsLine, type LineRow } from '../model/canon';
import { roots as copy } from '../model/copy';
import { shellFor } from '../model/layout';
import { attempt, readCanonDocument, readCanonDocuments, readCanonSearch } from '../model/roots-reads';
import { NavBar, PhoneScreen } from '../shell/phone';
import { Detail } from '../shell/wide';
import { usePalette } from '../theme/palette';
import { Foot, Group, Row, Sec } from '../ui/kit';
import { BarButton, BarTitle, Chips, DetailBar, TextButton, tone } from '../ui/roots-kit';
import { SearchField } from './Roots';

/** `.vm-line`: who speaks in their tone, and what is said. */
function Line({ row, document }: { row: LineRow; document?: string }) {
  const p = usePalette();
  const colours = tone(p, row.tone);
  return (
    <View style={{ flexDirection: 'row', gap: 10, paddingVertical: 9, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ width: 78, paddingTop: 2, fontSize: 12, fontWeight: '600', color: colours.ink }}>{row.who}</Text>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{row.text}</Text>
        {document ? <Text style={{ fontSize: 13, color: p.ink3 }}>{document}</Text> : null}
      </View>
    </View>
  );
}

function useCanon() {
  const reads = useReads();
  const { current } = useSpace();
  const { work, doc } = useLocalSearchParams<{ work?: string; doc?: string }>();
  const id = work ?? current?.id ?? '';
  const documents = useMemo(() => (reads && id ? (attempt(() => readCanonDocuments(reads, id)) ?? []) : []), [reads, id]);
  const [chosen, choose] = useState<string | null>(doc ?? null);
  const open = documents.find((item) => item.id === chosen) ?? documents.find((item) => item.attributed < item.lines) ?? documents.at(-1) ?? null;
  const view = useMemo(() => (reads && id && open ? attempt(() => readCanonDocument(reads, id, open.id)) : null), [reads, id, open]);
  return { reads, id, documents, open, view, choose };
}

export function CanonScreen() {
  const { width } = useWindowDimensions();
  const p = usePalette();
  const { reads, id, documents, open, view, choose } = useCanon();
  const [words, setWords] = useState('');
  const asked = { ...emptyQuery(), words: words.trim() };
  const found = useMemo(() => (reads && id && isAsked(asked) ? attempt(() => readCanonSearch(reads, id, asked)) : null), [reads, id, words]);
  const model = view ? reader(view) : null;
  const wide = shellFor(width) === 'sidebar';
  // An iPad held upright leaves the detail too narrow for the list beside the lines: the list then goes over them.
  const columns = width - 320 >= 760;
  const body = (
    <View>
      <SearchField value={words} onChange={setWords} placeholder={copy.canon.search} />
      {found ? (
        <>
          <Sec>{resultsLine(found)}</Sec>
          {found.hits.length ? found.hits.map((hit) => <Line key={`${hit.document}#${hit.line.id}`} row={hitRow(hit)} document={hitRow(hit).document} />) : <Text style={{ color: p.ink3 }}>{copy.canon.none}</Text>}
        </>
      ) : model ? (
        <>
          <Sec more={model.share}>{model.heading}</Sec>
          <View>
            {model.lines.map((row) => (
              <Line key={row.key} row={row} />
            ))}
          </View>
        </>
      ) : null}
      <Foot>{copy.canon.foot}</Foot>
    </View>
  );
  const empty = (
    <View style={{ padding: 28 }}>
      <Text style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{copy.canon.empty}</Text>
      <Text style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink3 }}>{copy.canon.emptyDetail}</Text>
    </View>
  );
  if (wide) {
    return (
      <Detail tone="paper" testID="canon">
        <DetailBar title={copy.canonTitle}>
          <BarButton label={copy.canon.import} icon="file-down" disabled testID="bar-import" />
          <BarButton label={copy.canon.attributeAi} icon="sparkles" disabled testID="bar-attribute" />
        </DetailBar>
        {documents.length ? (
          <ScrollView contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
            <View style={{ flexDirection: columns ? 'row' : 'column', gap: 24 }}>
              <View style={{ width: columns ? 260 : undefined }}>
                <Sec>{copy.canon.episodes}</Sec>
                <Group ring testID="canon-episodes">
                  {episodeRows(documents).map((row) => (
                    <Row key={row.id} title={row.label} meta={row.share} current={open?.id === row.id} onPress={() => choose(row.id)} testID={`episode-${row.id}`} />
                  ))}
                </Group>
              </View>
              <View style={{ flex: 1, minWidth: 0 }}>{body}</View>
            </View>
          </ScrollView>
        ) : (
          empty
        )}
      </Detail>
    );
  }
  return (
    <PhoneScreen testID="canon" paper>
      <NavBar back={{ label: 'Raíces', onPress: () => router.back() }} title={<BarTitle>{copy.canonTitle}</BarTitle>} actions={<TextButton label={copy.canon.attribute} disabled testID="canon-attribute" />} />
      {documents.length ? (
        <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 16 }}>
          {documents.length > 1 ? (
            <Chips
              options={episodeRows(documents).map((row) => ({ id: row.id, label: row.label }))}
              value={open?.id ?? ''}
              onChange={choose}
              label={copy.canon.episodes}
              testID="canon-episodes"
            />
          ) : null}
          {body}
        </ScrollView>
      ) : (
        empty
      )}
    </PhoneScreen>
  );
}

