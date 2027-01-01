// Plain TypeScript, no framework: what the Versions tab says of a version and of the branch as it is now.
import { agree, es, fill } from '../../copy/es';
import type { TypeInfo, VersionInfo } from '../../engine/bindings';
import { capitalize, lowerFirst } from '../phrases';
import { calendarOf, clockOf, daysBefore, zoneAt } from '../time';

/** The row of the branch as it is now; every version has an identifier of its own. */
export const NOW = 'now';

/** One row of the list of versions. */
export interface VersionRow {
  id: string;
  primary: string;
  secondary: string;
}

/** "4 dic", with the year when it is not this one: "4 dic 2025". */
function shortDate(then: number, now: number): string {
  const { year, month, day } = calendarOf(then);
  const date = `${day} ${es.versions.shortMonths[month] ?? ''}`;
  return year === calendarOf(now).year ? date : `${date} ${year}`;
}

/** The day of a version as the list names it: "Hoy", "Ayer", then "4 dic". */
export function versionDay(then: number, now: number): string {
  const before = daysBefore(then, now);
  if (before === 0) return capitalize(es.when.today);
  if (before === 1) return capitalize(es.when.yesterday);
  return shortDate(then, now);
}

/**
 * What the list says under a version, as the canvas draws it: a version of today gives its time,
 * "Hoy, 15:02"; before today, one Vivarium recorded by itself still gives it, "4 dic, 18:30", and one
 * that has a name says so instead, "4 dic · con nombre".
 */
export function versionWhen(version: VersionInfo, now: number): string {
  const day = versionDay(version.at, now);
  const time = clockOf(version.at).time;
  if (!named(version)) return `${day}, ${time}`;
  // A named version says so whatever its day (lienzo Versiones); today it keeps its time too.
  return daysBefore(version.at, now) === 0 ? `${day}, ${time} · ${es.versions.named}` : `${day} · ${es.versions.named}`;
}

/** A version that carries a name: one the author or an editorial step named, not an automatic one nor an accepted proposal. */
function named(version: VersionInfo): boolean {
  return !version.automatic && !version.subject.startsWith(ACCEPTED_PREFIX);
}

/** What the engine puts before the version an accepted proposal makes: it is dated like an automatic one. */
const ACCEPTED_PREFIX = 'Propuesta aceptada · ';

/** What the list says under "Ahora": "Hoy, 15:10", from when the branch's file last changed. */
export function nowWhen(modifiedAt: number, now: number): string {
  return `${versionDay(modifiedAt, now)}, ${clockOf(modifiedAt).time}`;
}

/** What the engine puts before the name the author gave a version. */
const NAMED_PREFIX = 'Versión con nombre: ';

/** How the engine names the version a publication keeps: its day as the disk writes it, numbered from the second of a day. */
const PUBLICATION = /^Publicada el (\d{4})-(\d{2})-(\d{2})( \(\d+\))?$/;

/** A name she reads, with the day of a publication said as the list says days. */
function withDaySaid(name: string, now: number): string {
  const found = PUBLICATION.exec(name);
  if (!found) return name;
  const [, year, month, day, number = ''] = found;
  const noon = Date.UTC(Number(year), Number(month) - 1, Number(day), 12) / 1000;
  const then = noon - zoneAt(noon);
  const said = versionDay(then, now);
  const when = daysBefore(then, now) > 1 ? fill(es.versions.publishedOn, { day: said }) : lowerFirst(said);
  return fill(es.versions.published, { day: when }) + number;
}

/** Use the names of editorial actions and the author's own names, and keep repository messages out of the interface. */
function versionLabel(version: VersionInfo, now: number): string {
  if (version.automatic) return es.versions.automatic;
  const subject = version.subject;
  if (subject.startsWith(NAMED_PREFIX) && subject.length > NAMED_PREFIX.length) return withDaySaid(subject.slice(NAMED_PREFIX.length), now);
  const editorial = ['Antes de la migración', 'Cambio hecho fuera de Vivarium', 'Tu texto sin guardar'].includes(subject)
    || /^(Ciclo cerrado: |Propuesta aceptada · |Antes de traer )/.test(subject)
    || / (traído a Vivarium|vuelve a como estaba)$/.test(subject);
  const gitDetails = /\b(?:git|commit|merge branch|[a-f0-9]{40,64})\b|refs\//i.test(subject);
  return editorial && !gitDetails ? subject : capitalize(es.versions.named);
}

/** What the bar says of the version being read: "Automática · hoy, 14:20". */
export function versionName(version: VersionInfo, now: number): string {
  const when = versionWhen(version, now);
  return `${versionLabel(version, now)} · ${lowerFirst(when)}`;
}

/**
 * The rows of the list, as the canvas draws it: "Ahora", the text as it is, always first, then each version that changed it,
 * newest first. "Ahora" says when the file last changed only while that is newer than every version: a text older than a
 * version below it (a version made of the text as it was, such as a bring-in) is just "Ahora", so no row looks older than
 * the one under it.
 */
export function versionRows(versions: readonly VersionInfo[], modifiedAt: number, now: number): VersionRow[] {
  // The engine lists the versions as the history made them, newest first; their days only say when each was written.
  const newest = Math.max(0, ...versions.map((version) => version.at));
  return [
    { id: NOW, primary: es.versions.now, secondary: modifiedAt >= newest ? nowWhen(modifiedAt, now) : '' },
    ...versions.map((version) => ({ id: version.id, primary: versionLabel(version, now), secondary: versionWhen(version, now) })),
  ];
}

/** The name of the list for a screen reader: "Versiones de la parte", with the kit's word for the kind of branch. */
export function versionsOf(level: TypeInfo): string {
  return fill(agree(es.versions.listLabel, level.gender), { noun: level.noun });
}
