// The plan of a screenshot launch: where to go, which work to be in and, for the pairing journey, the payload to pair with.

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
}

/** Reads a plan from the text of the file; anything that is not a plan is no plan. */
export function parsePlan(text: string): LaunchPlan {
  try {
    const value: unknown = JSON.parse(text);
    if (value === null || typeof value !== 'object') return {};
    const { route, work, scheme, pair, now, sheet } = value as Record<string, unknown>;
    return {
      ...(typeof route === 'string' && route.startsWith('/') ? { route } : {}),
      ...(typeof work === 'string' ? { work } : {}),
      ...(scheme === 'light' || scheme === 'dark' ? { scheme } : {}),
      ...(typeof pair === 'string' ? { pair } : {}),
      ...(typeof now === 'string' ? { now } : {}),
      ...(sheet === true ? { sheet } : {}),
    };
  } catch {
    return {};
  }
}
