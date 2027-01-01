// The chronology of a work with no days of its own (LibreCrono): what each root says of the months, read by the engine from the
// moments she wrote by hand. Nothing is computed beyond that reading. The Mac and the phone draw it from here.
import { datesCopy } from '../../copy/dates';
import type { DatePart, PropertyView, RootCatalogue, RootMoments, TemplateView, Understanding } from '../../engine/bindings';

export interface Season {
  readonly property: string;
  /** The place of the property among those drawn: its colour. */
  readonly colour: number;
  /** Months of 1 to 12 of every year; both ends the same for one month. None when it names a year. */
  readonly from: number | null;
  readonly to: number | null;
  /** Its two ends when it names a year. */
  readonly dated: Dating | null;
  /** What she wrote, with a date written in figures said in words. */
  readonly written: string;
  /** Said as «about»: drawn with soft edges. */
  readonly soft: boolean;
}

/** A day, a month or a year of the calendar; years before the era are negative. */
export interface Day {
  readonly year: number;
  readonly month: number | null;
  readonly day: number | null;
}

export interface Dating {
  readonly from: Day;
  readonly to: Day;
  /** A whole century was named. */
  readonly epoch: boolean;
  /** How a year before the era is written. */
  readonly era: string;
}

export interface SeasonRow {
  readonly id: string;
  readonly name: string;
  /** The template of the root's kind. */
  readonly kind: string;
  readonly seasons: readonly Season[];
}

/** A root with no date, and the property that would hold it. */
export interface Undatable {
  readonly id: string;
  readonly name: string;
  readonly kind: string;
  readonly property: string;
}

export interface Seasons {
  /** The properties that are drawn as bars, in the order their colours go. */
  readonly legend: readonly string[];
  /** Roots with a date: over the months, or by a year or a day written under their name. */
  readonly rows: readonly SeasonRow[];
  /** Roots whose moment holds nothing that dates them. */
  readonly undated: readonly Undatable[];
}

export interface SeasonReads {
  readonly catalogue: RootCatalogue;
  readonly templates: readonly TemplateView[];
  readonly properties: (root: string) => readonly PropertyView[];
  readonly understand: (words: string) => Understanding | null;
}

/** What the engine's one reading of the roots' moments says, as `seasonsOf` asks for it. */
export function momentReads(read: RootMoments): Pick<SeasonReads, 'properties' | 'understand'> {
  const own = new Map(read.roots.map((root) => [root.id, root.properties]));
  return { properties: (root) => own.get(root) ?? [], understand: (words) => read.understood[words] ?? null };
}

type Dated = Extract<Understanding, { kind: 'date' }>;

const yearless = (end: DatePart): boolean => end.year === null && end.month !== null;

/** The months a reading covers every year, or none when it names a year. */
const monthsOf = (said: Dated): { from: number | null; to: number | null } =>
  yearless(said.from) && yearless(said.to) ? { from: said.from.month, to: said.to.month } : { from: null, to: null };

const dayOf = (end: DatePart, year: number): Day => ({ year: end.beforeEra ? -year : year, month: end.month, day: end.day });

function datingOf(said: Dated): Dating | null {
  const { from, to } = said;
  if (from.year === null || to.year === null) return null;
  return { from: dayOf(from, from.year), to: dayOf(to, to.year), epoch: said.epoch, era: said.era };
}

const FIGURES = /\b(\d{4})-(0[1-9]|1[0-2])(?:-(0[1-9]|[12]\d|3[01]))?(?![\d-])/g;

/** The words with every date written in figures said as the others are: «3 de noviembre de 2026». */
export function momentWords(written: string): string {
  return written.replace(FIGURES, (_whole, year: string, month: string, day?: string) =>
    (day ? datesCopy.dayMonthYear : datesCopy.monthYear)
      .replace('{day}', String(Number(day)))
      .replace('{month}', datesCopy.months[Number(month) - 1]!)
      .replace('{year}', year));
}

function seasonOf(property: PropertyView, reads: SeasonReads): Omit<Season, 'colour'> | null {
  const written = property.values.at(-1)?.words[0]?.trim();
  if (!written) return null;
  const said = reads.understand(written);
  if (said?.kind !== 'date') return null;
  return { property: property.name, ...monthsOf(said), dated: datingOf(said), written: momentWords(written), soft: said.approximate };
}

/** The property that holds a root's moment: in its file, or else in the template of its kind. */
function momentProperty(typeId: string, own: readonly PropertyView[], templates: readonly TemplateView[]): string | undefined {
  const template = templates.find((one) => one.id === typeId);
  return (own.find((one) => one.holds === 'moment') ?? template?.properties.find((one) => one.holds === 'moment'))?.name;
}

export function seasonsOf(reads: SeasonReads): Seasons {
  const legend: string[] = [];
  const rows: SeasonRow[] = [];
  const undated: Undatable[] = [];
  for (const root of reads.catalogue.roots) {
    const own = reads.properties(root.id);
    const found = own.filter((one) => one.holds === 'moment').flatMap((one) => seasonOf(one, reads) ?? []);
    const seasons = found.map((one) => {
      if ((one.from !== null || one.dated) && !legend.includes(one.property)) legend.push(one.property);
      return { ...one, colour: Math.max(0, legend.indexOf(one.property)) };
    });
    const property = momentProperty(root.typeId, own, reads.templates);
    if (seasons.length) rows.push({ id: root.id, name: root.name, kind: root.typeId, seasons });
    else if (property) undated.push({ id: root.id, name: root.name, kind: root.typeId, property });
  }
  return { legend, rows, undated };
}

/** Whether a month is among those of a season, which may run over the new year. */
export function inMonth(season: Season, month: number): boolean {
  if (season.from === null || season.to === null) return false;
  return season.from <= season.to ? month >= season.from && month <= season.to : month >= season.from || month <= season.to;
}

/** The first letter of each month, over the strip. */
export const INITIALS: readonly string[] = datesCopy.months.map((month) => month.charAt(0).toUpperCase());
