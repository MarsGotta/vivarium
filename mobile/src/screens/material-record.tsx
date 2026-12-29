// «Grabar una entrevista» (MovilLibre): the clock and the sound while it records, «Pausa» and «Terminar», and at the end who
// speaks. And the recording left from another time, offered again.
import { es, fill } from '@ui/copy/es';
import { router } from 'expo-router';
import { useState } from 'react';
import { Text, TextInput, View } from 'react-native';

import { deviceName } from '../lib/cloud-context';
import { useLaunchStep } from '../lib/launch-step';
import { dropRecording, type Kept } from '../lib/recordings';
import { useRecording } from '../lib/use-recording';
import { BARS, clockWords, type Recording } from '../model/recording';
import { recordCopy as words } from '../model/record-copy';
import { usePalette } from '../theme/palette';
import { Btn, Card } from '../ui/kit';
import { Dialog, Sheet, SheetHead } from '../ui/sheet';

const onDevice = (text: string) => fill(text, { device: deviceName() });

function Said({ children, testID }: { children: string; testID?: string }) {
  const p = usePalette();
  return <Text testID={testID} accessibilityLiveRegion="polite" style={{ marginTop: 10, fontSize: 15, lineHeight: 21, textAlign: 'center', color: p.ink2 }}>{children}</Text>;
}

function Sound({ levels }: { levels: readonly number[] }) {
  const p = usePalette();
  const bars = [...Array<number>(Math.max(0, BARS - levels.length)).fill(0), ...levels];
  return (
    <View accessibilityElementsHidden style={{ height: 44, marginTop: 10, flexDirection: 'row', alignItems: 'center', justifyContent: 'center', gap: 3 }}>
      {bars.map((level, at) => (
        <View key={at} style={{ width: 3, borderRadius: 2, height: 4 + Math.min(1, level * 4) * 38, backgroundColor: p.moss }} />
      ))}
    </View>
  );
}

function Live({ state, ctl }: { state: Extract<Recording, { at: 'recording' | 'paused' }>; ctl: ReturnType<typeof useRecording> }) {
  const p = usePalette();
  const paused = state.at === 'paused';
  return (
    <View testID={`record-${state.at}`}>
      <Text testID="record-clock" style={{ fontSize: 34, lineHeight: 42, fontWeight: '600', textAlign: 'center', fontVariant: ['tabular-nums'], color: p.ink }}>{clockWords(state.seconds)}</Text>
      <Sound levels={paused ? [] : state.levels} />
      <Said>{paused ? (state.interrupted ? words.interrupted : words.paused) : words.onDevice}</Said>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'center', gap: 10, marginTop: 14 }}>
        <Btn variant="secondary" label={paused ? words.resume : words.pause} onPress={paused ? ctl.resume : ctl.pause} testID="record-pause" />
        <Btn label={words.finish} onPress={ctl.finish} testID="record-finish" />
      </View>
    </View>
  );
}

function Field({ label, value, onChange, testID, long }: { label: string; value: string; onChange: (text: string) => void; testID: string; long?: boolean }) {
  const p = usePalette();
  return (
    <TextInput
      testID={testID}
      accessibilityLabel={label}
      placeholder={label}
      placeholderTextColor={p.ink3}
      value={value}
      onChangeText={onChange}
      multiline={long}
      style={{ minHeight: long ? 88 : 44, marginTop: 10, paddingHorizontal: 16, paddingVertical: long ? 10 : 0, borderRadius: 12, backgroundColor: p.raised, fontSize: 17, color: p.ink }}
    />
  );
}

function Who({ state, ctl, onKept }: { state: Extract<Recording, { at: 'who' }>; ctl: ReturnType<typeof useRecording>; onKept: (id: string) => void }) {
  const [who, setWho] = useState('');
  const [typed, setTyped] = useState('');
  const keep = () => {
    const id = ctl.keep(who, typed);
    if (id) onKept(id);
  };
  return (
    <View testID="record-who">
      {state.lines ? null : (
        <>
          <Said testID="record-unwritten">{onDevice(words.unwritten)}</Said>
          <Field testID="record-typed" long label={words.typeIt} value={typed} onChange={setTyped} />
        </>
      )}
      <Field testID="record-speaker" label={es.material.speakers} value={who} onChange={setWho} />
      {state.notKept ? <Said testID="record-not-kept">{onDevice(words.notKept)}</Said> : null}
      <Btn wide label={es.material.confirm} onPress={keep} testID="record-keep" style={{ marginTop: 14 }} />
    </View>
  );
}

function Body({ ctl, onKept }: { ctl: ReturnType<typeof useRecording>; onKept: (id: string) => void }) {
  const { state } = ctl;
  switch (state.at) {
    case 'recording':
    case 'paused':
      return <Live state={state} ctl={ctl} />;
    case 'who':
      return <Who state={state} ctl={ctl} onKept={onKept} />;
    case 'refused':
      return <Said testID="record-refused">{onDevice(words.refused)}</Said>;
    case 'failed':
      return <Said testID="record-failed">{words.notStarted}</Said>;
    case 'unpacked':
      return <Said testID="record-unpacked">{onDevice(words.notKept)}</Said>;
    case 'writing':
      return <Said testID="record-writing">{words.writing}</Said>;
    default:
      return null;
  }
}

/** The sheet she records in; `before` is a recording left from another time, written and kept from here. */
export function MaterialRecord({ work, before, onClose }: { work: string; before: Kept | null; onClose: () => void }) {
  const ctl = useRecording(work, before);
  useLaunchStep('record-finish', ctl.finish, ctl.state.at === 'recording');
  const kept = (id: string) => {
    onClose();
    router.push({ pathname: '/canon', params: { work, doc: id } });
  };
  return (
    <Sheet window onClose={onClose} testID="material-record">
      <SheetHead title={words.record} onClose={onClose} testID="material-record" />
      {ctl.state.at === 'who' ? <Body ctl={ctl} onKept={kept} /> : (
        <Card style={{ paddingTop: 8, paddingBottom: 18 }}>
          <Body ctl={ctl} onKept={kept} />
        </Card>
      )}
    </Sheet>
  );
}

/** One recording left from another time: keep it, or discard it once she says so twice. */
export function KeptRecording({ kept, onKeep, onGone }: { kept: Kept; onKeep: () => void; onGone: () => void }) {
  const p = usePalette();
  const [asking, setAsking] = useState(false);
  const discard = () => {
    dropRecording(kept);
    onGone();
  };
  return (
    <Card testID="record-kept" style={{ marginTop: 10 }}>
      <Text style={{ fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{words.kept}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 10 }}>
        <Btn small label={words.keep} onPress={onKeep} testID="record-kept-keep" />
        <Btn small variant="quiet" label={words.discard} onPress={() => setAsking(true)} testID="record-kept-discard" />
      </View>
      {asking ? (
        <Dialog onClose={() => setAsking(false)} testID="record-discard-dialog">
          <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{words.discardTitle}</Text>
          <Text style={{ marginTop: 6, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{onDevice(words.discardWhy)}</Text>
          <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
            <Btn small variant="quiet" label={es.material.cancel} onPress={() => setAsking(false)} testID="record-discard-cancel" />
            <Btn small variant="danger" label={words.discard} onPress={discard} testID="record-discard-confirm" />
          </View>
        </Dialog>
      ) : null}
    </Card>
  );
}
