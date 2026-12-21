// P18 Canon: the transcripts the work is built on, read by who says what to whom. It stays on this device, in the work's folder; it
// is never published or copied to the work. «Atribuir con la IA» asks the Mac, which runs the desktop's attribution; what the AI
// proposes of each line is drawn beside it, from the Mac's answer, for her to confirm or leave as it is.
import { router, useLocalSearchParams } from 'expo-router';
import { useEffect, useMemo, useRef, useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { emptyQuery, isAsked } from '@ui/rules/canon';

import { es } from '@ui/copy/es';

import { useReads } from '../lib/use-roots';
import { useSpace } from '../lib/space-context';
import { episodeRows, hitRow, reader, resultsLine, type LineRow } from '../model/canon';
import { ai as aiWords, roots as copy } from '../model/copy';
import { proposalsOf, type LineDecision, type ProposalLine } from '../model/entries';
import { Pill } from '../review/comments';
import { shellFor } from '../model/layout';
import { attempt, readCanonDocument, readCanonDocuments, readCanonSearch } from '../model/roots-reads';
import { NavBar, PhoneScreen } from '../shell/phone';
import { Detail } from '../shell/wide';
import { usePalette } from '../theme/palette';
import { Foot, Group, Row, Sec } from '../ui/kit';
import { BarButton, BarTitle, Chips, DetailBar, TextButton, tone } from '../ui/roots-kit';
import { SearchField } from './Roots';
import { useAttribution, type AttributionController } from './use-attribution';

/** What the AI proposed of a line, under it: who it says speaks, why, and her two answers, as the desktop's reader draws them. */
function Proposed({ id, proposal, busy, onDecide }: { id: string; proposal: ProposalLine; busy: boolean; onDecide: (line: string, action: LineDecision) => void }) {
  const p = usePalette();
  return (
    <View testID={`canon-proposal-${id}`} style={{ marginTop: 6, gap: 2 }}>
      <Text style={{ fontSize: 13, lineHeight: 18, fontWeight: '600', color: p.ink2 }}>{proposal.who}</Text>
      <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{proposal.reason}</Text>
      <View style={{ flexDirection: 'row', gap: 6, marginTop: 6 }}>
        <Pill label={es.canon.confirm} variant="secondary" disabled={busy} onPress={() => onDecide(id, proposal.confirm)} testID={`canon-confirm-${id}`} />
        <Pill label={es.canon.dismiss} variant="quiet" disabled={busy} onPress={() => onDecide(id, { kind: 'dismiss' })} testID={`canon-dismiss-${id}`} />
      </View>
    </View>
  );
}

/** `.vm-line`: who speaks in their tone, and what is said. */
function Line({ row, document, proposed }: { row: LineRow; document?: string; proposed?: React.ReactNode }) {
  const p = usePalette();
  const colours = tone(p, row.tone);
  return (
    <View style={{ flexDirection: 'row', gap: 10, paddingVertical: 9, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ width: 78, paddingTop: 2, fontSize: 12, fontWeight: '600', color: colours.ink }}>{row.who}</Text>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{row.text}</Text>
        {document ? <Text style={{ fontSize: 13, color: p.ink3 }}>{document}</Text> : null}
        {proposed}
      </View>
    </View>
  );
}

/** How the attribution stands, or what waits for the Mac, with the way to take it back. */
function AttributionNote({ ctl }: { ctl: AttributionController }) {
  const p = usePalette();
  const line = ctl.trouble ?? ctl.note;
  if (!line) return null;
  return (
    <View testID="canon-attribution" style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginTop: 4, marginBottom: 2 }}>
      <Text accessibilityLiveRegion="polite" style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, color: ctl.trouble ? p.warn : p.ink3 }}>{line}</Text>
      {ctl.waiting ? (
        <Pressable accessibilityRole="button" accessibilityLabel={aiWords.discard} hitSlop={8} onPress={() => ctl.discard(ctl.waiting?.id ?? '')} testID="canon-attribution-discard">
          <Text style={{ fontSize: 13, color: p.moss }}>{aiWords.discard}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

/** A launch of the journeys may press «Atribuir» once, and confirm the first proposal once it is drawn: only in an E2E build. */
function useLaunchPresses(ctl: AttributionController): void {
  const { attribute: asked, confirm } = useLocalSearchParams<{ attribute?: string; confirm?: string }>();
  const done = useRef({ attribute: false, confirm: false });
  const e2e = process.env.EXPO_PUBLIC_E2E === '1';
  useEffect(() => {
    if (!e2e || asked !== '1' || done.current.attribute || !ctl.canAttribute) return;
    done.current.attribute = true;
    void ctl.attribute();
  }, [e2e, asked, ctl.canAttribute, ctl.attribute]);
  useEffect(() => {
    const first = ctl.view?.lines.find((line) => line.proposal !== null);
    if (!e2e || confirm !== '1' || done.current.confirm || !first?.proposal) return;
    done.current.confirm = true;
    void ctl.decide(first.id, { kind: 'confirm', speaker: first.proposal.speaker, addressee: first.proposal.addressee });
  }, [e2e, confirm, ctl.view, ctl.decide]);
}

function useCanon() {
  const reads = useReads();
  // A sync that brought the Mac's text of a document (a line she confirmed) reads the canon again.
  const { current, reading } = useSpace();
  const { work, doc } = useLocalSearchParams<{ work?: string; doc?: string }>();
  const id = work ?? current?.id ?? '';
  const documents = useMemo(() => (reads && id && reading ? (attempt(() => readCanonDocuments(reads, id)) ?? []) : []), [reads, id, reading]);
  const [chosen, choose] = useState<string | null>(doc ?? null);
  const open = documents.find((item) => item.id === chosen) ?? documents.find((item) => item.attributed < item.lines) ?? documents.at(-1) ?? null;
  const view = useMemo(() => (reads && id && open ? attempt(() => readCanonDocument(reads, id, open.id)) : null), [reads, id, open]);
  return { reads, id, documents, open, view, choose };
}

export function CanonScreen() {
  const { width } = useWindowDimensions();
  const p = usePalette();
  const { reads, id, documents, open, view: mine, choose } = useCanon();
  const ai = useAttribution(id, mine);
  useLaunchPresses(ai);
  const view = ai.view;
  const proposals = useMemo(() => (view ? proposalsOf(view) : new Map<string, ProposalLine>()), [view]);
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
          <AttributionNote ctl={ai} />
          <View>
            {model.lines.map((row) => {
              const proposal = proposals.get(row.key);
              return <Line key={row.key} row={row} proposed={proposal ? <Proposed id={row.key} proposal={proposal} busy={ai.deciding !== null} onDecide={(line, action) => void ai.decide(line, action)} /> : null} />;
            })}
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
          <BarButton label={copy.canon.attributeAi} icon="sparkles" disabled={!ai.canAttribute} onPress={() => void ai.attribute()} testID="bar-attribute" />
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
      <NavBar back={{ label: 'Raíces', onPress: () => router.back() }} title={<BarTitle>{copy.canonTitle}</BarTitle>} actions={<TextButton label={copy.canon.attribute} disabled={!ai.canAttribute} onPress={() => void ai.attribute()} testID="canon-attribute" />} />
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

