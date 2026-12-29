// The plan of a screenshot launch: where to go, which work to be in and, for the pairing journey, the payload to pair with.
import type { NoteStep } from './notes';
import type { SearchSteps } from './search';

export interface LaunchPlan {
  readonly route?: string;
  readonly work?: string;
  /** The look the app takes for the run, whatever the system uses: it touches this app only. */
  readonly scheme?: 'light' | 'dark';
  /** The text a QR code would hold, handed to the same pairing code the camera feeds. */
  readonly pair?: string;
  /** The moment the author's clock reads, as ISO 8601 with its offset: «hoy» is the day of a board. */
  readonly now?: string;
  /** Opens the sheet where she chooses between two versions, once the route is shown. */
  readonly sheet?: boolean;
  /** Notes to write and cards to decide on, in order, before the launch's sync. */
  readonly notes?: readonly NoteStep[];
  /** What she does on the search's page, once the route is shown. */
  readonly search?: SearchSteps;
  /** Settles the first note that waits on the sheet, as its button does. */
  readonly choose?: 'mine' | 'mac';
  /** What she does on the page that is shown, in order (`e2e/steps.ts`). */
  readonly steps?: readonly string[];
  /** The conversations the Mac answers with, for the pictures of the chat: there is no Mac in them. */
  readonly talks?: readonly unknown[];
  /** What the copy answers, by the name of the engine's method, as the JSON it would send. */
  readonly cloud?: Readonly<Record<string, string>>;
  /** Stands a made-up device where the microphone is, in this state. */
  readonly record?: 'live' | 'denied' | 'unwritten' | 'kept';
  /** Shows the Welcome over the page. */
  readonly welcome?: boolean;
  /** Two files of the work the real module of the device is asked about, in `device.json`. */
  readonly probe?: { readonly pdf: string; readonly sound: string };
}

const RECORDS = ['live', 'denied', 'unwritten', 'kept'];

/** What the plan asks of the states a hand cannot bring a simulator to. */
function states({ cloud, record, welcome, probe }: Record<string, unknown>): LaunchPlan {
  return {
    ...(cloud !== null && typeof cloud === 'object' ? { cloud: cloud as Record<string, string> } : {}),
    ...(RECORDS.includes(record as string) ? { record: record as LaunchPlan['record'] } : {}),
    ...(welcome === true ? { welcome } : {}),
    ...(probe !== null && typeof probe === 'object' ? { probe: probe as LaunchPlan['probe'] } : {}),
  };
}

const isStep = (value: unknown): value is NoteStep => {
  const step = value as Record<string, unknown> | null;
  return (
    !!step &&
    typeof step.work === 'string' &&
    typeof step.part === 'string' &&
    typeof step.id === 'string' &&
    (step.kind === 'note' || step.kind === 'resolve' || step.kind === 'reject')
  );
};

/** Reads a plan from the text of the file; anything that is not a plan is no plan. */
export function parsePlan(text: string): LaunchPlan {
  try {
    const value: unknown = JSON.parse(text);
    if (value === null || typeof value !== 'object') return {};
    const { route, work, scheme, pair, now, sheet, notes, choose, search, steps, talks } = value as Record<string, unknown>;
    return {
      ...(typeof route === 'string' && route.startsWith('/') ? { route } : {}),
      ...(typeof work === 'string' ? { work } : {}),
      ...(scheme === 'light' || scheme === 'dark' ? { scheme } : {}),
      ...(typeof pair === 'string' ? { pair } : {}),
      ...(typeof now === 'string' ? { now } : {}),
      ...(sheet === true ? { sheet } : {}),
      ...(Array.isArray(notes) && notes.every(isStep) ? { notes } : {}),
      ...(choose === 'mine' || choose === 'mac' ? { choose } : {}),
      ...(search !== null && typeof search === 'object' ? { search: search as SearchSteps } : {}),
      ...(Array.isArray(steps) && steps.every((step) => typeof step === 'string') ? { steps } : {}),
      ...(Array.isArray(talks) ? { talks } : {}),
      ...states(value as Record<string, unknown>),
    };
  } catch {
    return {};
  }
}
