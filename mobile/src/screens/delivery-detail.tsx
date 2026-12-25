// A part's detail in Entregas, opened in place (`iPhoneEntregasDetalle`, the column of `iPadEntregas`): what it is about, when it
// goes out, where it stands and what she can do about it. A day that went by changes nothing; it only offers what she may say.
import { router } from 'expo-router';
import { useState, type ReactNode } from 'react';
import { Clipboard, Text, TextInput, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import { copiedWithout } from '@ui/rules/phrases';
import { dayNear, dayShort, dayTitle, standing, standingWord, type Kind } from '@ui/rules/deliveries';
import type { CopyReceipt, Delivery } from '@engine/bindings';

import { ask, type Answered, type Copied } from '../lib/board';
import { lowerDay, wentBy } from '../model/deliveries';
import { usePalette } from '../theme/palette';
import { BoardDetail, Fact, Summary, TextAction, useWide } from '../ui/board';
import { Btn } from '../ui/kit';

export interface DetailPorts {
  readonly work: string;
  readonly kind: Kind;
  readonly today: string;
  readonly summary: string;
  readonly moving: boolean;
  readonly copyPart: (partId: string) => Answered;
  /** Moves it to a day, or takes its day away. */
  readonly move: (part: Delivery, day: string | null) => void;
  /** Starts, or stops, waiting for the press on the new day. */
  readonly setMoving: (on: boolean) => void;
  readonly approve: (part: Delivery) => void;
  readonly publish: (part: Delivery, link: string | null) => void;
  readonly say: (text: string) => void;
  readonly close: () => void;
}

/** What comes after where it stands. */
function after(part: Delivery, kind: Kind): string {
  const at = standing(part);
  const touch = es.calendar.touch;
  if (at === 'published') return touch.thenNothing;
  if (at === 'approved') return kind.gender === 'masculine' ? es.calendar.youPublishMasculine : es.calendar.youPublish;
  return at === 'draft' ? touch.thenApprove[kind.gender] : touch.thenWrite[kind.gender];
}

/** The lines about a day that went by, with what she may say about it. */
function Past({ ports, part, onOut }: { ports: DetailPorts; part: Delivery; onOut: () => void }) {
  const p = usePalette();
  const male = ports.kind.gender === 'masculine';
  const date = part.date ?? '';
  const yesterday = Date.parse(`${ports.today}T00:00:00Z`) - Date.parse(`${date}T00:00:00Z`) === 86_400_000;
  const line = yesterday ? fill(es.calendar.past, { name: part.short }) : fill(es.calendar.pastDay, { name: part.short, day: dayNear(date, ports.today) });
  return (
    <View testID="delivery-past" style={{ paddingVertical: 8, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{line}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 18 }}>
        <TextAction label={male ? es.calendar.toTodayMasculine : es.calendar.toToday} testID="past-today" onPress={() => ports.move(part, ports.today)} />
        <TextAction label={es.calendar.drop} testID="past-drop" onPress={() => ports.move(part, null)} />
        <TextAction label={male ? es.calendar.alreadyOutMasculine : es.calendar.alreadyOut} testID="past-out" onPress={onOut} />
      </View>
    </View>
  );
}

/** «¿Dónde la has publicado?»: the link, when she wants to keep it, and the word that it is out. */
function Published({ ports, part, onCancel }: { ports: DetailPorts; part: Delivery; onCancel: () => void }) {
  const p = usePalette();
  const male = ports.kind.gender === 'masculine';
  const [link, setLink] = useState('');
  const where = male ? es.calendar.whereMasculine : es.calendar.where;
  return (
    <View style={{ gap: 8, paddingVertical: 12, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ fontSize: 15, color: p.ink }}>{where}</Text>
      <TextInput
        testID="publish-link"
        accessibilityLabel={where}
        placeholder={es.calendar.link}
        placeholderTextColor={p.ink3}
        value={link}
        onChangeText={setLink}
        autoCapitalize="none"
        autoCorrect={false}
        keyboardType="url"
        style={{ minHeight: 44, paddingHorizontal: 10, borderRadius: 8, borderWidth: 1, borderColor: p.line2, backgroundColor: p.raised, fontSize: 16, color: p.ink }}
      />
      <Text style={{ fontSize: 13, color: p.ink3 }}>{fill(es.calendar.onDay, { day: dayShort(ports.today) })}</Text>
      <View style={{ flexDirection: 'row', gap: 10 }}>
        <Btn small variant="secondary" label={male ? es.calendar.publishMasculine : es.calendar.publish} onPress={() => ports.publish(part, link.trim() || null)} testID="publish-done" />
        <Btn small variant="quiet" label={es.calendar.cancel} onPress={onCancel} />
      </View>
    </View>
  );
}

/** «En qué punto está», as `iPadEntregas` draws it in its column: the three points, filled up to the one it is at. */
function Steps({ part, kind }: { part: Delivery; kind: Kind }) {
  const p = usePalette();
  const male = kind.gender === 'masculine';
  const reached = { published: 2, approved: 1, draft: 0, unwritten: 0 }[standing(part)];
  const written = male ? es.calendar.writtenMasculine : es.calendar.written;
  const steps = [
    { name: es.calendar.states.draft, said: part.written ? written : es.calendar.notStarted },
    { name: es.calendar.states.approved[kind.gender], said: male ? es.calendar.whenGoodMasculine : es.calendar.whenGood },
    { name: es.calendar.states.published[kind.gender], said: male ? es.calendar.youPublishMasculine : es.calendar.youPublish },
  ];
  return (
    <View testID="delivery-steps" style={{ paddingVertical: 10, gap: 10, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ fontSize: 13, color: p.ink3 }}>{es.calendar.standing}</Text>
      {steps.map((step, at) => (
        <View key={at} accessible accessibilityState={{ selected: at === reached }} style={{ flexDirection: 'row', gap: 10 }}>
          {at < steps.length - 1 ? <View testID="step-line" style={{ position: 'absolute', left: 5, top: 17, bottom: -12, width: 1.5, backgroundColor: p.line2 }} /> : null}
          <View style={{ width: 11, height: 11, marginTop: 4, borderRadius: 6, borderWidth: 1.5, borderColor: at <= reached ? p.moss : p.line2, backgroundColor: at <= reached ? p.moss : 'transparent' }} />
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: 14, color: p.ink, fontWeight: at === reached ? '600' : '400' }}>{typeof step.name === 'string' ? step.name : step.name[kind.gender]}</Text>
            <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{step.said}</Text>
          </View>
        </View>
      ))}
    </View>
  );
}

/** «Cuándo» in the iPad's column: the name over the day, and the button that changes it beside the day. */
function When({ date, action }: { date: string | null | undefined; action: ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ paddingVertical: 10, gap: 4, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ fontSize: 13, color: p.ink3 }}>{es.calendar.when}</Text>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
        <Text style={{ flex: 1, fontSize: 14, lineHeight: 20, fontWeight: '600', color: p.ink }}>{date ? dayTitle(date) : es.calendar.none}</Text>
        {action}
      </View>
    </View>
  );
}

export function DeliveryDetail({ ports, part }: { ports: DetailPorts; part: Delivery }) {
  const p = usePalette();
  const [publishing, setPublishing] = useState(false);
  const [copied, setCopied] = useState(false);
  const [failed, setFailed] = useState(false);
  const { kind } = ports;
  const male = kind.gender === 'masculine';
  const at = standing(part);
  const out = at === 'published';
  const wide = useWide();
  const reading = part.written ? fill(es.calendar.touch.reading, { minutes: String(part.minutes) }) : es.calendar.touch.noText;
  // The column says where it stands in its first line; the sheet says it among its facts.
  const over = wide ? `${standingWord(part, kind.gender)} · ${reading}` : reading;
  const change = ports.moving ? es.calendar.cancel : part.date ? (wide ? es.calendar.change : es.calendar.touch.change) : es.calendar.give;
  // `ki-button` secondary as both boards draw it: outlined, its own width; small and at the left in the iPad's column.
  const outlined = { alignSelf: wide ? ('flex-start' as const) : ('center' as const), borderWidth: 1, borderColor: p.line2, backgroundColor: 'transparent' };
  const move = () => ports.setMoving(!ports.moving);
  const mover = out ? null : <TextAction label={change} testID="delivery-move" onPress={move} />;
  const copy = () => {
    const outcome = ask<Copied>(() => ports.copyPart(part.branchId));
    setFailed(!outcome.ok);
    if (!outcome.ok) return;
    Clipboard.setString(outcome.value.plain);
    setCopied(true);
    const without = copiedWithout(outcome.value.receipt as CopyReceipt);
    if (without) ports.say(without);
  };
  const open = fill(es.calendar.open, { the: es.calendar.the[kind.gender], noun: kind.noun });
  return (
    <BoardDetail testID="delivery-detail" over={over} title={part.label} onClose={ports.close}>
      <Summary>{ports.summary}</Summary>
      {wentBy(part, ports.today) ? <Past ports={ports} part={part} onOut={() => setPublishing(true)} /> : null}
      {wide ? (
        <When date={part.date} action={out ? null : <Btn small variant="secondary" style={outlined} label={change} testID="delivery-move" onPress={move} />} />
      ) : (
        <>
          <Fact name={es.calendar.when} value={part.date ? lowerDay(part.date) : es.calendar.none} />
          <Fact name={es.calendar.touch.is} value={standingWord(part, kind.gender)} />
        </>
      )}
      {part.reopened ? <Fact name={es.calendar.standing} value={male ? es.calendar.changedAfterMasculine : es.calendar.changedAfter} /> : null}
      {wide ? <Steps part={part} kind={kind} /> : <Fact name={es.calendar.touch.then} value={after(part, kind)} />}
      {publishing ? <Published ports={ports} part={part} onCancel={() => setPublishing(false)} /> : null}
      <View style={{ gap: 6, marginTop: 12, alignItems: wide ? 'flex-start' : 'center' }}>
        {at === 'draft' ? (
          <Btn small={wide} style={outlined} variant="secondary" label={part.reopened ? es.calendar.again : male ? es.calendar.approveMasculine : es.calendar.approve} onPress={() => ports.approve(part)} testID="delivery-approve" />
        ) : null}
        {at === 'approved' ? <Btn wide={!wide} small={wide} style={wide ? outlined : undefined} variant="secondary" label={copied ? es.calendar.copied : es.calendar.copy} onPress={copy} testID="delivery-copy" /> : null}
        {failed ? <Text accessibilityRole="alert" style={{ fontSize: 14, color: p.ink }}>{es.calendar.copyFailed}</Text> : null}
        {at === 'approved' && copied && !publishing ? <TextAction label={male ? es.calendar.alreadyOutMasculine : es.calendar.alreadyOut} testID="delivery-out" onPress={() => setPublishing(true)} /> : null}
        {wide ? null : mover}
        <TextAction label={open} testID="delivery-open" onPress={() => router.push({ pathname: '/escribir', params: { work: ports.work, part: part.branchId, title: part.short } })} />
        {!out && part.date ? <TextAction label={es.calendar.drop} testID="delivery-drop" muted onPress={() => ports.move(part, null)} /> : null}
      </View>
    </BoardDetail>
  );
}
