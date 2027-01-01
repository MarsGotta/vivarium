// What stands over or in place of the Escaleta: a work with none yet, the question of a move that broke the order of the days, and what a
// move says with its «Deshacer».
import { useEffect, useEffectEvent, useState } from 'react';
import { AccessibilityInfo, Pressable, Text, TextInput, View } from 'react-native';
import type { OutlineView, SchemeStation } from '@engine/bindings';
import { agree, es, fill } from '@ui/copy/es';
import { longDay as longDayOf, parseScheme } from '@ui/rules/documents/outline-edit';

import type { AskingDay, Moved } from './use-outline-edit';
import { usePalette, withAlpha } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Btn, prose } from '../../../ui/kit';
import { AppModal } from '../../../ui/modal';
import { Sheet } from './sheet';
import { ByFirstLine } from '../../../ui/first-line';

const copy = es.outlineViews;

function SchemeSheet({ view, onCreate, onClose }: { view: OutlineView; onCreate: (stations: SchemeStation[]) => void; onClose: () => void }) {
  const p = usePalette();
  const [text, setText] = useState('');
  const scheme = parseScheme(text);
  return (
    <Sheet title={copy.paste} testID="scheme-sheet" onClose={onClose}>
      <Text style={{ marginBottom: 6, fontSize: 14, color: p.ink2 }}>{fill(copy.pasteHint, { noun: view.stationType.noun, units: view.unitType.plural })}</Text>
      <TextInput testID="scheme-field" accessibilityLabel={copy.pasteLabel} value={text} onChangeText={setText} multiline autoFocus style={[prose(false), { minHeight: 180, padding: 12, borderRadius: 10, backgroundColor: p.raised, color: p.ink, fontSize: 15, textAlignVertical: 'top' }]} />
      {scheme.length > 0 ? (
        <View accessibilityLabel={copy.pastePreview} style={{ marginTop: 12, gap: 6 }}>
          <Text style={{ fontSize: 13, color: p.ink3 }}>{copy.pastePreview}</Text>
          {scheme.map((station, at) => (
            <View key={at}>
              <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{station.name || copy.untitled}</Text>
              {station.units.map((unit, index) => (
                <Text key={index} style={{ marginLeft: 12, fontSize: 14, color: p.ink2 }}>{unit}</Text>
              ))}
            </View>
          ))}
        </View>
      ) : null}
      <View style={{ marginTop: 16 }}>
        <Btn wide label={copy.pasteAccept} disabled={scheme.length === 0} onPress={() => onCreate(scheme)} testID="scheme-create" />
      </View>
    </Sheet>
  );
}

export function EmptyOutline({ view, onFirst, onScheme }: { view: OutlineView; onFirst: () => void; onScheme: (stations: SchemeStation[]) => void }) {
  const p = usePalette();
  const [pasting, setPasting] = useState(false);
  const type = view.stationType;
  return (
    <View testID="outline-empty" style={{ marginTop: 48, alignItems: 'center', gap: 12, paddingHorizontal: 24 }}>
      <Text accessibilityRole="header" style={[prose(true), { fontSize: 20, color: p.ink, textAlign: 'center' }]}>{fill(copy.emptyTitle, { name: view.name })}</Text>
      <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2, textAlign: 'center' }}>{fill(agree(copy.emptyBody, type.gender), { noun: type.noun })}</Text>
      <Btn label={fill(agree(copy.firstStation, type.gender), { noun: type.noun })} onPress={onFirst} testID="first-station" />
      <Btn variant="quiet" label={copy.paste} onPress={() => setPasting(true)} testID="paste-scheme" />
      {pasting ? (
        <SchemeSheet
          view={view}
          onCreate={(stations) => {
            setPasting(false);
            onScheme(stations);
          }}
          onClose={() => setPasting(false)}
        />
      ) : null}
    </View>
  );
}

function Radio({ label, sub, on, onPress, testID }: { label: string; sub: string; on: boolean; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="radio" accessibilityState={{ checked: on }} onPress={onPress} style={{ minHeight: 52, flexDirection: 'row', alignItems: 'center', gap: 12, paddingVertical: 6 }}>
      <ByFirstLine line={22}>
        <View style={{ width: 20, height: 20, borderRadius: 10, borderWidth: on ? 6 : 1.5, borderColor: on ? p.moss : p.line2 }} />
      </ByFirstLine>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 15, color: p.ink }}>{label}</Text>
        <Text style={{ fontSize: 13, color: p.ink3 }}>{sub}</Text>
      </View>
    </Pressable>
  );
}

/** «Rompe el orden de los días»: it follows its new place, or it stays as a jump back; «Deshacer» puts it where it was. */
export function DayQuestionDialog({ asking, onAnswer, onUndo }: { asking: AskingDay; onAnswer: (follow: boolean) => void; onUndo: () => void }) {
  const p = usePalette();
  const [follow, setFollow] = useState(true);
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={() => onAnswer(false)}>
      <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center', padding: 24, backgroundColor: withAlpha(p.scrimRgb, 0.28) }}>
        <View testID="day-question" style={{ width: '100%', maxWidth: 420, padding: 20, borderRadius: 14, backgroundColor: p.window }}>
          <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{asking.title}</Text>
          <Text style={{ marginTop: 6, marginBottom: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{asking.text}</Text>
          <Radio label={copy.changeDay} sub={fill(copy.changeDaySub, { day: longDayOf(asking.follow) })} on={follow} onPress={() => setFollow(true)} testID="day-follow" />
          <Radio label={copy.jumpBack} sub={fill(copy.jumpBackSub, { day: longDayOf(asking.keep) })} on={!follow} onPress={() => setFollow(false)} testID="day-keep" />
          <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 12 }}>
            <Btn small variant="quiet" label={copy.undo} onPress={onUndo} testID="day-undo" />
            <Btn small label={copy.done} onPress={() => onAnswer(follow)} testID="day-done" />
          </View>
        </View>
      </View>
    </AppModal>
  );
}

/** How long a move's notice stays. */
const SAID_MS = 8000;

export function MovedNotice({ moved, onUndo, onGone }: { moved: Moved; onUndo: () => void; onGone: () => void }) {
  const p = usePalette();
  const gone = useEffectEvent(() => onGone());
  useEffect(() => {
    AccessibilityInfo.announceForAccessibility(moved.text);
    const timer = setTimeout(() => gone(), SAID_MS);
    return () => clearTimeout(timer);
  }, [moved]);
  return (
    <View testID="moved" style={{ position: 'absolute', left: 16, right: 16, bottom: 16, maxWidth: 480, alignSelf: 'center', flexDirection: 'row', alignItems: 'center', gap: 12, paddingLeft: 16, paddingRight: 8, borderRadius: 12, backgroundColor: p.ink, minHeight: 52 }}>
      <Text style={{ flex: 1, fontSize: 14, color: p.paper }}>{moved.text}</Text>
      <Pressable accessibilityRole="button" onPress={onUndo} testID="moved-undo" style={{ minHeight: 44, minWidth: 44, justifyContent: 'center', paddingHorizontal: 8 }}>
        <Text style={{ fontSize: 14, fontWeight: '600', color: p.paper }}>{copy.undo}</Text>
      </Pressable>
      <Pressable accessibilityRole="button" accessibilityLabel={copy.done} onPress={onGone} style={{ width: 36, height: 44, alignItems: 'center', justifyContent: 'center' }}>
        <Icon name="x" size={14} color={p.paper} />
      </Pressable>
    </View>
  );
}
