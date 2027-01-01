// The way of waiting, in one place (the board «Las esperas»): the gaps with the shape of what comes, which breathe and have no shine; the
// button that turns off, spins and tells how it ended; and what is said when an answer takes long or does not come. The times and the
// rules are `platform/waits.ts`.
import { KiProgress } from '@kimen/react-native/ki-progress';
import { KiSkeleton } from '@kimen/react-native/ki-skeleton';
import { KiSpinner } from '@kimen/react-native/ki-spinner';
import { KimenThemeProvider, useKimenTheme, type NativeTokenGroup } from '@kimen/react-native/theme';
import { tokens as skeletonTokens } from '@kimen/react-native/theme/onmars/ki-skeleton';
import { tokens as spinnerTokens } from '@kimen/react-native/theme/onmars/ki-spinner';
import { createContext, useContext, useEffect, useMemo, useRef, type ReactNode } from 'react';
import { Animated, Easing, Pressable, StyleSheet, Text, View, type DimensionValue, type StyleProp, type ViewStyle } from 'react-native';
import { es, fill } from '@ui/copy/es';

import { useLate, usePress, useStage, type Work } from '../platform/use-wait';
import { appearsAtEnd, BREATH, SHOW_AFTER, wordOf, type ButtonState } from '../platform/waits';
import { paletteFor, usePalette } from '../theme/palette';
import { selectVivariumTheme, vivariumGroup } from '../theme/vivarium-theme';
import { Icon } from './Icon';
import { buttonLook, type ButtonVariant } from './kit';

type Ink = 'ink' | 'paper' | 'moss';

/** Kimen's group with the colours a place gives it. */
function tinted(group: NativeTokenGroup, colours: (scheme: 'light' | 'dark') => Readonly<Record<string, string>>): NativeTokenGroup {
  const own = vivariumGroup(group);
  return { ...own, select: (options) => ({ ...own.select(options), ...colours(options.scheme ?? 'light') }) };
}

// `.vv-sk` is sunk on the paper and a line in the sidebar; at night both take the lighter line, or they would not be seen.
const gaps = (light: 'sunk' | 'line') => [
  tinted(skeletonTokens, (scheme) => ({ 'ki-skeleton-bg': paletteFor(scheme)[scheme === 'dark' ? 'line2' : light] })),
];
const GAPS = { page: gaps('sunk'), sidebar: gaps('line') };

const ring = (ink: Ink) => [
  tinted(spinnerTokens, (scheme) => ({ 'ki-spinner-indicator': paletteFor(scheme)[ink], 'ki-spinner-track': paletteFor(scheme).line2 })),
];
const RINGS: Readonly<Record<Ink, NativeTokenGroup[]>> = { ink: ring('ink'), paper: ring('paper'), moss: ring('moss') };

/** Kimen's ring in the ink of what holds it. */
export function Ring({ label, ink = 'ink', testID }: { label: string; ink?: Ink; testID?: string }) {
  return (
    <KimenThemeProvider theme={selectVivariumTheme} groups={RINGS[ink]}>
      <KiSpinner size="sm" label={label} testID={testID} />
    </KimenThemeProvider>
  );
}

const Breath = createContext<Animated.AnimatedInterpolation<number> | number>(1);

/** One breath for all the gaps of a page: whole, two thirds and whole again. Still when she asked for less motion. */
function useBreath(): Animated.AnimatedInterpolation<number> | number {
  const { reducedMotion } = useKimenTheme();
  const at = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    if (reducedMotion) return undefined;
    const ease = Easing.bezier(0.42, 0, 0.58, 1);
    // The board eases each half of the breath: in to the middle, and out of it.
    const halves = (t: number) => (t < 0.5 ? ease(t * 2) / 2 : 0.5 + ease(t * 2 - 1) / 2);
    const loop = Animated.loop(Animated.timing(at, { toValue: 1, duration: BREATH, easing: halves, useNativeDriver: true, isInteraction: false }));
    loop.start();
    return () => loop.stop();
  }, [at, reducedMotion]);
  return useMemo(() => (reducedMotion ? 1 : at.interpolate({ inputRange: [0, 0.5, 1], outputRange: [1, 0.6, 1] })), [at, reducedMotion]);
}

/**
 * Hidden until the wait has lasted 200 milliseconds. The screen's thread counts them, and not the app's: a read of the author's folder
 * holds the app's thread, and the gaps have to come all the same.
 */
function Appears({ children, style }: { children: ReactNode; style?: StyleProp<ViewStyle> }) {
  const shown = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    const reveal = Animated.timing(shown, { toValue: 1, duration: SHOW_AFTER, easing: appearsAtEnd, useNativeDriver: true, isInteraction: false });
    reveal.start();
    return () => reveal.stop();
  }, [shown]);
  return <Animated.View style={[style, { opacity: shown }]}>{children}</Animated.View>;
}

function Breathing({ children }: { children: ReactNode }) {
  return <Breath.Provider value={useBreath()}>{children}</Breath.Provider>;
}

/** The gaps of a page, or of a piece of it: nothing before 200 milliseconds, and to a screen reader one busy place with a name. */
export function Skeleton({ children, sidebar = false, style, testID }: { children: ReactNode; sidebar?: boolean; style?: StyleProp<ViewStyle>; testID?: string }) {
  return (
    <KimenThemeProvider theme={selectVivariumTheme} groups={sidebar ? GAPS.sidebar : GAPS.page}>
      <View accessible accessibilityRole="progressbar" accessibilityLabel={es.waits.opening} accessibilityState={{ busy: true }} pointerEvents="none" testID={testID} style={style}>
        <Appears>
          <Breathing>{children}</Breathing>
        </Appears>
      </View>
    </KimenThemeProvider>
  );
}

const RADIUS = { line: 6, serif: 5, box: 12, dot: 999, tag: 8 } as const;

/** `.vv-sk`: one gap. A line of text, a line of prose, a box, a circle or a small control. */
export function Gap({ w = '100%', h = 12, shape = 'line', style }: { w?: DimensionValue; h?: number; shape?: keyof typeof RADIUS; style?: StyleProp<ViewStyle> }) {
  const opacity = useContext(Breath);
  return (
    <Animated.View style={[{ width: w, height: h, borderRadius: RADIUS[shape], overflow: 'hidden' }, style, { opacity }]}>
      <KiSkeleton animated={false} shape="rect" blockSize={String(h)} />
    </Animated.View>
  );
}

/** The end of a row whose own work is under way: what stands there spins in its place, and is itself again when it ends. */
export function WaitMark({ waiting, doing, children, testID }: { waiting: boolean; doing: string; children?: ReactNode; testID?: string }) {
  const spinning = useLate(waiting, SHOW_AFTER);
  return (
    <View testID={testID} style={{ minWidth: 20, minHeight: 20, alignItems: 'center', justifyContent: 'center' }}>
      <View style={{ opacity: spinning ? 0 : 1 }}>{children}</View>
      {spinning ? (
        <View pointerEvents="none" style={[StyleSheet.absoluteFill, { alignItems: 'center', justifyContent: 'center' }]}>
          <Ring label={doing} />
        </View>
      ) : null}
    </View>
  );
}

/** A button that is only an icon and whose work takes time: off from the press, and spinning in its place. Why it failed is said by the page. */
export function WaitIcon({ name, label, work, size = 22, color, disabled = false, style, testID }: { name: string; label: string; work: Work; size?: number; color: string; disabled?: boolean; style?: ViewStyle; testID?: string }) {
  const { state, press } = usePress(work);
  const waiting = state.kind === 'waiting';
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: disabled || waiting, busy: waiting }}
      disabled={disabled || waiting}
      onPress={press}
      style={[{ width: 36, height: 36, borderRadius: 18, alignItems: 'center', justifyContent: 'center', opacity: disabled && !waiting ? 0.5 : 1 }, style]}
    >
      <WaitMark waiting={waiting} doing={label}>
        <Icon name={name} size={size} color={color} />
      </WaitMark>
    </Pressable>
  );
}

export interface WaitButtonProps {
  readonly label: string;
  /** What it is doing while it waits, for a screen reader: «Creando la raíz». */
  readonly doing: string;
  readonly work: Work;
  readonly variant?: ButtonVariant;
  readonly small?: boolean;
  readonly wide?: boolean;
  /** It cannot be pressed now, because something is missing or another button of the same place is at work. */
  readonly disabled?: boolean;
  /** The same work is already under way, started somewhere else or before this button was drawn. */
  readonly busy?: boolean;
  readonly testID?: string;
  /** Its mark before the word, as a board draws it. */
  readonly icon?: string;
}

/** What is on the button: its word, the tick of what it did, or the ring over a word that keeps its room. */
function Face({ word, done, spinning, doing, look, icon }: { word: string; done: boolean; spinning: boolean; doing: string; look: ReturnType<typeof buttonLook>; icon?: string }) {
  return (
    <>
      {done ? <Icon name="check" size={16} color={look.ink} /> : null}
      {!done && icon ? <Icon name={icon} size={18} color={look.ink} /> : null}
      <Text style={[look.text, { flexShrink: 1, textAlign: 'center', opacity: spinning ? 0 : 1 }]}>{word}</Text>
      {spinning ? (
        <View pointerEvents="none" style={[StyleSheet.absoluteFill, { alignItems: 'center', justifyContent: 'center' }]}>
          <Ring label={doing} ink={look.ring} />
        </View>
      ) : null}
    </>
  );
}

/** Why it failed, under the button. */
function Reason({ state, testID }: { state: ButtonState; testID?: string }) {
  const p = usePalette();
  if (state.kind !== 'failed') return null;
  return (
    <Text testID={testID ? `${testID}-reason` : undefined} style={{ fontSize: 13, lineHeight: 19, color: p.ink }}>
      {state.reason}
    </Text>
  );
}

const place = (wide?: boolean): ViewStyle => (wide ? { alignSelf: 'stretch', alignItems: 'stretch' } : { alignItems: 'flex-start' });

/**
 * A button whose work takes time. Off from the press, spinning after 200 milliseconds in the same width, then «Copiado» for two seconds,
 * or the reason beside it and «Volver a intentarlo» in its place.
 */
export function WaitButton({ label, doing, work, variant = 'primary', small, wide, disabled = false, busy = false, testID, icon }: WaitButtonProps) {
  const p = usePalette();
  const { state, press } = usePress(work);
  const waiting = busy || state.kind === 'waiting';
  const spinning = useLate(waiting, SHOW_AFTER);
  const off = disabled || waiting;
  const rest = state.kind === 'rest';
  const width = useRef(0);
  const look = buttonLook(p, variant, small);
  const word = wordOf(state, label, es.waits.retry);
  return (
    <View style={[{ flexShrink: 1, gap: 6 }, place(wide)]}>
      <Pressable
        testID={testID}
        accessibilityRole="button"
        accessibilityLabel={word}
        accessibilityState={{ disabled: off, busy: waiting }}
        disabled={off}
        onPress={press}
        onLayout={rest ? ({ nativeEvent }) => (width.current = nativeEvent.layout.width) : undefined}
        style={[look.box, { minWidth: rest ? undefined : width.current, opacity: off && !waiting ? 0.4 : 1 }]}
      >
        <Face word={word} done={state.kind === 'done'} spinning={spinning} doing={doing} look={look} icon={icon} />
      </Pressable>
      <Reason state={state} testID={testID} />
    </View>
  );
}

/** Something counted for real: «12 de 41 partes». Never a percentage nobody measured. */
export interface Count {
  readonly value: number;
  readonly max: number;
  readonly label: string;
}

export interface AnswerWaitProps {
  /** Who was asked: Claude, Codex or the Mac. */
  readonly who: string;
  /** What it is doing: «Leyendo la parte». */
  readonly title: string;
  readonly detail?: string;
  readonly count?: Count;
  /** Changes with every sign of life of who was asked. */
  readonly beat?: unknown;
  /** Stops it. Left out where nothing can be stopped, and then nothing offers to. */
  readonly onStop?: Work;
  /** Asks again, where going on needs it: the last question may have been lost with the answer. */
  readonly onGoOn?: () => void;
  readonly stopLabel?: string;
  /** In the middle of what holds it, as the sheet that pairs the Mac draws its words. */
  readonly centred?: boolean;
  /** The shape of the answer, while it is short. */
  readonly children?: ReactNode;
  readonly testID?: string;
  readonly style?: StyleProp<ViewStyle>;
}

function Stop({ label, work, testID }: { label: string; work: Work; testID?: string }) {
  return <WaitButton label={label} doing={label} variant="quiet" small work={work} testID={testID ? `${testID}-stop` : undefined} />;
}

/** Thirty seconds without an answer: it is said, and she chooses between going on and stopping. */
function Stuck({ who, centred, onGoOn, stop, testID, style }: Pick<AnswerWaitProps, 'who' | 'centred' | 'testID' | 'style'> & { onGoOn: () => void; stop: ReactNode }) {
  const p = usePalette();
  const textAlign = centred ? 'center' : 'left';
  return (
    <View testID={testID} style={[{ alignItems: centred ? 'center' : undefined }, style]}>
      <Text accessibilityRole="header" style={{ textAlign, fontSize: 15, lineHeight: 20, fontWeight: '600', color: p.ink }}>{es.waits.stuckTitle}</Text>
      <Text style={{ textAlign, marginTop: 4, marginBottom: 14, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{fill(es.waits.stuckDetail, { who })}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6 }}>
        <WaitButton label={es.waits.goOn} doing={es.waits.goOn} variant="secondary" small work={onGoOn} testID={testID ? `${testID}-go-on` : undefined} />
        {stop}
      </View>
    </View>
  );
}

/** What it is doing, and over ten seconds what exactly, in stronger ink. */
function Doing({ title, detail, long, centred }: { title: string; detail?: string; long: boolean; centred: boolean }) {
  const p = usePalette();
  const textAlign = centred ? 'center' : 'left';
  return (
    <View style={{ gap: 4 }}>
      <Text style={{ textAlign, fontSize: 15, lineHeight: 21, fontWeight: long ? '600' : '400', color: long ? p.ink : p.ink2 }}>{title}</Text>
      {long && detail ? <Text style={{ textAlign, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{detail}</Text> : null}
    </View>
  );
}

/** What was counted, or the shape of the answer. */
function Coming({ count, children }: Pick<AnswerWaitProps, 'count' | 'children'>) {
  if (count) return <KiProgress value={count.value} max={count.max} label={count.label} />;
  return children ? <Skeleton>{children}</Skeleton> : null;
}

/** What stands in the place of an answer that comes from somewhere else, by how long it has been waited for. */
export function AnswerWait({ who, title, detail, count, beat, onStop, onGoOn, stopLabel = es.waits.stop, centred = false, children, testID, style }: AnswerWaitProps) {
  const { stage, goOn } = useStage(true, beat);
  const resume = () => {
    goOn();
    onGoOn?.();
  };
  const stop = onStop ? <Stop label={stopLabel} work={onStop} testID={testID} /> : null;
  if (stage === 'quiet') return <View testID={testID} accessibilityState={{ busy: true }} style={style} />;
  if (stage === 'stuck') return <Stuck who={who} centred={centred} onGoOn={resume} stop={stop} testID={testID} style={style} />;
  return (
    <View testID={testID} accessibilityLiveRegion="polite" style={[{ gap: 10, alignItems: centred ? 'center' : undefined }, style]}>
      <Doing title={title} detail={detail} long={stage === 'long'} centred={centred} />
      <Coming count={count}>{children}</Coming>
      {/* A quiet button has no box: its word lines up with the ones above. */}
      {stage === 'long' && stop ? <View style={{ marginLeft: centred ? 0 : -14 }}>{stop}</View> : null}
    </View>
  );
}
