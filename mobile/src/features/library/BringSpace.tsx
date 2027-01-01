// «Traer mi espacio», from the Bienvenida (P25, E128): where the copy is, what it holds and how far it has come. It comes into the
// space the app opened on; one that already holds something of hers is joined to the copy instead, after asking.
import type { CloudFound, CloudOutcome, CloudProgress, CloudRefusal, GithubCopies, GithubCopy } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { arrivingLines, whenWords } from '@ui/rules/cloud/cloud';
import { router } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { useCloud, useCloudClock } from '../cloud/cloud-context';
import { useLaunchStep } from '../../platform/launch-step';
import { useSpace } from '../../space/space-context';
import { refusalWords, signInToGithub, type Typed, useConnect, useOpenCode } from '../cloud/use-connect';
import { onDevice } from '../cloud/cloud-model';
import { phoneCloud } from '../../copy/cloud-copy';
import type { Device } from '../../copy/copy';
import { LargeTitle, PhoneScreen } from '../../ui/phone';
import { usePalette } from '../../theme/palette';
import { Emblem } from '../../ui/emblem';
import { Btn, type ButtonVariant, Foot, Sec } from '../../ui/kit';
import { Arriving, ArrivingList } from './bring-parts';
import { AddressFields, ChoiceCard, ConnectSheet, GithubCode, Heading, Waiting, Words } from '../cloud/cloud-parts';

const copy = es.cloud.bring;
const AGAIN_MS = 30_000;

type Step = 'choose' | 'found' | 'bringing';

/** What the screen holds while she brings her space. */
function useHeld() {
  const [step, setStep] = useState<Step>('choose');
  const [typed, setTyped] = useState<Typed>({ address: '', user: '', key: '' });
  const [elsewhere, setElsewhere] = useState(false);
  const [copies, setCopies] = useState<readonly GithubCopy[]>([]);
  const [none, setNone] = useState(false);
  const [found, setFound] = useState<CloudFound | null>(null);
  const [refusal, setRefusal] = useState<CloudRefusal['type'] | null>(null);
  const [cut, setCut] = useState<CloudProgress | null>(null);
  const [done, setDone] = useState(false);
  return { step, setStep, typed, setTyped, elsewhere, setElsewhere, copies, setCopies, none, setNone, found, setFound, refusal, setRefusal, cut, setCut, done, setDone };
}

type Held = ReturnType<typeof useHeld>;

/** Asks the engine once at a time. What she has left is let go of: its answer is not heard and another can be asked. */
function useOnce(held: Held) {
  const { refresh } = useCloud();
  const [busy, setBusy] = useState(false);
  const asking = useRef(false);
  const run = useRef(0);
  const release = () => {
    run.current += 1;
    asking.current = false;
    setBusy(false);
  };
  const ask = async (what: () => Promise<string>, came: (outcome: CloudOutcome) => void) => {
    if (asking.current) return;
    asking.current = true;
    const mine = ++run.current;
    setBusy(true);
    held.setRefusal(null);
    try {
      const outcome = JSON.parse(await what()) as CloudOutcome;
      if (mine === run.current) came(outcome);
    } catch {
      if (mine === run.current) held.setRefusal('failed');
    } finally {
      if (mine === run.current) release();
      await refresh();
    }
  };
  return { busy, ask, release };
}

/** What a download that did not end leaves on the screen. `before` is how far the attempt before it was cut. */
function useCameShort(held: Held, atGithub: boolean, join: ReturnType<typeof useConnect>) {
  return (why: CloudRefusal, before: CloudProgress | null) => {
    if (why.type === 'cut') return held.setCut(why.progress);
    held.setRefusal(why.type);
    // With no network she stays where she was, and a cut download goes on trying.
    if (why.type === 'offline') return held.setCut(before && { ...before }); // A new one, so that it counts its wait again.
    // GitHub takes her key no longer: she gets in again from here.
    if (why.type === 'signIn' && atGithub) return undefined;
    // It holds something of hers already: it is joined to the copy, as connecting does.
    if (why.type === 'folderTaken') void join.connectTo(held.typed, atGithub);
    return held.setStep('choose');
  };
}

/** Looking for the copy at the address, bringing it and stopping. */
function useBringing(held: Held, atGithub: boolean, join: ReturnType<typeof useConnect>) {
  const { space, reload } = useSpace();
  const { name } = useCloud();
  const { busy, ask, release } = useOnce(held);
  const cameShort = useCameShort(held, atGithub, join);
  const { typed } = held;
  const request = () => JSON.stringify({ address: typed.address.trim(), user: typed.user.trim() || null, key: typed.key || null, github: atGithub, device: name, join: false, folder: null });
  const look = () =>
    ask(
      () => space!.findCloudCopy(request()),
      (outcome) => {
        if (outcome.type === 'refused') return held.setRefusal(outcome.why.type);
        if (outcome.type !== 'found') return undefined;
        held.setFound(outcome.found);
        return held.setStep('found');
      },
    );
  const bring = () => {
    const before = held.cut;
    held.setStep('bringing');
    held.setCut(null);
    return ask(
      () => space!.bringCloudSpace(request()),
      (outcome) => {
        if (outcome.type === 'refused') return cameShort(outcome.why, before);
        if (outcome.type !== 'done') return undefined;
        held.setDone(true);
        return reload();
      },
    );
  };
  /** «Parar»: what is here stays, and «Traer mi espacio» goes on from it. */
  const stop = () => {
    release();
    space?.stopBringing();
    held.setCut(null);
    held.setStep('found');
  };
  return { busy, look, bring, stop, release };
}

/** «Volver a entrar», halfway: once she is in, the download goes on. */
function useGettingIn(bring: () => Promise<void>) {
  const { space } = useSpace();
  const { github, refresh } = useCloud();
  const [entering, setEntering] = useState(false);
  const goOn = useRef(bring);
  goOn.current = bring;
  useEffect(() => {
    if (!entering || github.type !== 'signedIn') return;
    setEntering(false);
    void goOn.current();
  }, [entering, github.type]);
  return {
    entering,
    enterAgain: async () => {
      // The code is asked before she is taken as entering: until then she still counts as in.
      await signInToGithub(space, refresh);
      setEntering(true);
    },
    leave: () => setEntering(false),
  };
}

/** A download that was cut goes on by itself. */
function useGoOn(cut: CloudProgress | null, bring: () => Promise<void>) {
  const again = useRef(bring);
  again.current = bring;
  useEffect(() => {
    if (!cut) return undefined;
    const timer = setTimeout(() => void again.current(), AGAIN_MS);
    return () => clearTimeout(timer);
  }, [cut]);
}

/** The copies of the account, once she is in at GitHub. */
function useCopies(held: Held, atGithub: boolean) {
  const { space } = useSpace();
  const { github } = useCloud();
  const { step, setCopies, setNone, setTyped, setFound, setStep, setRefusal } = held;
  useEffect(() => {
    if (!atGithub || step !== 'choose' || github.type !== 'signedIn' || !space) return;
    void space.githubCopies().then((text) => {
      const listed = JSON.parse(text) as GithubCopies;
      if (listed.type === 'refused') return setRefusal(listed.why.type);
      setCopies(listed.copies);
      setNone(listed.copies.length === 0);
      const [first] = listed.copies;
      if (!first) return undefined;
      setTyped({ address: first.address, user: '', key: '' });
      setFound(first.found);
      return setStep('found');
    });
  }, [atGithub, step, github.type, space, setCopies, setNone, setTyped, setFound, setStep, setRefusal]);
}

function useBring() {
  const { space, reading, reload } = useSpace();
  const { status, github, refresh } = useCloud();
  const now = useCloudClock();
  const join = useConnect();
  const held = useHeld();
  const atGithub = github.type !== 'unavailable' && !held.elsewhere;
  const { busy, look, bring, stop, release } = useBringing(held, atGithub, join);
  const gettingIn = useGettingIn(bring);
  const code = useOpenCode();
  useGoOn(held.cut, bring);
  useCopies(held, atGithub);
  const { step, typed, copies, none, found, refusal, cut, done } = held;
  useLaunchStep('bring', () => void bring(), step === 'found');
  const progress = status.state.type === 'catchingUp' && status.state.progress ? status.state.progress : cut;
  const refusedKey = step === 'bringing' && atGithub && refusal === 'signIn';
  const running = step === 'bringing' && !done && !cut && !gettingIn.entering && !refusal;
  const pick = (one: GithubCopy) => {
    held.setTyped({ address: one.address, user: '', key: '' });
    held.setFound(one.found);
  };
  return {
    step, typed, copies, none, found, busy, refusal, cut, done, atGithub, progress, now, join, look, bring, stop, code, refusedKey, running,
    entering: gettingIn.entering,
    enterAgain: () => {
      held.setRefusal(null);
      void gettingIn.enterAgain();
    },
    type: (part: Partial<Typed>) => held.setTyped((was) => ({ ...was, ...part })),
    choose: pick,
    enter: () => {
      reload();
      router.replace('/biblioteca');
    },
    canEnter: step === 'bringing' && (done || (reading?.works.length ?? 0) > 0),
    signIn: (again: boolean) => {
      if (again) held.setStep('choose');
      void signInToGithub(space, refresh);
    },
    elsewhere: () => {
      space?.cancelGithubSignIn();
      held.setElsewhere(true);
      held.setTyped({ address: '', user: '', key: '' });
      held.setRefusal(null);
    },
    back: () => {
      if (step !== 'choose') {
        // What she leaves does not come back by itself.
        release();
        if (gettingIn.entering) space?.cancelGithubSignIn();
        gettingIn.leave();
        held.setCut(null);
        held.setRefusal(null);
        return held.setStep('choose');
      }
      space?.cancelGithubSignIn();
      return router.back();
    },
  };
}

type Bring = ReturnType<typeof useBring>;

/** The code is asked as soon as she is here, so that it is on screen when she presses «Abrir GitHub». */
function AskingCode({ ctl }: { ctl: Bring }) {
  const { github } = useCloud();
  const asked = useRef(false);
  const ask = useRef(ctl.signIn);
  ask.current = ctl.signIn;
  useEffect(() => {
    if (github.type !== 'idle' || asked.current) return;
    asked.current = true;
    ask.current(false);
  }, [github.type]);
  return null;
}

function Choose({ ctl, wide }: { ctl: Bring; wide: boolean }) {
  const { github } = useCloud();
  const p = usePalette();
  if (ctl.atGithub) {
    const login = github.type === 'signedIn' ? github.login : '';
    return (
      <View testID="bring-github">
        <AskingCode ctl={ctl} />
        {ctl.none ? (
          <>
            <Heading>{copy.none}</Heading>
            <Words>{fill(copy.noneWhy, { login })}</Words>
          </>
        ) : null}
        {/* The iPad has no card for the step, so it says which one she is at (iPadEspacioTraerEntrar). */}
        {wide && github.type === 'waiting' ? (
          <Text accessibilityRole="header" style={{ fontSize: 15, lineHeight: 20, fontWeight: '600', color: p.ink }}>
            {es.cloud.github.title}
          </Text>
        ) : null}
        <GithubCode bring code={ctl.code} />
        <Pressable testID="bring-elsewhere" accessibilityRole="button" onPress={ctl.elsewhere} style={{ minHeight: 44, justifyContent: 'center', alignSelf: 'flex-start', marginTop: 8 }}>
          <Text style={{ fontSize: 15, color: p.moss }}>{es.cloud.connectFlow.other}</Text>
        </Pressable>
      </View>
    );
  }
  const refused = refusalWords(ctl.refusal);
  return (
    <View testID="bring-address">
      <AddressFields typed={ctl.typed} onType={ctl.type} />
      {refused ? <Words testID="cloud-refusal">{refused}</Words> : null}
    </View>
  );
}

const nameOfAddress = (address: string) => address.split('/').filter(Boolean).pop() ?? address;
const copyName = (ctl: Bring) => ctl.copies.find((one) => one.address === ctl.typed.address)?.name ?? nameOfAddress(ctl.typed.address);
const holdsWords = (found: CloudFound, now: number) =>
  fill(found.trees === 1 ? copy.holdsOne : copy.holds, {
    count: String(found.trees),
    when: whenWords(found.at, now),
    from: found.device ? fill(es.cloud.existing.from, { device: found.device }) : '',
  });

/** «Has entrado como …» and «Usar otra cuenta», on one line under the card. */
function Account({ ctl }: { ctl: Bring }) {
  const { github } = useCloud();
  const p = usePalette();
  if (!ctl.atGithub || github.type !== 'signedIn') return null;
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', columnGap: 5, marginTop: 4, marginHorizontal: 2 }}>
      <Text style={{ fontSize: 13, color: p.ink3 }}>{fill(es.cloud.github.as, { login: github.login })}</Text>
      <Pressable testID="bring-other-account" accessibilityRole="button" onPress={() => ctl.signIn(true)} style={{ minHeight: 44, justifyContent: 'center' }}>
        <Text style={{ fontSize: 13, color: p.moss }}>{es.cloud.github.otherAccount}</Text>
      </Pressable>
    </View>
  );
}

function Found({ ctl }: { ctl: Bring }) {
  const { found } = ctl;
  if (!found) return null;
  const several = ctl.copies.length > 1;
  return (
    <View testID="bring-found">
      <Sec>{ctl.atGithub ? es.cloud.github.copies : copy.found}</Sec>
      {several ? (
        ctl.copies.map((one) => (
          <ChoiceCard key={one.address} icon="cloud-check" title={one.name} detail={holdsWords(one.found, ctl.now)} chosen={one.address === ctl.typed.address} onPress={() => ctl.choose(one)} testID={`bring-copy-${one.name}`} />
        ))
      ) : (
        <ChoiceCard icon="cloud-check" title={copyName(ctl)} detail={holdsWords(found, ctl.now)} chosen />
      )}
      <Account ctl={ctl} />
    </View>
  );
}

function Cut({ cut }: { cut: CloudProgress }) {
  return (
    <>
      <Sec>{copy.cut}</Sec>
      <Words>{fill(copy.cutWhy, { done: String(cut.done), total: String(cut.total) })}</Words>
    </>
  );
}

/** What the screen says while it comes: the bar and what has arrived, or the cut, the key that is not taken and the code to get in again. */
function Halted({ ctl, wide }: { ctl: Bring; wide: boolean }) {
  if (ctl.entering) return <GithubCode bring code={ctl.code} />;
  if (ctl.refusedKey) {
    return (
      <View testID="bring-refused-key">
        <Sec>{es.cloud.github.signIn}</Sec>
        <Words>{es.cloud.state.signInWhy}</Words>
      </View>
    );
  }
  const refused = refusalWords(ctl.refusal, ctl.atGithub);
  return (
    <>
      {ctl.cut ? <Cut cut={ctl.cut} /> : ctl.progress && !refused ? <Arriving progress={ctl.progress} name={copyName(ctl)} wide={wide} /> : null}
      <ArrivingList lines={arrivingLines(ctl.progress)} wide={wide} />
      {refused ? <Words testID="cloud-refusal">{refused}</Words> : null}
    </>
  );
}

function Bringing({ ctl, wide }: { ctl: Bring; wide: boolean }) {
  return (
    <View testID="bring-progress">
      <Halted ctl={ctl} wide={wide} />
      {/* «El resto sigue llegando» only while it does. */}
      {ctl.canEnter && ctl.running && !wide ? <Foot>{phoneCloud.canEnter}</Foot> : null}
    </View>
  );
}

interface Action {
  readonly label: string;
  readonly onPress: () => void;
  readonly testID: string;
  readonly variant?: ButtonVariant;
  readonly disabled?: boolean;
}

/** «Abrir GitHub» once there is a code; before it, the way to ask for one. */
function signingIn(ctl: Bring, type: string): Action[] {
  const { opened } = ctl.code;
  if (ctl.code.code !== null) return [{ label: opened ? es.cloud.github.openAgain : es.cloud.github.open, onPress: ctl.code.open, testID: 'github-open', variant: opened ? 'secondary' : 'primary' }];
  if (type === 'signedIn') return ctl.none ? [{ label: es.cloud.github.otherAccount, onPress: () => ctl.signIn(true), testID: 'bring-sign-in' }] : [];
  return type === 'idle' ? [{ label: es.cloud.github.open, onPress: () => ctl.signIn(false), testID: 'bring-sign-in' }] : [];
}

/** The way on when the download is not running: in again for a refused key, once more for the rest. */
function goingOn(ctl: Bring, signIn: string): Action[] {
  if (ctl.entering && ctl.code.code !== null) return signingIn(ctl, signIn);
  if (ctl.refusedKey || (ctl.entering && signIn === 'idle')) return [{ label: es.cloud.state.enter, onPress: ctl.enterAgain, testID: 'bring-enter-again', variant: 'secondary' }];
  if (ctl.entering || (!ctl.cut && !refusalWords(ctl.refusal))) return [];
  return [{ label: copy.goOn, onPress: () => void ctl.bring(), testID: 'bring-retry', variant: 'secondary', disabled: ctl.busy }];
}

function arrivingActions(ctl: Bring, signIn: string): Action[] {
  const enter: Action = { label: copy.library, onPress: ctl.enter, testID: 'bring-enter' };
  return [...goingOn(ctl, signIn), ...(ctl.canEnter ? [enter] : [])];
}

/** What she can press at this step, over the way back. */
function actionsOf(ctl: Bring, signIn: string): Action[] {
  if (ctl.step === 'bringing') return arrivingActions(ctl, signIn);
  if (ctl.step === 'found') return [{ label: copy.bring, onPress: () => void ctl.bring(), testID: 'bring-go', disabled: ctl.busy }];
  if (ctl.atGithub) return signingIn(ctl, signIn);
  return [{ label: copy.look, onPress: () => void ctl.look(), testID: 'bring-look', disabled: ctl.busy || !ctl.typed.address.trim() }];
}

/** The way out: «Parar» while the download runs, as on the Mac. */
function leaving(ctl: Bring): Action {
  if (ctl.running) return { label: copy.stop, onPress: ctl.stop, testID: 'bring-stop' };
  return { label: copy.back, onPress: ctl.back, testID: 'bring-back' };
}

/** At the foot on the iPhone, one over another; on the iPad in one line, the way back at the left. */
function Footer({ ctl, wide }: { ctl: Bring; wide: boolean }) {
  const { github } = useCloud();
  const p = usePalette();
  const actions = actionsOf(ctl, github.type);
  const out = leaving(ctl);
  // «Abrir GitHub otra vez» steps back only on the iPad, where «Esperando a GitHub» stands beside it.
  const buttons = actions.map((action) => <Btn key={action.testID} wide={!wide} small={wide} {...action} variant={wide ? action.variant : action.testID === 'github-open' ? 'primary' : action.variant} />);
  const waiting = wide && ctl.atGithub && ctl.step === 'choose' && ctl.code.opened;
  const back = <Btn wide={!wide} small={wide} variant="quiet" label={out.label} onPress={out.onPress} testID={out.testID} />;
  if (!wide) {
    return (
      <View style={{ marginTop: 'auto', paddingTop: 14, gap: 8 }}>
        {buttons}
        {back}
      </View>
    );
  }
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'flex-end', gap: 12, marginTop: 24 }}>
      <View style={{ marginRight: 'auto' }}>{back}</View>
      {ctl.running && ctl.canEnter ? <Text style={{ fontSize: 13, color: p.ink3, flexShrink: 1 }}>{copy.canEnter}</Text> : null}
      {waiting ? <Waiting /> : null}
      {buttons}
    </View>
  );
}

export function BringSpace() {
  const { name } = useCloud();
  const ctl = useBring();
  // The iPhone keeps what she can press at its foot; the iPad's column starts at the height of its board (iPadEspacioTraer).
  const wide = useWindowDimensions().width >= 700;
  return (
    <PhoneScreen testID="bring-space">
      <ScrollView keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ flexGrow: 1, paddingTop: wide ? 106 : 16, paddingHorizontal: 16, paddingBottom: 34, width: '100%', maxWidth: wide ? 652 : 560, alignSelf: 'center' }}>
        {wide ? null : <Emblem />}
        <View style={{ marginHorizontal: -20, marginTop: 14 }}>
          <LargeTitle>{copy.title}</LargeTitle>
        </View>
        <Words>{onDevice(copy.why.replace('a este Mac', `a este ${name}`), name as Device)}</Words>
        <View style={{ marginTop: 14 }}>
          {ctl.step === 'choose' ? <Choose ctl={ctl} wide={wide} /> : null}
          {ctl.step === 'found' ? <Found ctl={ctl} /> : null}
          {ctl.step === 'bringing' ? <Bringing ctl={ctl} wide={wide} /> : null}
        </View>
        <Footer ctl={ctl} wide={wide} />
      </ScrollView>
      <ConnectSheet ctl={ctl.join} />
    </PhoneScreen>
  );
}
