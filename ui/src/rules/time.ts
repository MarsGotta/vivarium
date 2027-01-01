// Plain TypeScript, no framework: a moment in the author's own clock.

/** The author's offset from UTC at a moment, in seconds east. */
type Zone = (seconds: number) => number;

const ownZone: Zone = (seconds) => -new Date(seconds * 1000).getTimezoneOffset() * 60;
let zone = ownZone;

/** Reads the time zone from `reader` instead of from JavaScript, which on the phone keeps the zone the app was opened in. */
export function readZoneFrom(reader: Zone | null): void {
  zone = reader ?? ownZone;
}

export function zoneAt(seconds: number): number {
  return zone(seconds);
}

/** A moment whose UTC fields are the ones on the author's clock. */
function onHerClock(seconds: number): Date {
  return new Date((seconds + zone(seconds)) * 1000);
}

/** "14:52" for a moment given in seconds since the Unix epoch, and the hour it falls in (0 to 23). */
export function clockOf(seconds: number): { time: string; hour: number } {
  const moment = onHerClock(seconds);
  const pad = (value: number): string => String(value).padStart(2, '0');
  const hour = moment.getUTCHours();
  return { time: `${hour}:${pad(moment.getUTCMinutes())}`, hour };
}

const MILLISECONDS_IN_A_DAY = 86_400_000;

/** A moment as the author's own calendar says it: the Mac's local time. */
export interface Calendar {
  year: number;
  /** 0 for January. */
  month: number;
  day: number;
  /** 0 for Sunday. */
  weekday: number;
}

export function calendarOf(seconds: number): Calendar {
  const moment = onHerClock(seconds);
  return { year: moment.getUTCFullYear(), month: moment.getUTCMonth(), day: moment.getUTCDate(), weekday: moment.getUTCDay() };
}

/** How many calendar days before the day of `now` the day of `then` falls: 0 for the same day, never below 0. */
export function daysBefore(then: number, now: number): number {
  const midnight = (seconds: number): number => {
    const { year, month, day } = calendarOf(seconds);
    return Date.UTC(year, month, day);
  };
  return Math.max(0, Math.round((midnight(now) - midnight(then)) / MILLISECONDS_IN_A_DAY));
}

/** The day of a moment in the author's own clock, as `YYYY-MM-DD`. */
export function dayOf(moment: Date): string {
  const pad = (value: number): string => String(value).padStart(2, '0');
  return `${moment.getFullYear()}-${pad(moment.getMonth() + 1)}-${pad(moment.getDate())}`;
}
