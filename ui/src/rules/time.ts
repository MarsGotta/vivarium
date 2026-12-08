// Plain TypeScript, no framework: a moment in the author's own clock.

/** "14:52" for a moment given in seconds since the Unix epoch, and the hour it falls in (0 to 23). */
export function clockOf(seconds: number): { time: string; hour: number } {
  const moment = new Date(seconds * 1000);
  const pad = (value: number): string => String(value).padStart(2, '0');
  const hour = moment.getHours();
  return { time: `${hour}:${pad(moment.getMinutes())}`, hour };
}
