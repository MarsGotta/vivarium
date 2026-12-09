// Plain TypeScript, no framework: a moment in the author's own clock.

/** "14:52" for a moment given in seconds since the Unix epoch, and the hour it falls in (0 to 23). */
export function clockOf(seconds: number): { time: string; hour: number } {
  const moment = new Date(seconds * 1000);
  const pad = (value: number): string => String(value).padStart(2, '0');
  const hour = moment.getHours();
  return { time: `${hour}:${pad(moment.getMinutes())}`, hour };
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
  const moment = new Date(seconds * 1000);
  return { year: moment.getFullYear(), month: moment.getMonth(), day: moment.getDate(), weekday: moment.getDay() };
}

/** How many calendar days before the day of `now` the day of `then` falls: 0 for the same day, never below 0. */
export function daysBefore(then: number, now: number): number {
  const midnight = (seconds: number): number => {
    const { year, month, day } = calendarOf(seconds);
    return Date.UTC(year, month, day);
  };
  return Math.max(0, Math.round((midnight(now) - midnight(then)) / MILLISECONDS_IN_A_DAY));
}
