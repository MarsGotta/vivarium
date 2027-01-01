// «Revisar»: one place for the whole review of a part. Above, what Vivarium sees by itself, without AI, with its fixes; below, the
// readings the AI makes on the Mac when she asks. And the confirmation of publishing, which nothing here blocks.
import { router } from 'expo-router';
import type { ReactNode } from 'react';
import { Pressable, Text, View } from 'react-native';
import { agree, es, fill } from '@ui/copy/es';
import type { Gender } from '@engine/bindings';
import { warningText } from '@ui/rules/review/story-warnings';

import {
  craftLines,
  footLine,
  nowModel,
  readingRows,
  readLabel,
  sameModelNote,
  stepWords,
  stoppedModel,
  upToDate,
  type NowStep,
  type PublishModel,
  type ReadingRow,
} from './check-model';
import { standingLine } from '../team/ai';
import { review as words } from '../../copy/copy';
import type { SpellingState } from './check-model';
import { usePalette, withAlpha } from '../../theme/palette';
import { Btn, Group, Sec, Foot, prose } from '../../ui/kit';
import { Icon } from '../../ui/Icon';
import { LinesGaps } from '../../ui/skeletons';
import { WaitButton, WaitMark } from '../../ui/waits';
import { Pill } from '../../ui/pill';
import { useRing } from '../../ui/frame';
import type { NowController } from './use-review';
import type { ReadingController } from './use-reading';
import type { Work } from '../../platform/use-wait';

/** A row of the groups of «Revisar»: a name and, at the far end, what there is of it. */
function Line({ title, meta, onPress, testID, separator }: { title: string; meta: string; onPress?: () => void; testID: string; separator?: number }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole={onPress ? 'button' : undefined}
      accessibilityLabel={`${title}, ${meta}`}
      disabled={!onPress}
      onPress={onPress}
      style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12 }}
    >
      {separator !== undefined ? <View style={{ position: 'absolute', top: 0, left: separator, right: 0, height: 1, backgroundColor: p.line }} /> : null}
      <Text style={{ flexShrink: 1, fontSize: 17, lineHeight: 22, color: p.ink }}>{title}</Text>
      <Text style={{ marginLeft: 'auto', fontSize: 15, color: p.ink3 }}>{meta}</Text>
    </Pressable>
  );
}

function Block({ children, separator, testID }: { children: React.ReactNode; separator?: number; testID?: string }) {
  const p = usePalette();
  return (
    <View testID={testID} style={{ paddingVertical: 12, paddingHorizontal: 16 }}>
      {separator !== undefined ? <View style={{ position: 'absolute', top: 0, left: separator, right: 0, height: 1, backgroundColor: p.line }} /> : null}
      {children}
    </View>
  );
}

const actions = { flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 6 } as const;

/** «Uno a uno»: what she is on, in its sentence, why it is one and what to do with it. */
/** The sentence of a step as it is read aloud: each change says whether it goes or comes. */
const spoken = (passage: NowStep['passage']): string =>
  passage
    .map((piece) => (piece.kind === 'same' ? piece.text : ` ${piece.kind === 'del' ? words.now.goes : words.now.comes} ${piece.text} `))
    .join('')
    .replace(/\s+/g, ' ')
    .trim();

function Steps({ now }: { now: NowController }) {
  const p = usePalette();
  const step = now.steps[now.at ?? -1] as NowStep;
  const { title, why } = stepWords(now.steps, now.at ?? 0);
  return (
    <Group ring={useRing()}>
      <Block testID="now-step">
        <Text accessibilityRole="header" accessibilityLiveRegion="polite" style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>
          {title}
        </Text>
        {/* Read whole, saying what goes and what comes: a label on a run of the text is not heard. */}
        <Text testID="step-passage" accessibilityLabel={spoken(step.passage)} style={[prose(false), { marginTop: 8, fontSize: 16, lineHeight: 25, color: p.ink }]}>
          {step.passage.map((piece, index) => (
            <Text
              key={index}
              style={
                piece.kind === 'del'
                  ? { color: p.del, backgroundColor: p.delBg, textDecorationLine: 'line-through' }
                  : piece.kind === 'add'
                    ? { color: p.add, backgroundColor: p.addBg }
                    : undefined
              }
            >
              {piece.text}
            </Text>
          ))}
        </Text>
        <Text style={{ marginTop: 8, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{why}</Text>
        <View style={[actions, { marginTop: 12 }]}>
          <WaitButton small label={es.norm.fixOne} doing={es.waits.saving} disabled={now.busy} work={now.fixCurrent} testID="fix-this" />
          <Pill label={es.norm.leave} variant="quiet" onPress={now.leave} testID="leave" />
          <WaitButton small variant="quiet" label={es.norm.fixRest} doing={es.waits.saving} disabled={now.busy} work={now.fixAll} testID="fix-rest" />
        </View>
      </Block>
    </Group>
  );
}

interface NowProps {
  readonly now: NowController;
  readonly spelling: SpellingState;
  readonly onGoToSpelling: (index: number) => void;
  readonly onOpenRoot: (id: string) => void;
}

function Cards({ now, onOpenRoot }: Pick<NowProps, 'now' | 'onOpenRoot'>) {
  const p = usePalette();
  return (
    <>
      {now.names.map((card) => (
        <View key={card.word} testID={`name-${card.word}`} style={{ marginTop: 10, padding: 12, borderRadius: 12, backgroundColor: p.mossWash }}>
          <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>
            <Text style={{ fontWeight: '600', color: p.ink }}>{`«${card.word}» `}</Text>
            {es.norm.unknownName.looksLike}
          </Text>
          <View style={[actions, { marginTop: 8 }]}>
            {card.rootId ? <Pill label={fill(es.norm.unknownName.alias, { name: card.rootName ?? card.word })} variant="secondary" onPress={() => now.alias(card)} testID={`alias-${card.word}`} /> : null}
            {card.rootId ? <Pill label={card.rootName ?? ''} variant="quiet" onPress={() => onOpenRoot(card.rootId as string)} /> : null}
            <Pill label={es.norm.unknownName.ignore} variant="quiet" onPress={() => now.ignore(card)} testID={`ignore-${card.word}`} />
          </View>
        </View>
      ))}
      {now.warnings.map((warning, index) => (
        <View key={index} testID="story-warning" style={{ marginTop: 10, padding: 12, borderRadius: 12, backgroundColor: p.mossWash }}>
          <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>{warningText(warning)}</Text>
        </View>
      ))}
    </>
  );
}

/** «Al momento, sin IA»: three rows, the craft of the part and the two ways of correcting. */
function Now({ now, spelling, onGoToSpelling, onOpenRoot, facts }: NowProps & { facts: ReviewFacts }) {
  const p = usePalette();
  const ring = useRing();
  if (now.at !== null) return <Steps now={now} />;
  const misspelled = Math.max(0, (typeof spelling.count === 'number' ? spelling.count : 0) - now.leftWords);
  const model = nowModel({ steps: now.steps, misspelled, names: now.names.length, warnings: now.warnings.length, early: facts.named });
  const head = (
    <Sec first>{`${es.norm.heading}, ${es.norm.withoutAi}`}</Sec>
  );
  if (!now.report) {
    return (
      <>
        {head}
        {now.trouble ? (
          <Group ring={ring}>
            <Block>
              <Text style={{ marginBottom: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{now.trouble === 'stale' ? words.now.unsaved : words.now.unreadable}</Text>
              <WaitButton small variant="secondary" label={words.now.again} doing={words.now.checking} work={async () => void (await now.run())} testID="check-again" />
            </Block>
          </Group>
        ) : (
          <View accessible accessibilityLabel={words.now.checking}>
            <LinesGaps widths={['94%', '62%']} />
          </View>
        )}
      </>
    );
  }
  const craft = craftLines(now.report.craft, facts.talks);
  return (
    <>
      {head}
      <Group ring={ring} testID="now">
        {model.clear ? (
          <Line title={es.norm.heading} meta={es.norm.clear} testID="now-clear" />
        ) : (
          [
            <Line
              key="spelling"
              title={es.norm.spelling}
              meta={model.spelling}
              onPress={misspelled > 0 ? () => onGoToSpelling(0) : undefined}
              testID="now-spelling"
            />,
            <Line key="marks" title={es.norm.marks} meta={model.marks} testID="now-marks" />,
            <Line key="names" title={es.norm.names} meta={model.names} testID="now-names" />,
            <Line key="early" title={es.norm.early} meta={model.early} testID="now-early" />,
          ]
        )}
        <Block testID="now-craft">
          <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>{craft.title}</Text>
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{craft.detail}</Text>
          {model.oneByOne ? (
            <View style={[actions, { marginTop: 10 }]}>
              {model.fix ? <WaitButton small variant="secondary" label={model.fix} doing={es.waits.saving} disabled={now.busy} work={now.fixAll} testID="fix-all" /> : null}
              <Pill label={es.norm.oneByOne} variant="quiet" onPress={now.oneByOne} testID="one-by-one" />
            </View>
          ) : null}
        </Block>
      </Group>
      {now.report.recorded ? null : <Foot>{es.norm.unrecorded}</Foot>}
      <Cards now={now} onOpenRoot={onOpenRoot} />
    </>
  );
}

/** `.vm-check`: the box of a reading, marked or not. */
function Choice({ label, about, on, onPress, testID, separator }: { label: string; about: string; on: boolean; onPress: () => void; testID: string; separator?: number }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole="checkbox"
      accessibilityState={{ checked: on }}
      accessibilityLabel={`${label}, ${about}`}
      onPress={onPress}
      style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', gap: 12 }}
    >
      {separator !== undefined ? <View style={{ position: 'absolute', top: 0, left: separator, right: 0, height: 1, backgroundColor: p.line }} /> : null}
      <View style={{ width: 24, height: 24, borderRadius: 6, alignItems: 'center', justifyContent: 'center', backgroundColor: on ? p.moss : 'transparent', borderWidth: on ? 0 : 1.5, borderColor: p.line2 }}>
        {on ? <Icon name="check" size={16} color={p.onAccent} /> : null}
      </View>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>{label}</Text>
        <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{about}</Text>
      </View>
    </Pressable>
  );
}

function Reading({ row, onComments, separator }: { row: ReadingRow; onComments: () => void; separator?: number }) {
  const p = usePalette();
  const found = row.state === 'done' && row.comments > 0;
  return (
    <Pressable
      testID={`reading-${row.id}`}
      accessibilityRole={found ? 'button' : undefined}
      accessibilityLabel={`${row.label} ${row.reader}, ${row.says}`}
      disabled={!found}
      onPress={onComments}
      style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 10 }}
    >
      {separator !== undefined ? <View style={{ position: 'absolute', top: 0, left: separator, right: 0, height: 1, backgroundColor: p.line }} /> : null}
      <WaitMark waiting={row.state === 'reading'} doing={es.review.label}>
        {row.state === 'done' ? (
          <Icon name="check" size={18} color={p.moss} />
        ) : row.state === 'next' ? (
          <Icon name="circle" size={16} color={p.ink3} />
        ) : (
          <View style={{ width: 16, height: 16 }} />
        )}
      </WaitMark>
      <Text style={{ flexShrink: 1, fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>
        {row.label}
        {row.reader ? <Text style={{ fontWeight: '400', fontSize: 13, color: p.ink3 }}>{` ${row.reader}`}</Text> : null}
      </Text>
      <Text style={{ marginLeft: 'auto', fontSize: 15, color: found ? p.moss : p.ink3 }}>{row.says}</Text>
    </Pressable>
  );
}

interface ReadingsProps {
  readonly reading: ReadingController;
  readonly gender: Gender;
  /** «parte». */
  readonly noun: string;
  /** She has words selected: only those are read. */
  readonly selected: boolean;
  readonly onComments: () => void;
}

/** «Para que la lea la IA, conecta Claude o Codex», or what keeps the Mac from reading now. */
function NoReader({ reading, gender }: Pick<ReadingsProps, 'reading' | 'gender'>) {
  const p = usePalette();
  const unconnected = reading.standing === 'none' || reading.standing === 'noAgent';
  return (
    <Block testID="no-reader">
      <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{unconnected ? agree(es.review.needsAi, gender) : standingLine(reading.standing)}</Text>
      {unconnected ? <Btn small variant="secondary" label={es.review.connect} onPress={() => router.push('/ajustes')} style={{ alignSelf: 'flex-start', marginTop: 10 }} testID="connect" /> : null}
    </Block>
  );
}

function Stopped({ reading }: { reading: ReadingController }) {
  const p = usePalette();
  const model = reading.news ? stoppedModel(reading.news, reading.offered, reading.codex) : null;
  if (!model) return null;
  return (
    <View testID="reading-stopped" accessibilityLiveRegion="polite" style={{ marginBottom: 10, padding: 14, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
        <Icon name="triangle-alert" size={18} color={p.warn} />
        <Text style={{ flexShrink: 1, fontSize: 15, fontWeight: '600', color: p.ink }}>{model.title}</Text>
      </View>
      <Text style={{ marginTop: 4, fontSize: 14, lineHeight: 20, color: p.ink }}>{model.body}</Text>
      <View style={[actions, { marginTop: 10 }]}>
        {model.goOn ? (
          <WaitButton
            small
            variant="secondary"
            label={model.goOn === 'codex' ? es.review.continueWithCodex : es.review.retry}
            doing={es.review.label}
            work={() => reading.goOn(model.from, model.goOn === 'codex' ? 'codex' : null)}
            testID="reading-go-on"
          />
        ) : null}
        <Pill label={es.review.later} variant="quiet" onPress={reading.dismiss} testID="reading-later" />
      </View>
    </View>
  );
}

/** «Que la lea la IA»: what to look at, the readings under way or what the last one was. */
function Readings({ reading, gender, noun, selected, onComments }: ReadingsProps) {
  const p = usePalette();
  const ring = useRing();
  const { news, offered, running } = reading;
  const note = news ? sameModelNote(news, offered) : null;
  const stopped = news ? stoppedModel(news, offered, reading.codex) : null;
  const rows = news && (running || stopped) ? readingRows(news, offered) : [];
  const read = !selected && !reading.again ? upToDate(reading.last, reading.chosen, offered, gender, Date.now() / 1000) : null;
  const body = () => {
    if (running) {
      return [
        ...rows.map((row) => <Reading key={row.id} row={row} onComments={onComments} />),
        <Block key="stop">
          <View style={actions}>
            <WaitButton small variant="secondary" label={es.review.stop} doing={es.review.stop} work={reading.stop} testID="reading-stop" />
            <Text style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{es.review.goOnWriting}</Text>
          </View>
        </Block>,
      ];
    }
    if (reading.standing !== 'ready') return <NoReader reading={reading} gender={gender} />;
    if (stopped) return rows.map((row) => <Reading key={row.id} row={row} onComments={onComments} />);
    if (read) {
      return [
        <Line key="read" title={read.names} meta={read.comments} onPress={onComments} testID="read" />,
        <Block key="again">
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3, marginBottom: 8 }}>{`${read.when.replace(/^./, (letter) => letter.toUpperCase())}. ${es.review.unchanged}`}</Text>
          <Pill label={es.review.again} variant="secondary" onPress={reading.readAgain} testID="read-again" />
        </Block>,
      ];
    }
    return [
      ...offered.map((option) => (
        <Choice key={option.id} label={option.label} about={option.about} on={reading.chosen.includes(option.id)} onPress={() => reading.toggle(option.id)} testID={`choice-${option.id}`} />
      )),
      <Block key="ask">
        <View style={{ alignItems: 'flex-start' }}>
          <WaitButton small label={readLabel(noun, gender, selected)} doing={es.review.label} disabled={reading.chosen.length === 0} work={reading.start} testID="read-part" />
        </View>
      </Block>,
    ];
  };
  return (
    <>
      <Sec>{agree(es.review.heading, gender)}</Sec>
      <Stopped reading={reading} />
      {note ? (
        <View testID="same-model" style={{ marginBottom: 10, padding: 14, borderRadius: 12, backgroundColor: withAlpha(p.mossRgb, 0.08) }}>
          <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{note.title}</Text>
          <Text style={{ marginTop: 4, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{note.body}</Text>
        </View>
      ) : null}
      <Group ring={ring} testID="readings">
        {body()}
      </Group>
    </>
  );
}

export interface ReviewBodyProps extends NowProps, ReadingsProps {
  readonly published: boolean;
  /** Whether the part is one that gets published, and so is read by the AI. */
  readonly readable: boolean;
  /** What the part names before it is explained (E160). */
  readonly early?: ReactNode;
  /** What the work and the text are, as the four rows and the foot say them. */
  readonly facts?: ReviewFacts;
}

export interface ReviewFacts {
  /** The work writes dialogue, a hyphen being its dash. */
  readonly talks: boolean;
  /** It comes out together: a text is approved, not published. */
  readonly together: boolean;
  /** How many names the text uses before they are explained. */
  readonly named: number;
}

const PLAIN_FACTS: ReviewFacts = { talks: true, together: false, named: 0 };

export function ReviewBody(props: ReviewBodyProps) {
  const { reading, published, readable, facts = PLAIN_FACTS } = props;
  return (
    <View testID="review-body" style={{ flexGrow: 1 }}>
      <Now facts={facts} now={props.now} spelling={props.spelling} onGoToSpelling={props.onGoToSpelling} onOpenRoot={props.onOpenRoot} />
      {props.early}
      {readable ? <Readings reading={reading} gender={props.gender} noun={props.noun} selected={props.selected} onComments={props.onComments} /> : null}
      <Foot>{footLine(reading.last, reading.running || (!reading.again && upToDate(reading.last, reading.chosen, reading.offered, props.gender, Date.now() / 1000) !== null), published, Date.now() / 1000, facts.together)}</Foot>
    </View>
  );
}

/** What «Publicar» says before it marks the part: Vivarium publishes nothing, and what is still open blocks nothing. */
export function PublishBody({ model, onCopy, onReview, onConfirm, notice, takeaway }: {
  model: PublishModel;
  onCopy: Work;
  onReview: () => void;
  onConfirm: Work;
  notice: string | null;
  /** The HTML and PDF and the header image, between the copy and what is left open. */
  takeaway?: ReactNode;
}) {
  const p = usePalette();
  return (
    <View testID="publish-body" style={{ flexGrow: 1 }}>
      <Text style={{ marginHorizontal: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{es.publish.body}</Text>
      <View style={{ marginTop: 14 }}>
        <WaitButton wide variant="secondary" icon="copy" label={`${words.copyText} · ${model.reading}`} doing={words.copyText} work={onCopy} testID="publish-copy" />
      </View>
      {notice ? (
        <Text testID="publish-notice" accessibilityLiveRegion="polite" style={{ marginTop: 8, marginHorizontal: 4, fontSize: 14, lineHeight: 20, color: p.ink2 }}>
          {notice}
        </Text>
      ) : null}
      {takeaway}
      {model.open ? (
        <View testID="publish-open" style={{ marginTop: 14, padding: 14, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
          <Text style={{ fontSize: 15, lineHeight: 21, fontWeight: '600', color: p.ink }}>{model.open}</Text>
          <Text style={{ marginTop: 4, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{model.since}</Text>
          <View style={{ alignItems: 'flex-start', marginTop: 10 }}>
            <Pill label={es.publish.review} variant="secondary" onPress={onReview} testID="publish-review" />
          </View>
        </View>
      ) : null}
      <View style={{ marginTop: 14, marginHorizontal: 4, gap: 4 }}>
        <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink3 }}>{es.publish.marking}</Text>
        {[model.facts, es.publish.cycleClose]
          .filter((line): line is string => line !== null)
          .map((line) => (
            <Text key={line} style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>
              {line}
            </Text>
          ))}
      </View>
      <View style={{ flexGrow: 1, minHeight: 20 }} />
      <WaitButton wide label={model.confirm} doing={es.waits.saving} work={onConfirm} testID="publish-confirm" />
    </View>
  );
}
