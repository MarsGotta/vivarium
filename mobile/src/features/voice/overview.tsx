// Tu voz at a glance (`iPhoneVoz`, `iPhoneVozIdeal`, `iPadVoz`): the traits of each kind of writing, what she declares with her marked
// passages, the distance between the two and the dated log.
import { useState } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';
import type { BlockEdit, VoiceKindView, VoicePassage, VoiceView } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { counted, fieldOutcome, newestFirst } from '@ui/rules/voice/voice';

import type { Voices } from './use-voice';
import { gapCards, logRows, passageMeta, traitLine, traitName } from './voice-model';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Btn, Group, IconButton, Row, Sec, prose } from '../../ui/kit';
import { VoiceField } from './field';
import { card, Label } from './trait';

const copy = es.voice;

/** How many lines of the log show before «Ver más». */
const LOG_LINES = 6;

export type Tab = 'current' | 'ideal' | 'distance';

function Empty({ title, body, children }: { title: string; body: string; children?: React.ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ alignItems: 'center', gap: 8, paddingVertical: 24, paddingHorizontal: 12 }}>
      <Text accessibilityRole="header" style={[prose(true), { fontSize: 19, textAlign: 'center', color: p.ink }]}>{title}</Text>
      <Text style={{ fontSize: 15, lineHeight: 21, textAlign: 'center', color: p.ink2 }}>{body}</Text>
      {children}
    </View>
  );
}

export function Current({ kind, many, onTrait, onAdd }: { kind: VoiceKindView; many: boolean; onTrait: (index: number) => void; onAdd: () => void }) {
  const p = usePalette();
  if (kind.items.length === 0 && kind.kept.length === 0) {
    return (
      <>
        {many ? <Sec>{kind.name}</Sec> : null}
        <Empty title={copy.empty.voiceTitle} body={copy.empty.voiceBody}>
          <Btn small label={copy.empty.first} onPress={onAdd} testID={`first-trait-${kind.id}`} />
        </Empty>
      </>
    );
  }
  return (
    <>
      <Sec>{kind.name}</Sec>
      <Group>
        {kind.items.map((item, at) => (
          <Row key={`${at}-${item.stamp}`} title={traitName(item)} detail={traitLine(item) ?? undefined} chevron="right" onPress={() => onTrait(at)} testID={`trait-${kind.id}-${at}`} />
        ))}
        <Row title={copy.addTrait} icon="plus" onPress={onAdd} testID={`add-trait-${kind.id}`} />
      </Group>
      {kind.kept.length > 0 ? (
        <>
          <Label>{copy.kept}</Label>
          {kind.kept.map((line, at) => (
            <Text key={at} style={{ marginHorizontal: 4, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{line}</Text>
          ))}
        </>
      ) : null}
    </>
  );
}

function Passage({ passage, year, onNote, onRemove, onReplace, onKeep }: { passage: VoicePassage; year: number; onNote: (note: string) => void; onRemove: () => void; onReplace: (text: string) => void; onKeep: () => void }) {
  const p = usePalette();
  const [note, setNote] = useState(passage.note);
  const moved = passage.at?.moved;
  const commit = () => note.trim() !== passage.note && onNote(note.trim());
  return (
    <View style={{ marginBottom: 8, padding: 12, borderRadius: 12, backgroundColor: p.mossWash }}>
      <View style={{ flexDirection: 'row', alignItems: 'flex-start' }}>
        <Text style={[prose(false), { flex: 1, fontSize: 15, lineHeight: 22, color: p.ink }]}>{passage.text}</Text>
        <IconButton name="x" label={copy.removeFromIdeal} color={p.ink3} onPress={onRemove} testID="passage-remove" />
      </View>
      <TextInput testID="passage-note" accessibilityLabel={copy.noteLabel} placeholder={copy.notePlaceholder} placeholderTextColor={p.ink3} value={note} onChangeText={setNote} onBlur={commit} onSubmitEditing={commit} style={{ minHeight: 36, padding: 0, fontSize: 14, color: p.ink2 }} />
      <Text style={{ fontSize: 13, color: p.ink3 }}>{passageMeta(passage, year)}</Text>
      {moved ? (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 8 }}>
          {moved.sentence ? <Btn small variant="secondary" label={copy.useNew} onPress={() => onReplace(moved.sentence as string)} testID="passage-use-new" /> : null}
          <Btn small variant="quiet" label={copy.keepOld} onPress={onKeep} testID="passage-keep" />
        </View>
      ) : null}
    </View>
  );
}

export function Ideal({ kind, many, year, voices }: { kind: VoiceKindView; many: boolean; year: number; voices: Voices }) {
  const p = usePalette();
  const [hint, setHint] = useState(false);
  const save = (edits: BlockEdit[], was: string) => {
    const view = voices.change(kind.id, () => ({ type: 'declare', was, edits }));
    const now = view ? view.kinds.find((one) => one.id === kind.id) : voices.now(kind.id);
    return fieldOutcome(view !== null, now ? { blocks: now.declaredBlocks, was: now.declared } : null, was);
  };
  return (
    <>
      {many ? <Sec>{kind.name}</Sec> : null}
      <Label>{copy.declaredTitle}</Label>
      <View style={card(p)}>
        <VoiceField field={`${kind.id}/declared`} testID={`declared-${kind.id}`} label={copy.declaredLabel} placeholder={copy.declaredSub} blocks={kind.declaredBlocks} markdown={kind.declared} save={save} />
      </View>
      <Label aside={kind.passages.length ? counted(kind.passages.length, copy.onePassage, copy.passages) : undefined}>{copy.thisIs}</Label>
      {newestFirst(kind.passages).map(({ passage, index: at }) => (
        <Passage
          key={`${at}-${passage.text}`}
          passage={passage}
          year={year}
          onNote={(note) => voices.change(kind.id, () => ({ type: 'setNote', index: at, text: passage.text, note }))}
          onRemove={() => voices.change(kind.id, () => ({ type: 'removePassage', index: at, text: passage.text }))}
          onReplace={(text) => voices.change(kind.id, () => ({ type: 'replacePassage', index: at, text: passage.text, with: text }))}
          onKeep={() => voices.change(kind.id, () => ({ type: 'keepPassage', text: passage.text }))}
        />
      ))}
      <Pressable accessibilityRole="button" onPress={() => setHint(true)} testID={`ideal-add-${kind.id}`} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 8, paddingHorizontal: 4 }}>
        <Icon name="plus" size={16} color={p.moss} />
        <Text style={{ fontSize: 16, color: p.moss }}>{copy.addPassage}</Text>
      </Pressable>
      {hint ? <Text accessibilityLiveRegion="polite" style={{ marginHorizontal: 4, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{copy.markHint}</Text> : null}
    </>
  );
}

export function Distance({ kind, many }: { kind: VoiceKindView; many: boolean }) {
  const p = usePalette();
  const gaps = gapCards(kind);
  return (
    <>
      {many ? <Sec>{kind.name}</Sec> : null}
      {gaps.length === 0 ? <Empty title={copy.empty.distanceTitle} body={copy.empty.distanceBody} /> : <Text style={{ marginHorizontal: 4, marginBottom: 8, fontSize: 13, color: p.ink3 }}>{copy.distanceHint}</Text>}
      {gaps.map((gap, at) => (
        <View key={at} testID="gap" style={[card(p), { marginBottom: 8, gap: 4 }]}>
          <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{gap.title}</Text>
          {gap.before || gap.cut ? (
            <Text style={[prose(false), { fontSize: 15, lineHeight: 22, color: p.ink2 }]}>
              {gap.before}
              {gap.cut ? <Text style={{ textDecorationLine: 'line-through', color: p.ink3 }}>{gap.cut}</Text> : null}
              {gap.after}
            </Text>
          ) : null}
          <Text style={{ fontSize: 13, color: p.ink3 }}>{gap.meta}</Text>
        </View>
      ))}
    </>
  );
}

export function Log({ view, year, onRestore }: { view: VoiceView; year: number; onRestore: (id: string) => void }) {
  const [all, setAll] = useState(false);
  if (view.log.length === 0) return null;
  const rows = logRows(view.log, year);
  return (
    <>
      <Sec>{copy.log}</Sec>
      <Group>
        {(all ? rows : rows.slice(0, LOG_LINES)).map((entry, at) => (
          <Row
            key={at}
            title={entry.text}
            meta={entry.day}
            detail={entry.restore ? copy.backTo : undefined}
            onPress={entry.restore ? () => onRestore(entry.restore as string) : undefined}
            testID={`log-${at}`}
          />
        ))}
      </Group>
      {rows.length > LOG_LINES ? <Btn small variant="quiet" label={all ? copy.logLess : copy.logMore} onPress={() => setAll(!all)} testID="log-more" /> : null}
    </>
  );
}
