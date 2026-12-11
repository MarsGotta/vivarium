// Plain TypeScript, no framework: what the Versions tab says of a version and of the branch as it is now.
import { agree, es, fill } from '../copy/es';
import type { LevelInfo, VersionInfo } from '../engine/bindings';
import { capitalize } from './phrases';
import { calendarOf, clockOf, daysBefore } from './time';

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
  return daysBefore(version.at, now) === 0 || version.automatic ? `${day}, ${time}` : `${day} · ${es.versions.named}`;
}

/** What the list says under "Ahora": "Hoy, 15:10", from when the branch's file last changed. */
export function nowWhen(modifiedAt: number, now: number): string {
  return `${versionDay(modifiedAt, now)}, ${clockOf(modifiedAt).time}`;
}

/** What the engine puts before the name the author gave a version. */
const NAMED_PREFIX = 'Versión con nombre: ';

/** Use the names of editorial actions and the author's own names, and keep repository messages out of the interface. */
function versionLabel(version: VersionInfo): string {
  if (version.automatic) return es.versions.automatic;
  const subject = version.subject;
  if (subject.startsWith(NAMED_PREFIX) && subject.length > NAMED_PREFIX.length) return subject.slice(NAMED_PREFIX.length);
  const editorial = ['Antes de la migración', 'Cambio hecho fuera de Vivarium', 'Tu texto sin guardar'].includes(subject)
    || /^(Ciclo cerrado: |Propuesta aceptada · )/.test(subject);
  const gitDetails = /\b(?:git|commit|merge branch|[a-f0-9]{40,64})\b|refs\//i.test(subject);
  return editorial && !gitDetails ? subject : capitalize(es.versions.named);
}

/** What the bar says of the version being read: "Automática · hoy, 14:20". */
export function versionName(version: VersionInfo, now: number): string {
  const when = versionWhen(version, now);
  return `${versionLabel(version)} · ${when.charAt(0).toLocaleLowerCase('es')}${when.slice(1)}`;
}

/** The rows of the list, as the canvas draws it: "Ahora" with when the branch's file last changed, then each version that changed it, newest first. */
export function versionRows(versions: readonly VersionInfo[], modifiedAt: number, now: number): VersionRow[] {
  return [
    { id: NOW, primary: es.versions.now, secondary: nowWhen(modifiedAt, now) },
    ...versions.map((version) => ({ id: version.id, primary: versionLabel(version), secondary: versionWhen(version, now) })),
  ];
}

/** The name of the list for a screen reader: "Versiones de la parte", with the kit's word for the kind of branch. */
export function versionsOf(level: LevelInfo): string {
  return fill(agree(es.versions.listLabel, level.gender), { noun: level.noun });
}
