// A guide's secret on the phone and the iPad (iPhoneLibreSabeRecorrido, iPhoneLibreSabeDetalle): where it is named, explained and used,
// one row each, and what can be done when it is named before it is explained.
import { Fragment } from 'react';
import { Pressable, Text, View } from 'react-native';
import type { Discoveries, DiscoveryLook, DiscoverySecret } from '@engine/bindings';
import { discoveries as copy } from '@ui/copy/discoveries';
import { es, fill } from '@ui/copy/es';
import { numberOf } from '@ui/rules/story/discoveries';
import type { Line } from '@ui/rules/story/discoveries-path';

import { usePalette } from '../../../theme/palette';
import { useWide } from '../../../ui/board';
import { Btn, Card, Sec, prose } from '../../../ui/kit';
import { Link } from './bits';

const TRACES = { named: copy.traceNamed, explained: copy.traceExplained, used: copy.traceUsed } as const;

/** The kind of a dot: `early` is a name met before it is explained, `unset` what has no sentence yet. */
export type Dot = 'named' | 'early' | 'explained' | 'used' | 'unset';

export function TraceDot({ kind }: { kind: Dot }) {
  const p = usePalette();
  const full = kind === 'explained' || kind === 'used';
  const ring = kind === 'early' ? p.warn : kind === 'unset' ? p.ink3 : p.moss;
  return (
    <View
      testID={`trace-${kind}`}
      style={{ width: 12, height: 12, borderRadius: 6, backgroundColor: kind === 'used' ? p.moss4 : kind === 'explained' ? p.moss : p.raised, borderWidth: full ? 0 : kind === 'unset' ? 1.5 : 2, borderStyle: kind === 'unset' ? 'dashed' : 'solid', borderColor: ring }}
    />
  );
}

interface Step {
  readonly dot: Dot;
  readonly words: string;
  readonly where: string;
  readonly column: number;
  readonly pending: boolean;
}

/** The rows of a secret, in the order of the work, and last what is still to be placed. */
function stepsOf(read: Discoveries, index: number, early: boolean): Step[] {
  const secret = read.secrets[index]!;
  const column = (at: number | null) => (at === null ? read.groups.length : (read.parts[at]?.group ?? 0));
  const told: Step[] = secret.trail.map((one) => ({ dot: one.kind === 'named' && early ? 'early' : one.kind, words: TRACES[one.kind], where: numberOf(read, one.at), column: column(one.at), pending: false }));
  const waits = read.moments.find((moment) => moment.secret === index && moment.pending);
  if (!waits) return told;
  return [...told, { dot: 'unset', words: copy.traceExplained, where: waits.at === null ? copy.pickCircle : numberOf(read, waits.at), column: column(waits.at), pending: true }];
}

/** A stretch of the line down, dashed where nothing is told yet. */
function Rail({ dashed, half }: { dashed: boolean; half?: 'above' | 'below' }) {
  const p = usePalette();
  const place = half === 'above' ? { top: 0, bottom: '50%' as const } : half === 'below' ? { top: '50%' as const, bottom: 0 } : { top: 0, bottom: 0 };
  return (
    <View style={{ position: 'absolute', left: 14, width: 2, overflow: 'hidden', ...place }}>
      {dashed ? (
        Array.from({ length: 12 }, (_, at) => <View key={at} style={{ height: 3, marginBottom: 5, backgroundColor: p.line2 }} />)
      ) : (
        <View style={{ flex: 1, backgroundColor: p.moss4 }} />
      )}
    </View>
  );
}

/** Nothing is told after a name met too early, nor on the way to what is still to be placed. */
const dashedAfter = (step: Step, next: Step | undefined) => step.dot === 'early' || (next?.pending ?? false);

function StepRow({ name, step, above, below, onPress, testID }: { name: string; step: Step; above: boolean | null; below: boolean | null; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={`${name}: ${step.words}, ${step.where}`} onPress={onPress} style={{ flexDirection: 'row', alignItems: 'center', gap: 12, minHeight: 46 }}>
      <View style={{ width: 30, alignSelf: 'stretch', alignItems: 'center', justifyContent: 'center' }}>
        {above === null ? null : <Rail dashed={above} half="above" />}
        {below === null ? null : <Rail dashed={below} half="below" />}
        <View style={{ padding: 2, borderRadius: 8, backgroundColor: p.raised }}>
          <TraceDot kind={step.dot} />
        </View>
      </View>
      <Text style={{ flex: 1, fontSize: 15, lineHeight: 20, color: p.ink }}>{step.words}</Text>
      <Text style={{ fontSize: 14, lineHeight: 20, fontWeight: step.where === copy.pickCircle ? '600' : '400', color: step.where === copy.pickCircle ? p.moss : p.ink3 }}>{step.where}</Text>
    </Pressable>
  );
}

/** «Estás aquí», between what is behind where she writes and what is ahead. */
function Here({ dashed }: { dashed: boolean }) {
  const p = usePalette();
  return (
    <View testID="path-here" style={{ flexDirection: 'row', alignItems: 'center', gap: 12, minHeight: 26 }}>
      <View style={{ width: 30, alignSelf: 'stretch' }}>
        <Rail dashed={dashed} />
      </View>
      <Text style={{ fontSize: 12, fontWeight: '600', color: p.mossInk }}>{es.outlineViews.here}</Text>
    </View>
  );
}

/** The line down a guide's card on the iPhone. */
export function GuideDown({ read, line, early, onHistory, onPlace }: { read: Discoveries; line: Line; early: boolean; onHistory: () => void; onPlace: () => void }) {
  const steps = stepsOf(read, read.secrets.findIndex((one) => one.id === line.secret), early);
  const here = read.here === null ? -1 : (read.parts[read.here]?.group ?? -1);
  return (
    <View>
      {steps.map((step, at) => {
        const next = steps[at + 1];
        const below = next ? dashedAfter(step, next) : null;
        return (
          <Fragment key={at}>
            <StepRow name={line.name} step={step} above={at ? dashedAfter(steps[at - 1]!, step) : null} below={below} onPress={step.pending ? onPlace : onHistory} testID={`step-${line.secret}-${at}`} />
            {next && step.column <= here && next.column > here ? <Here dashed={below ?? false} /> : null}
          </Fragment>
        );
      })}
    </View>
  );
}

/** Each place it comes out, with its sentence, in one card. */
function Trail({ read, secret, onPart }: { read: Discoveries; secret: DiscoverySecret; onPart: (at: number) => void }) {
  const p = usePalette();
  return (
    <Card style={{ marginTop: 8, paddingVertical: 0, paddingHorizontal: 0 }}>
      {secret.trail.map((one, index) => (
        <Pressable key={index} testID={`trail-${index}`} accessibilityRole="button" accessibilityLabel={[numberOf(read, one.at), TRACES[one.kind], one.sentence].filter(Boolean).join(', ')} onPress={() => onPart(one.at)} style={{ flexDirection: 'row', gap: 12, paddingVertical: 12, paddingHorizontal: 14, borderTopWidth: index ? 1 : 0, borderTopColor: p.line }}>
          <Text style={{ minWidth: 46, fontSize: 14, lineHeight: 20, color: p.moss }}>{numberOf(read, one.at)}</Text>
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: 14, lineHeight: 20, fontWeight: '600', color: p.ink }}>{TRACES[one.kind]}</Text>
            {one.sentence ? <Text style={[prose(false), { fontSize: 15, lineHeight: 21, color: p.ink2 }]}>{one.sentence}</Text> : null}
          </View>
        </Pressable>
      ))}
    </Card>
  );
}

/** The moments in their card and, when the name comes too early, what she can do about it. */
export function Guide({ read, secret, early, onPart }: { read: Discoveries; secret: DiscoverySecret; early: DiscoveryLook | null; onPart: (at: number) => void }) {
  const p = usePalette();
  return (
    <View testID="guide">
      <Trail read={read} secret={secret} onPart={onPart} />
      {early ? (
        <>
          <Sec>{copy.whatToDo}</Sec>
          <Card>
            <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{fill(copy.whatToDoDetail, { part: numberOf(read, early.at) })}</Text>
          </Card>
        </>
      ) : null}
    </View>
  );
}

/** «Está bien así» first and «Abrir la raíz» after it: stacked on the iPhone, side by side on the iPad. */
export function GuideActions({ early, onFine, onRoot }: { early: DiscoveryLook | null; onFine: (key: string, fact: string) => void; onRoot: () => void }) {
  const wide = useWide();
  return (
    <View style={{ marginTop: 18, gap: wide ? 14 : 8, flexDirection: wide ? 'row' : 'column', alignItems: wide ? 'center' : 'stretch' }}>
      {early ? <Btn wide={!wide} small={wide} label={copy.fine} onPress={() => onFine(early.key, early.fact)} testID="panel-fine" /> : null}
      {wide ? <Link strong label={copy.openRoot} onPress={onRoot} testID="open-root" /> : <Btn wide variant="secondary" label={copy.openRoot} onPress={onRoot} testID="open-root" />}
    </View>
  );
}
