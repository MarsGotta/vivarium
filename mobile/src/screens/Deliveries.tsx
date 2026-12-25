// Entregas (P16, `iPhoneEntregas`, `iPadEntregas`): the published, approved and planned parts, by month. A press opens the detail
// where she is; only «Abrir…» goes to the part. A day is changed by «Cambiar» and a press on the new one, or by writing it, and
// every change can be taken back. A day that passes changes nothing.
import { router, useLocalSearchParams } from 'expo-router';
import { useState, type ReactNode } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import { byDay, dayNear, dayOfPart, dayShort, dayTitle, daysWritten, moveTo, namesOf, overtaken, sentence, standing, standingWord, together, undatedParts, type Kind } from '@ui/rules/deliveries';
import { openingMonth } from '@ui/rules/calendar';
import type { Deliveries as Payload, Delivery, DeliveryMove, Undoable } from '@engine/bindings';

import { ask } from '../lib/board';
import { usePartNotes } from '../lib/use-part-notes';
import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { today } from '../model/clock';
import { dayHeading, dayLabel, kindOf, monthTitle, monthWeeks, shiftMonth, type Cell } from '../model/deliveries';
import { notebook } from '../model/notebook-copy';
import { SidePanel } from '../review/frame';
import { usePalette } from '../theme/palette';
import { PROSE_FONT_MEDIUM } from '../theme/vivarium-theme';
import { useReadsFirst } from '../review/use-second-reading';
import { BoardDetail, NoticeBar, TextAction, useNotice, useWide } from '../ui/board';
import { Btn, Group, IconButton, Sec } from '../ui/kit';
import { Page, Quiet, Seg } from '../ui/page';
import { DeliveriesGaps } from '../ui/skeletons';
import { DeliveryDetail, type DetailPorts } from './delivery-detail';

type Chosen = { readonly part: string } | null;

/** A move that would change the order of publication, waiting for her to say what goes with it. */
interface Question {
  readonly part: Delivery;
  readonly to: string;
  readonly behind: readonly Delivery[];
}

/** `.vv-st`: how an entry is filled: what is out, what is approved, and what only has its day. */
function Dot({ part }: { part: Delivery }) {
  const p = usePalette();
  const at = standing(part);
  const filled = at === 'published' ? p.moss : at === 'approved' ? p.ink3 : 'transparent';
  return <View style={{ width: 6, height: 6, borderRadius: 3, backgroundColor: filled, borderWidth: filled === 'transparent' ? 1 : 0, borderColor: p.ink4 }} />;
}

interface GridPorts {
  readonly weeks: readonly (readonly Cell[])[];
  readonly today: string;
  readonly chosenDay: string;
  readonly chosenPart: string | null;
  readonly moving: boolean;
  readonly pickDay: (date: string) => void;
  readonly pickPart: (part: Delivery) => void;
}

function Heads() {
  const p = usePalette();
  const wide = useWide();
  return (
    <View style={{ flexDirection: 'row', gap: wide ? 6 : 0 }} accessibilityElementsHidden>
      {(wide ? es.calendar.weekdays : es.calendar.touch.letters).map((name, at) => (
        <Text key={at} style={{ flex: 1, textAlign: wide ? 'left' : 'center', paddingLeft: wide ? 8 : 0, fontSize: 12, lineHeight: 24, color: p.ink3 }}>{name}</Text>
      ))}
    </View>
  );
}

/** The iPhone's month: a number and a dot for each part on the day. */
function SmallMonth({ ports }: { ports: GridPorts }) {
  const p = usePalette();
  return (
    <View style={{ paddingVertical: 6, paddingHorizontal: 10 }}>
      <Heads />
      {ports.weeks.map((week) => (
        <View key={week[0]?.date} style={{ flexDirection: 'row' }}>
          {week.map((cell) =>
            cell.outside ? (
              <View key={cell.date} style={{ flex: 1 }} />
            ) : (
              <Pressable
                key={cell.date}
                testID={`day-${cell.date}`}
                accessibilityRole="button"
                accessibilityLabel={dayLabel(cell)}
                accessibilityState={{ selected: cell.date === ports.chosenDay }}
                onPress={() => ports.pickDay(cell.date)}
                style={{
                  flex: 1,
                  height: 46,
                  borderRadius: 12,
                  alignItems: 'center',
                  justifyContent: 'center',
                  gap: 3,
                  backgroundColor: cell.date === ports.chosenDay ? p.mossTint : 'transparent',
                  borderWidth: ports.moving && cell.date >= ports.today ? 1 : 0,
                  borderColor: p.mossLine,
                }}
              >
                <Text style={{ fontSize: 17, color: cell.date === ports.today ? p.mossInk : p.ink, fontWeight: cell.date === ports.today ? '700' : '400' }}>{cell.day}</Text>
                <View style={{ height: 6, flexDirection: 'row', gap: 3 }}>
                  {cell.parts.slice(0, 3).map((part) => <Dot key={part.branchId} part={part} />)}
                </View>
              </Pressable>
            ),
          )}
        </View>
      ))}
    </View>
  );
}

/** The iPad's month: each part by name on its day. */
function WideMonth({ ports }: { ports: GridPorts }) {
  const p = usePalette();
  return (
    <View style={{ gap: 6 }}>
      <Heads />
      {ports.weeks.map((week) => (
        <View key={week[0]?.date} style={{ flexDirection: 'row', gap: 6 }}>
          {week.map((cell) =>
            cell.outside ? (
              // The same padding and edge as a day of the month, so that the seven columns are one width in every week.
              <View key={cell.date} style={{ flex: 1, minWidth: 0, padding: 5, borderWidth: 1, borderColor: 'transparent' }}>
                <Text style={{ padding: 2, fontSize: 12, color: p.ink4 }}>{cell.day}</Text>
              </View>
            ) : (
              <Pressable
                key={cell.date}
                testID={`day-${cell.date}`}
                accessibilityRole="button"
                accessibilityLabel={dayLabel(cell)}
                accessibilityState={{ selected: cell.date === ports.chosenDay }}
                onPress={() => ports.pickDay(cell.date)}
                style={{
                  flex: 1,
                  minWidth: 0,
                  minHeight: 98,
                  padding: 5,
                  gap: 4,
                  borderRadius: 10,
                  borderWidth: 1,
                  borderStyle: ports.moving && cell.date >= ports.today ? 'dashed' : 'solid',
                  borderColor: cell.date === ports.today ? p.moss : ports.moving && cell.date >= ports.today ? p.mossLine : p.line,
                  backgroundColor: cell.date === ports.chosenDay || (ports.moving && cell.date >= ports.today) ? p.mossWash : p.raised,
                }}
              >
                <Text style={{ fontSize: 12, color: cell.date === ports.today ? p.mossInk : p.ink3, fontWeight: cell.date === ports.today ? '600' : '400' }}>{cell.day}</Text>
                {cell.parts.map((part) => (
                  <Pill key={part.branchId} part={part} on={ports.chosenPart === part.branchId} onPress={() => (ports.moving ? ports.pickDay(cell.date) : ports.pickPart(part))} />
                ))}
              </Pressable>
            ),
          )}
        </View>
      ))}
    </View>
  );
}

function Pill({ part, on, onPress }: { part: Delivery; on: boolean; onPress: () => void }) {
  const p = usePalette();
  const at = standing(part);
  return (
    <Pressable
      testID={`delivery-${part.branchId}`}
      accessibilityRole="button"
      accessibilityLabel={part.label}
      accessibilityState={{ selected: on }}
      onPress={onPress}
      style={{
        minHeight: 44,
        justifyContent: 'center',
        paddingHorizontal: 5,
        borderRadius: 6,
        backgroundColor: at === 'published' ? p.moss4 : at === 'approved' ? p.sunk : 'transparent',
        borderWidth: 1.5,
        borderColor: on ? p.moss : at === 'published' || at === 'approved' ? 'transparent' : p.line2,
      }}
    >
      <Text numberOfLines={2} style={{ fontSize: 12, lineHeight: 16, fontWeight: '500', color: p.ink }}>{part.short}</Text>
    </Pressable>
  );
}

/** A line of a list of parts: its name, where it stands and what it is about. */
function Entry({ part, kind, summary, when, onPress, testID }: { part: Delivery; kind: Kind; summary: string; when?: string; onPress: () => void; testID: string }) {
  const p = usePalette();
  const state = standingWord(part, kind.gender);
  return (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={[part.label, when, state, summary].filter(Boolean).join(', ')} onPress={onPress} style={{ minHeight: 44, paddingVertical: 11, paddingHorizontal: 16 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
        <Text style={{ flex: 1, fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{part.short}</Text>
        <Text style={{ fontSize: 14, color: p.ink3 }}>{[when, state].filter(Boolean).join(' · ')}</Text>
      </View>
      {summary ? <Text numberOfLines={2} style={{ marginTop: 2, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{summary}</Text> : null}
    </Pressable>
  );
}

/** While a part waits for its new day: the press that gives it one, or the day written. */
function Moving({ part, day, onDay, onCancel }: { part: Delivery; day: string; onDay: (date: string) => void; onCancel: () => void }) {
  const p = usePalette();
  const [written, setWritten] = useState('');
  return (
    <View testID="moving" style={{ paddingHorizontal: 14, paddingBottom: 10, gap: 4 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 12 }}>
        <Text style={{ flex: 1, fontSize: 15, lineHeight: 21, color: p.ink }}>{fill(es.calendar.touch.move, { name: part.short })}</Text>
        <TextAction label={es.calendar.cancel} onPress={onCancel} testID="moving-cancel" />
      </View>
      <TextInput
        testID="moving-written"
        accessibilityLabel={es.calendar.write}
        placeholder={es.calendar.writeHint}
        placeholderTextColor={p.ink3}
        value={written}
        onChangeText={setWritten}
        onSubmitEditing={() => {
          const first = daysWritten(written, day)[0];
          if (first) onDay(first);
        }}
        autoCorrect={false}
        style={{ minHeight: 44, paddingHorizontal: 10, borderRadius: 8, borderWidth: 1, borderColor: p.line2, backgroundColor: p.raised, fontSize: 16, color: p.ink }}
      />
      {daysWritten(written, day).map((date) => (
        <TextAction key={date} label={dayTitle(date)} testID={`suggest-${date}`} onPress={() => onDay(date)} />
      ))}
    </View>
  );
}

/** A new day would change the order of publication: whether that part alone moves, or the ones behind it too. */
function Order({ question, kind, today: day, onAnswer, onClose }: { question: Question; kind: Kind; today: string; onAnswer: (all: boolean) => void; onClose: () => void }) {
  const p = usePalette();
  const [all, setAll] = useState(true);
  const { part, to, behind } = question;
  const names = namesOf(behind);
  const choice = (value: boolean, label: string, body: string, testID: string) => (
    <Pressable testID={testID} accessibilityRole="radio" accessibilityState={{ checked: all === value }} onPress={() => setAll(value)} style={{ flexDirection: 'row', gap: 10, minHeight: 44, paddingVertical: 6 }}>
      <View style={{ width: 20, height: 20, marginTop: 1, borderRadius: 10, borderWidth: all === value ? 6 : 1.5, borderColor: all === value ? p.moss : p.line2 }} />
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 16, fontWeight: '600', color: p.ink }}>{label}</Text>
        <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{body}</Text>
      </View>
    </Pressable>
  );
  return (
    <BoardDetail testID="order-question" title={fill(es.calendar.passes, { name: part.short, day: dayNear(to, day) })} onClose={onClose}>
      <Text style={{ marginBottom: 8, fontSize: 15, color: p.ink2 }}>{fill(behind.length === 1 ? es.calendar.behindOne : es.calendar.behindMany, { names })}</Text>
      {choice(false, es.calendar.only[kind.gender], es.calendar.onlyBody[kind.gender], 'move-only')}
      {choice(true, fill(es.calendar.all[kind.gender], { count: String(behind.length + 1) }), es.calendar.allBody[kind.gender], 'move-all')}
      <View style={{ flexDirection: 'row', gap: 10, marginTop: 10 }}>
        <Btn small variant="secondary" label={es.calendar.move} onPress={() => onAnswer(all)} testID="move-answer" />
        <Btn small variant="quiet" label={es.calendar.cancel} onPress={onClose} testID="move-cancel" />
      </View>
    </BoardDetail>
  );
}

export function Deliveries() {
  const { space, work, view } = useWork();
  const p = usePalette();
  const wide = useWide();
  const day = today();
  const notes = usePartNotes();
  const { notice, say, hush } = useNotice();
  const readsFirst = useReadsFirst(work?.id ?? '');
  const [month, setMonth] = useState<string | null>(null);
  const [picked, setPicked] = useState<string | null>(null);
  // A link may name the part whose detail is open.
  const linked = useLocalSearchParams<{ part?: string }>().part;
  const [chosen, setChosen] = useState<Chosen>(linked ? { part: linked } : null);
  const [moving, setMoving] = useState<string | null>(null);
  const [question, setQuestion] = useState<Question | null>(null);
  const [mode, setMode] = useState<'month' | 'list'>('month');
  const read = useRead<Payload>(space && work ? () => JSON.parse(space.deliveries(work.id)) as Payload : null, [space, work?.id]);
  const parts = read.value?.parts ?? null;
  const kind = kindOf(view?.types ?? []);
  const found = (id: string | null) => parts?.find((part) => part.branchId === id) ?? null;
  const part = found(chosen?.part ?? null);
  const moved = found(moving);

  /** Writes the moves. Done, it says so with «Deshacer»; refused, it says what stays with the way to try again. */
  const change = (moves: DeliveryMove[], done: string, stays: string): void => {
    if (!space || !work) return;
    const outcome = ask<Undoable>(() => space.changeDeliveries(work.id, JSON.stringify(moves)));
    read.reload();
    if (!outcome.ok) {
      say({ text: stays, action: es.calendar.again2, act: () => change(moves, done, stays) });
      return;
    }
    const token = outcome.value.undo;
    const undo = () => {
      if (!ask(() => space.takeBack(work.id, token ?? '')).ok) say({ text: es.calendar.changedSince });
      read.reload();
    };
    say(token ? { text: done, action: es.calendar.undo, act: undo } : { text: done });
  };

  const write = (target: Delivery, to: string | null, moves: DeliveryMove[]) => {
    const held = dayOfPart(target);
    const done = to ? fill(es.calendar.moved, { name: target.short, day: dayNear(to, day) }) : es.calendar.dropped;
    const stays = held ? fill(es.calendar.stays, { name: target.short, day: dayNear(held, day) }) : fill(es.calendar.staysUndated, { name: target.short });
    change(moves, done, stays);
    if (to) {
      setPicked(to);
      setMonth(to.slice(0, 7));
    }
  };

  const move = (target: Delivery, to: string | null) => {
    setMoving(null);
    if (dayOfPart(target) === to || target.status === 'published') return;
    const behind = to && parts ? overtaken(parts, target, to) : [];
    if (to && behind.length) {
      setChosen(null);
      setQuestion({ part: target, to, behind });
      return;
    }
    write(target, to, [moveTo(target.branchId, to)]);
  };

  const settle = (target: Delivery, what: DeliveryMove['change'], masculine: string, feminine: string) =>
    change([{ branchId: target.branchId, change: what }], fill(kind.gender === 'masculine' ? masculine : feminine, { name: target.short }), fill(es.calendar.staysSame, { name: target.short }));

  const ports: DetailPorts | null = space && work && part ? {
    work: work.id,
    kind,
    today: day,
    summary: notes.get(part.branchId) ?? '',
    moving: moving === part.branchId,
    copyPart: (id) => space.copyPart(work.id, id, day),
    move,
    setMoving: (on) => {
      setMoving(on ? part.branchId : null);
      // On the iPhone the sheet lies over the month: it closes so that the new day can be pressed.
      if (on && !wide) setChosen(null);
      if (on) setMode('month');
    },
    approve: (target) => {
      const give = () => settle(target, { kind: 'approve' }, es.calendar.approvedToastMasculine, es.calendar.approvedToast);
      const reads = readsFirst(target.branchId);
      if (reads === false) return give();
      say({ text: es.waits.askingMac });
      void reads.then((wanted) => {
        hush();
        if (!wanted) return give();
        // Another model reads it first: the part is opened, and its reading is shown over it.
        setChosen(null);
        router.push({ pathname: '/escribir', params: { work: work.id, part: target.branchId, title: target.short, panel: 'approve' } });
      });
    },
    publish: (target, link) => settle(target, { kind: 'publish', day, link }, es.calendar.publishedToastMasculine, es.calendar.publishedToast),
    say: (text) => say({ text }),
    close: () => {
      setChosen(null);
      setMoving(null);
    },
  } : null;

  const dated = (parts ?? []).flatMap((one) => (dayOfPart(one) ? [{ branchId: one.branchId, label: one.label, short: one.short, status: one.status, date: dayOfPart(one) }] : []));
  const key = month ?? openingMonth(dated, day);
  const weeks = monthWeeks(key, parts ?? []);
  const selected = picked ?? (key === day.slice(0, 7) ? day : `${key}-01`);
  const onDay = weeks.flat().find((cell) => cell.date === selected)?.parts ?? [];
  const undated = parts ? undatedParts(parts) : [];
  const open = (target: Delivery) => {
    setChosen({ part: target.branchId });
    setQuestion(null);
    setMoving(null);
  };
  const grid: GridPorts = {
    weeks,
    today: day,
    chosenDay: selected,
    chosenPart: chosen?.part ?? null,
    moving: moved !== null,
    pickDay: (date) => {
      if (moved) {
        if (date >= day) move(moved, date);
        return;
      }
      setPicked(date);
      setChosen(null);
    },
    pickPart: open,
  };

  const turn = (delta: number) => {
    setMonth(shiftMonth(key, delta));
    setPicked(null);
  };
  const monthNav = (
    <View style={{ flexDirection: 'row', alignItems: 'center', paddingLeft: wide ? 0 : 16, paddingRight: wide ? 0 : 6, paddingTop: 4 }}>
      <Text accessibilityRole="header" style={{ flex: wide ? undefined : 1, marginRight: 8, fontSize: 17, fontWeight: '600', color: p.ink }}>{monthTitle(key, day, wide)}</Text>
      <IconButton name="chevron-left" label={es.calendar.previous} onPress={() => turn(-1)} testID="month-before" />
      <IconButton name="chevron-right" label={es.calendar.following} onPress={() => turn(1)} testID="month-after" />
      {wide || key !== day.slice(0, 7) ? <TextAction label={es.calendar.today} testID="month-today" onPress={() => { setMonth(day.slice(0, 7)); setPicked(null); }} /> : null}
    </View>
  );

  const entries = (list: readonly Delivery[], press: (one: Delivery) => void, prefix: string, when?: (one: Delivery) => string): ReactNode => (
    <Group>
      {list.map((one) => (
        <Entry key={one.branchId} testID={`${prefix}-${one.branchId}`} part={one} kind={kind} summary={notes.get(one.branchId) ?? ''} when={when?.(one)} onPress={() => press(one)} />
      ))}
    </Group>
  );
  /** A free day, and the parts with no day that can be put on it. */
  const free = onDay.length === 0 ? (
      <Group>
        <View style={{ paddingVertical: 11, paddingHorizontal: 16 }}>
          <Text style={{ fontSize: 17, color: p.ink }}>{es.calendar.touch.free}</Text>
          <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink3 }}>{es.calendar.touch.freeHint}</Text>
        </View>
      </Group>
  ) : null;
  // A free day from today on takes a press on a part with no day; otherwise a press opens it.
  const puts = onDay.length === 0 && selected >= day;
  const loose = undated.length > 0 ? (
    <>
      <Sec>{puts ? es.calendar.put : es.calendar.undated}</Sec>
      {entries(undated, (one) => (puts ? move(one, selected) : open(one)), 'undated')}
    </>
  ) : null;
  const dayHead = `${dayHeading(selected)}${selected === day ? ` · ${es.calendar.touch.today}` : ''}`;
  const movingBar = moved ? <Moving part={moved} day={day} onDay={(date) => move(moved, date)} onCancel={() => setMoving(null)} /> : null;
  const next = parts ? sentence(parts, day, kind) : '';
  const freeMonth = parts && !parts.some((one) => dayOfPart(one)?.startsWith(key));
  const detail = ports && part ? <DeliveryDetail key={part.branchId} ports={ports} part={part} /> : null;
  const order = question ? (
    <Order
      question={question}
      kind={kind}
      today={day}
      onClose={() => setQuestion(null)}
      onAnswer={(all) => {
        setQuestion(null);
        write(question.part, question.to, all ? together(question.part, question.behind, question.to) : [moveTo(question.part.branchId, question.to)]);
      }}
    />
  ) : null;
  const column = !wide ? undefined : (order ?? detail ?? (
    <SidePanel testID="delivery-aside" header={<Text style={{ paddingLeft: 4, fontSize: 17, fontWeight: '600', color: p.ink }}>{picked ? dayTitle(picked) : es.calendar.how}</Text>}>
      {picked ? (
        <>
          {onDay.length > 0 ? entries(onDay, open, 'on-day') : <Text style={{ fontSize: 15, color: p.ink2 }}>{es.calendar.nothingThatDay}</Text>}
          {loose}
        </>
      ) : (
        <>
          <Text style={{ fontSize: 14, lineHeight: 21, color: p.ink2 }}>{fill(es.calendar.touch.how, { one: es.calendar.one[kind.gender], noun: kind.noun })}</Text>
          <Text style={{ marginTop: 8, fontSize: 14, lineHeight: 21, color: p.ink2 }}>{es.calendar.howPast}</Text>
          {undated.length > 0 ? (
            <>
              <Sec>{es.calendar.undated}</Sec>
              {entries(undated, open, 'undated')}
            </>
          ) : null}
        </>
      )}
    </SidePanel>
  ));

  return (
    <Page
      testID="deliveries"
      title={notebook.deliveries}
      back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }}
      max={860}
      paper
      panel={column}
      over={
        <>
          {wide ? null : (order ?? detail)}
          <NoticeBar notice={notice} onDone={hush} />
        </>
      }
    >
      {parts ? (
        wide ? (
          <>
            <View style={{ flexDirection: 'row', alignItems: 'flex-end', gap: 16, paddingTop: 8 }}>
              <View style={{ flex: 1 }}>
                <Text accessibilityRole="header" style={{ fontFamily: PROSE_FONT_MEDIUM, fontSize: 28, lineHeight: 36, color: p.ink }}>{notebook.deliveries}</Text>
                <Text testID="delivery-sentence" style={{ fontSize: 14, lineHeight: 22, color: p.ink2 }}>{next}</Text>
              </View>
              <View style={{ width: 150 }}>
                <Seg options={[{ value: 'month', label: es.calendar.month }, { value: 'list', label: es.calendar.list }]} value={mode} onChange={setMode} label={es.calendar.view} />
              </View>
            </View>
            {movingBar}
            {mode === 'month' ? (
              <>
                <View testID="month-head" style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'space-between', columnGap: 16, marginTop: 14, marginBottom: 6 }}>
                  {monthNav}
                  <Legend kind={kind} />
                </View>
                {freeMonth ? <Text style={{ marginBottom: 6, fontSize: 14, color: p.ink3 }}>{`${es.calendar.freeMonth}. ${fill(es.calendar.touch.freeMonth, { one: es.calendar.one[kind.gender], noun: kind.noun })}`}</Text> : null}
                <WideMonth ports={grid} />
              </>
            ) : (
              entries(byDay(parts), open, 'row', (one) => (dayOfPart(one) ? dayShort(one.date ?? '') : es.calendar.noDate))
            )}
          </>
        ) : (
          <>
            <Text testID="delivery-sentence" style={{ marginHorizontal: 4, marginBottom: 12, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{`${next} ${es.calendar.touch.past}`}</Text>
            <Group>
              <View>
                {monthNav}
                <SmallMonth ports={grid} />
                {freeMonth ? <Text style={{ paddingHorizontal: 16, paddingBottom: 10, fontSize: 14, color: p.ink3 }}>{es.calendar.freeMonth}</Text> : null}
                {movingBar}
              </View>
            </Group>
            <Sec>{dayHead}</Sec>
            {onDay.length > 0 ? entries(onDay, open, 'delivery') : free}
            {loose}
          </>
        )
      ) : read.failed ? (
        <Quiet>{es.calendar.failed}</Quiet>
      ) : (
        <DeliveriesGaps />
      )}
    </Page>
  );
}

function Legend({ kind }: { kind: Kind }) {
  const p = usePalette();
  const item = (label: string, style: object) => (
    <View key={label} style={{ flexDirection: 'row', alignItems: 'center', gap: 5 }}>
      <View style={[{ width: 10, height: 10, borderRadius: 3 }, style]} />
      <Text style={{ fontSize: 12, color: p.ink3 }}>{label}</Text>
    </View>
  );
  return (
    <View style={{ flexDirection: 'row', gap: 14 }}>
      {item(es.calendar.legendPublished[kind.gender], { backgroundColor: p.moss4 })}
      {item(es.calendar.legendApproved[kind.gender], { backgroundColor: p.sunk })}
      {item(es.calendar.legendPlanned[kind.gender], { borderWidth: 1.5, borderColor: p.line2 })}
    </View>
  );
}
