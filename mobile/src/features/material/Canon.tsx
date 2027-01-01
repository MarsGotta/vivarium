// P18 Canon: the transcripts the work is built on, read by who says what to whom. It stays on this device, in the work's folder; it
// is never published or copied to the work. «Atribuir con la IA» asks the Mac, which runs the desktop's attribution; what the AI
// proposes of each line is drawn beside it, from the Mac's answer, for her to confirm or leave as it is.
import { router, useLocalSearchParams } from 'expo-router';
import { type ComponentRef, useEffect, useMemo, useRef, useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { emptyQuery, isAsked } from '@ui/rules/material/canon';
import { isMaterial } from '@ui/rules/material/material';

import { es } from '@ui/copy/es';

import { SearchStrip } from '../search/strip';
import { useEngine } from '../../space/use-fresh';
import { useReads } from '../../space/use-reads';
import { useSpace } from '../../space/space-context';
import { episodeRows, hitRow, reader, resultsLine, type LineRow } from './canon-model';
import { ai as aiWords, roots as copy, tabs } from '../../copy/copy';
import { useWorkViews } from '../../space/use-work-views';
import { proposalsOf, type LineDecision, type ProposalLine } from '../team/entries';
import { shellFor } from '../../platform/layout';
import type { Outcome } from '../../platform/waits';
import { attempt, readCanonDocument, readCanonDocuments, readCanonSearch } from '../../space/roots-reads';
import { BarButton, WideBar } from '../../shell/bar';
import { NavBar, PhoneScreen } from '../../ui/phone';
import { Detail } from '../../ui/wide';
import { usePalette } from '../../theme/palette';
import { Bringer, useBrought } from '../../ui/bring';
import { Foot, Group, Row, Sec } from '../../ui/kit';
import { BarTitle, Chips, TextButton, tone } from '../../ui/roots-kit';
import { AnswerWait, WaitButton } from '../../ui/waits';
import { SearchField } from '../roots/Roots';
import { useAttribution, type AttributionController } from './use-attribution';

/** What the AI proposed of a line, under it: who it says speaks, why, and her two answers, as the desktop's reader draws them. */
function Proposed({ id, proposal, busy, onDecide }: { id: string; proposal: ProposalLine; busy: boolean; onDecide: (line: string, action: LineDecision) => Promise<Outcome> }) {
  const p = usePalette();
  return (
    <View testID={`canon-proposal-${id}`} style={{ marginTop: 6, gap: 2 }}>
      <Text style={{ fontSize: 13, lineHeight: 18, fontWeight: '600', color: p.ink2 }}>{proposal.who}</Text>
      <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{proposal.reason}</Text>
      <View style={{ flexDirection: 'row', gap: 6, marginTop: 6 }}>
        <WaitButton small label={es.canon.confirm} doing={es.canon.confirm} variant="secondary" disabled={busy} work={() => onDecide(id, proposal.confirm)} testID={`canon-confirm-${id}`} />
        <WaitButton small label={es.canon.dismiss} doing={es.canon.dismiss} variant="quiet" disabled={busy} work={() => onDecide(id, { kind: 'dismiss' })} testID={`canon-dismiss-${id}`} />
      </View>
    </View>
  );
}

/** `.vm-line`: who speaks in their tone, and what is said. */
function Line({ row, document, proposed, found = false }: { row: LineRow; document?: string; proposed?: React.ReactNode; /** A search took her to it. */ found?: boolean }) {
  const p = usePalette();
  const colours = tone(p, row.tone);
  const brought = useBrought(found);
  return (
    <View ref={brought} testID={found ? 'canon-found' : undefined} style={{ flexDirection: 'row', gap: 10, paddingVertical: 9, borderTopWidth: 1, borderTopColor: p.line, backgroundColor: found ? p.mossWash : 'transparent' }}>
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
  // Each answer of the Mac says that it is still at it.
  if (ctl.running && !ctl.trouble) return <AnswerWait who={es.waits.mac} title={line} beat={ctl.answer} testID="canon-attribution" style={{ marginTop: 4, marginBottom: 2 }} />;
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
  const { canAttribute, attribute: attributeNow, view: drawn, decide } = ctl;
  useEffect(() => {
    if (!e2e || asked !== '1' || done.current.attribute || !canAttribute) return;
    done.current.attribute = true;
    void attributeNow();
  }, [e2e, asked, canAttribute, attributeNow]);
  useEffect(() => {
    const first = drawn?.lines.find((line) => line.proposal !== null);
    if (!e2e || confirm !== '1' || done.current.confirm || !first?.proposal) return;
    done.current.confirm = true;
    void decide(first.id, { kind: 'confirm', speaker: first.proposal.speaker, addressee: first.proposal.addressee });
  }, [e2e, confirm, drawn, decide]);
}

/** `only` is the transcript opened from the material, which says how to go back to it. */
function useCanon(only?: string) {
  const reads = useReads();
  const { current } = useSpace();
  const { work, doc, line, asked } = useLocalSearchParams<{ work?: string; doc?: string; line?: string; asked?: string }>();
  const id = work ?? current?.id ?? '';
  // The material has its own reader: here are the canon's transcripts.
  const documents = useEngine(() => (reads && id ? (attempt(() => readCanonDocuments(reads, id)) ?? []).filter((item) => !isMaterial(item.id)) : []), [reads, id]);
  const [chosen, choose] = useState<string | null>(only ?? doc ?? null);
  // A result of the search may ask for another one while this screen stands.
  useEffect(() => {
    if (doc && !only) choose(doc);
  }, [doc, only, asked]);
  const open = documents.find((item) => item.id === chosen) ?? documents.find((item) => item.attributed < item.lines) ?? documents.at(-1) ?? null;
  const openId = open?.id;
  const view = useEngine(() => (reads && id && openId !== undefined ? attempt(() => readCanonDocument(reads, id, openId)) : null), [reads, id, openId]);
  return { reads, id, documents, open, view, choose, found: line && open?.id === doc ? line : null };
}

export function CanonScreen({ only, onBack }: { only?: string; onBack?: () => void } = {}) {
  const { width } = useWindowDimensions();
  const p = usePalette();
  const { reads, id, documents, open, view: mine, choose, found: line } = useCanon(only);
  const scroll = useRef<ComponentRef<typeof ScrollView>>(null);
  const ai = useAttribution(id, mine);
  const name = useWorkViews().views?.materialName ?? '';
  useLaunchPresses(ai);
  const view = ai.view;
  const proposals = useMemo(() => (view ? proposalsOf(view) : new Map<string, ProposalLine>()), [view]);
  const [words, setWords] = useState('');
  const found = useEngine(() => {
    const asked = { ...emptyQuery(), words: words.trim() };
    return reads && id && isAsked(asked) ? attempt(() => readCanonSearch(reads, id, asked)) : null;
  }, [reads, id, words]);
  const model = view ? reader(view) : null;
  const wide = shellFor(width) === 'sidebar';
  const strip = <SearchStrip here={(result) => result.place.area === 'material' && result.place.documentId === open?.id} />;
  // An iPad held upright leaves the detail too narrow for the list beside the lines: the list then goes over them.
  const columns = width - 320 >= 760;
  const body = (
    <Bringer scroll={scroll}>
      <SearchField value={words} onChange={setWords} placeholder={es.canon.finder} />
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
              return <Line key={row.key} row={row} found={row.key === line} proposed={proposal ? <Proposed id={row.key} proposal={proposal} busy={ai.deciding !== null} onDecide={ai.decide} /> : null} />;
            })}
          </View>
        </>
      ) : null}
      <Foot>{copy.canon.foot}</Foot>
    </Bringer>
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
        <WideBar title={name}>
          {onBack ? <BarButton label={name} icon="chevron-left" onPress={onBack} testID="canon-back" /> : null}
          <BarButton label={copy.canon.attributeAi} icon="sparkles" disabled={!ai.canAttribute} busy={ai.sending} onPress={() => void ai.attribute()} testID="bar-attribute" />
        </WideBar>
        {strip}
        {documents.length ? (
          <ScrollView ref={scroll} contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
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
      <NavBar back={onBack ? { label: name, onPress: onBack } : { label: tabs.ramas, onPress: () => router.back() }} title={<BarTitle>{name}</BarTitle>} actions={<TextButton label={copy.canon.attribute} disabled={!ai.canAttribute} busy={ai.sending} onPress={() => void ai.attribute()} testID="canon-attribute" />} />
      {strip}
      {documents.length ? (
        <ScrollView ref={scroll} contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 16 }}>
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

