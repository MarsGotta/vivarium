// Connecting a space to its copy, in the steps of Copia.dc.html, as the Mac's store walks them. What she typed stays while the sheet
// is open, and the key only until then.
import type { CloudFound, CloudOutcome, CloudRefusal } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { useCallback, useEffect, useRef, useState } from 'react';
import { AppState, Linking } from 'react-native';

import { useCloud } from './cloud-context';
import { deviceModule } from '../../platform/device';
import { useSpace } from '../../space/space-context';
import { gaveUp } from '../../platform/record';

export type ConnectStep = 'where' | 'github' | 'address' | 'uploading' | 'exists' | 'notEmpty' | 'noAccess';

/** What is missing at GitHub once she is in: Vivarium in her account, or the repository that has the copy's name. */
export function accessWords(taken: string | null): string {
  return taken ? fill(es.cloud.github.takenWhy, { name: taken }) : es.cloud.github.installWhy;
}

export interface Typed {
  readonly address: string;
  readonly user: string;
  readonly key: string;
}

const EMPTY: Typed = { address: '', user: '', key: '' };

/** What a refusal of the engine says; null when it has a step of its own. At GitHub there is no address, user nor key to look over. */
export function refusalWords(why: CloudRefusal['type'] | null, atGithub = false): string | null {
  const words = es.cloud.refusal;
  switch (why) {
    case null:
    case 'cut': return null;
    case 'badAddress': return words.badAddress;
    case 'offline': return words.offline;
    case 'noRoom': return words.noRoom;
    case 'noVersions': return words.noVersions;
    case 'noCopy': return words.noCopy;
    case 'folderTaken': return words.folderTaken;
    case 'tooDeep': return words.tooDeep;
    default: return atGithub ? es.cloud.github.refused : words.noEntry;
  }
}

/** The same where the space is already there, as when connecting it. */
export function connectRefusalWords(why: CloudRefusal['type'] | null, atGithub = false): string | null {
  return why === 'tooDeep' ? es.cloud.refusal.tooDeepSpace : refusalWords(why, atGithub);
}

/** Asks GitHub for a code. Its page is opened by her, with the code copied (`useOpenCode`). */
export async function signInToGithub(space: ReturnType<typeof useSpace>['space'], refresh: () => Promise<void>): Promise<void> {
  if (!space) return;
  try {
    await space.startGithubSignIn();
  } finally {
    await refresh();
  }
}

export async function openGithub(space: ReturnType<typeof useSpace>['space'], page: 'code' | 'access' | 'copy'): Promise<void> {
  const address = space?.githubPage(JSON.stringify(page));
  if (address) await Linking.openURL(address).catch(() => gaveUp('address-open'));
}

/** «Abrir GitHub» where the code is asked: the code goes to the clipboard and its page opens. */
export function useOpenCode() {
  const { space } = useSpace();
  const { github } = useCloud();
  const [copied, setCopied] = useState<string | null>(null);
  // «Copiar», beside the code on the iPad: it copies, and opens nothing.
  const [kept, setKept] = useState<string | null>(null);
  const code = github.type === 'waiting' ? github.code : null;
  return {
    code,
    opened: code !== null && copied === code,
    kept: code !== null && kept === code,
    keep: () => {
      if (code === null) return;
      deviceModule()?.copy(code);
      setKept(code);
    },
    open: () => {
      if (code === null) return;
      deviceModule()?.copy(code);
      setCopied(code);
      void openGithub(space, 'code');
    },
  };
}

type Space = ReturnType<typeof useSpace>['space'];

/** What she typed, the step she is at and what the last answer said. */
function useSteps() {
  const [step, setStep] = useState<ConnectStep | null>(null);
  const [typed, setTyped] = useState<Typed>(EMPTY);
  const [refusal, setRefusal] = useState<CloudRefusal['type'] | null>(null);
  const [found, setFound] = useState<CloudFound | null>(null);
  const [taken, setTaken] = useState<string | null>(null);
  const open = useCallback((to: ConnectStep | null, fill: Typed = EMPTY) => {
    setTyped(fill);
    setRefusal(null);
    setStep(to);
  }, []);
  return { step, setStep, typed, setTyped, refusal, setRefusal, found, setFound, taken, setTaken, open };
}

/** Sends what connecting asks, once at a time, and goes where the answer says. */
function useAsking(steps: ReturnType<typeof useSteps>, at: 'github' | 'other') {
  const { refresh } = useCloud();
  const [busy, setBusy] = useState(false);
  const asking = useRef(false);
  const came = (outcome: CloudOutcome) => {
    if (outcome.type === 'done') return steps.setStep('uploading');
    if (outcome.type !== 'refused') return undefined;
    const { why } = outcome;
    if (why.type === 'alreadyACopy') {
      steps.setFound(why.found);
      return steps.setStep('exists');
    }
    if (why.type === 'noAccess') steps.setTaken(why.taken);
    if (why.type === 'notEmpty' || why.type === 'noAccess') return steps.setStep(why.type);
    steps.setRefusal(why.type);
    return steps.setStep(at === 'github' ? 'github' : 'address');
  };
  const ask = async (what: () => Promise<string>) => {
    if (asking.current) return;
    asking.current = true;
    setBusy(true);
    steps.setRefusal(null);
    try {
      came(JSON.parse(await what()) as CloudOutcome);
    } catch {
      steps.setRefusal('failed');
    } finally {
      asking.current = false;
      setBusy(false);
      await refresh();
    }
  };
  return { busy, ask };
}

/** The two ways of connecting, with what each asks of the engine. */
function ways(space: Space, device: string, ask: (what: () => Promise<string>) => Promise<void>) {
  const create = (join = false, another = false) => ask(() => space!.createGithubCopy(JSON.stringify({ device, join, another })));
  const connect = (typed: Typed, join = false) =>
    ask(() => space!.connectCloud(JSON.stringify({ address: typed.address.trim(), user: typed.user.trim() || null, key: typed.key || null, device, join, folder: null })));
  return { create, connect };
}

/** What goes on by itself: the copy is made once she is in at GitHub, and the sheet goes when the first upload ends. */
function useByItself(steps: ReturnType<typeof useSteps>, create: () => Promise<void>) {
  const { status, github } = useCloud();
  const made = useRef(create);
  made.current = create;
  const { step, refusal, open } = steps;
  useEffect(() => {
    if (step === 'github' && github.type === 'signedIn' && !refusal) void made.current();
  }, [step, github.type, refusal]);
  // Back from the page where Vivarium is given its access.
  useEffect(() => {
    if (step !== 'noAccess') return undefined;
    const subscription = AppState.addEventListener('change', (state) => {
      if (state === 'active') void made.current();
    });
    return () => subscription.remove();
  }, [step]);
  useEffect(() => {
    if (step === 'uploading' && ['upToDate', 'notBrought'].includes(status.state.type)) open(null);
  }, [step, status.state.type, open]);
}

export function useConnect() {
  const { space } = useSpace();
  const { status, github, name, refresh } = useCloud();
  const steps = useSteps();
  const [place, setPlace] = useState<'github' | 'other'>('github');
  const offersGithub = github.type !== 'unavailable';
  const at = offersGithub ? place : 'other';
  const { busy, ask } = useAsking(steps, at);
  const { create, connect } = ways(space, name, ask);
  useByItself(steps, () => create());
  const { step, typed, refusal, found, taken, open } = steps;
  const signIn = () => void signInToGithub(space, refresh);

  return {
    step, typed, busy, refusal, found, taken, place: at, offersGithub,
    type: (part: Partial<Typed>) => steps.setTyped((was) => ({ ...was, ...part })),
    choose: setPlace,
    close: () => {
      if (github.type === 'waiting') space?.cancelGithubSignIn();
      open(null);
    },
    start: () => open('where'),
    back: () => open('where', typed),
    next: () => {
      open(at === 'github' ? 'github' : 'address', typed);
      if (at === 'github' && github.type !== 'signedIn') signIn();
    },
    /** Straight to the way into the copy she had, to get in again. */
    enterAgain: () => {
      if (status.github && offersGithub) {
        open('github');
        return signIn();
      }
      setPlace('other');
      return open('address', { ...EMPTY, address: status.address ?? '', user: status.user ?? '' });
    },
    connect: () => connect(typed),
    create,
    /** A space that already holds something of hers, joined to a copy found: it asks first. */
    connectTo: (to: Typed, atGithub: boolean) => {
      steps.setTyped(to);
      setPlace(atGithub ? 'github' : 'other');
      return atGithub ? create() : connect(to);
    },
    join: () => (at === 'github' ? create(true) : connect(typed, true)),
    another: () => (at === 'github' ? create(false, true) : open('address')),
  };
}

export type Connect = ReturnType<typeof useConnect>;
