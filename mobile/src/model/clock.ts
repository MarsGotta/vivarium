// The author's clock, as the engine asks for it: seconds since 1970 and her offset from UTC in seconds east. The app reads the
// device's (`readZoneFrom`, once the bridge is there; JavaScript's own until then); a screenshot launch may pin both, so that «hoy»
// is the day a board draws.
import { zoneAt } from '@ui/rules/time';

let pinned: { readonly now: number; readonly zone: number } | null = null;

/** Pins the clock to an ISO 8601 moment with its offset («2026-12-15T09:41:00+01:00»); anything else unpins it. */
export function pinClock(iso: string | null): void {
  const found = iso === null ? null : /^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(?::\d{2})?)(Z|[+-]\d{2}:\d{2})$/.exec(iso);
  if (!found || !found[1] || !found[2]) {
    pinned = null;
    return;
  }
  const zone = found[2] === 'Z' ? 0 : (found[2][0] === '-' ? -1 : 1) * (Number(found[2].slice(1, 3)) * 3600 + Number(found[2].slice(4, 6)) * 60);
  const local = Date.parse(`${found[1].length === 16 ? `${found[1]}:00` : found[1]}Z`) / 1000;
  pinned = Number.isFinite(local) ? { now: local - zone, zone } : null;
}

/** Seconds since 1970 right now. */
export function nowSeconds(): number {
  return pinned?.now ?? Math.floor(Date.now() / 1000);
}

/** The offset of the author's clock from UTC, in seconds east. */
export function zoneSeconds(): number {
  return pinned?.zone ?? zoneAt(nowSeconds());
}

/** The day of her calendar at `seconds`, as `YYYY-MM-DD`. */
export function dayAt(seconds: number, zone: number): string {
  return new Date((seconds + zone) * 1000).toISOString().slice(0, 10);
}

/** Today, as `YYYY-MM-DD`. */
export function today(): string {
  return dayAt(nowSeconds(), zoneSeconds());
}

/** This moment as an ISO 8601 instant with her offset, whose first ten characters are her day («2026-12-12T00:30:00+01:00»). */
export function nowIso(): string {
  const [now, zone] = [nowSeconds(), zoneSeconds()];
  const pad = (value: number): string => String(Math.floor(value)).padStart(2, '0');
  const minutes = Math.abs(zone) / 60;
  return `${new Date((now + zone) * 1000).toISOString().slice(0, 19)}${zone < 0 ? '-' : '+'}${pad(minutes / 60)}:${pad(minutes % 60)}`;
}
