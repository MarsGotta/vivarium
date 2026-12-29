// LibreCrono on the phone and the tablet (iPhoneLibreCrono, iPadLibreCrono): the axis the dates ask for with what each root
// says on it, by date or by where each is first named, what this month opens or closes, and the roots still with no date.
import { router } from 'expo-router';
import { Pressable, Text, View, useWindowDimensions } from 'react-native';

import { es, fill } from '@ui/copy/es';
import { monthsCopy } from '@ui/copy/months';

import { useSpace } from '../lib/space-context';
import { useReads } from '../lib/use-roots';
import { useEngine } from '../lib/use-fresh';
import { today } from '../model/clock';
import { dating as copy } from '../model/copy';
import { attempt, readCatalogue, readMentions, type RootsReads } from '../model/roots-reads';
import { byFirstNamed, firstPlace, turnsIn } from '@ui/rules/months-view';
import { axisOf, barsOn, scalesOf, type Axis, type Bar } from '@ui/rules/season-axis';
import { INITIALS, seasonsOf, type SeasonRow, type Seasons } from '@ui/rules/seasons';
import { readMoment, readProperties, readTemplates, type PagesSpace } from '../root/bridge';
import { usePalette } from '../theme/palette';
import { Group, Row, Sec } from '../ui/kit';
import { Seg } from '../ui/roots-kit';

/** `.lm-c`: the column of the name and the gap before the strip. */
const NAME_WIDTH = 84;
const NAME_GAP = 8;
const BAR_HEIGHT = 18;
/** How many marks an axis of years or days has room for on the narrowest screen. */
const TICKS = 5;
/** From this text size on, a name goes over its strip: beside it, a word would break in the middle. */
const STACKED = 1.6;

/** How a property is drawn, by its place among those drawn: the first outlined, the second filled soft, the rest in their thread. */
function inkOf(p: ReturnType<typeof usePalette>, at: number): { readonly fill: string; readonly edge: string } {
  if (at === 0) return { fill: 'transparent', edge: p.moss };
  const colour = at === 1 ? p.mossTint : p.hilo[at % p.hilo.length]!;
  return { fill: colour, edge: colour };
}

export function useSeasons(work: string, wanted: boolean): Seasons | null {
  const { space } = useSpace();
  return useEngine(() => {
    if (!space || !work || !wanted) return null;
    const pages = space as unknown as PagesSpace;
    const reads = space as unknown as RootsReads;
    return attempt(() =>
      seasonsOf({
        catalogue: readCatalogue(reads, work),
        templates: readTemplates(pages, work),
        properties: (root) => attempt(() => readProperties(pages, work, root))?.properties ?? [],
        understand: (words) => attempt(() => readMoment(pages, work, words)),
      }),
    );
  }, [space, work, wanted]);
}

const openRoot = (work: string, root: string, property?: string) => router.push({ pathname: '/raiz', params: { work, root, ...(property ? { property } : {}) } });

/** One root's dates: a bar for each property that fits on the axis, faded when it was said as «about». */
function Strip({ row, axis, work }: { row: SeasonRow; axis: Axis; work: string }) {
  const p = usePalette();
  const stacked = useWindowDimensions().fontScale > STACKED;
  const bars = barsOn(axis, row.seasons);
  const lanes = Math.max(0, ...bars.map((bar) => bar.lane));
  const said = row.seasons.map((season) => `${season.property}: ${season.written}`).join(' · ');
  return (
    <Pressable
      testID={`season-${row.name}`}
      accessibilityRole="button"
      accessibilityLabel={`${row.name}, ${said}`}
      onPress={() => openRoot(work, row.id)}
      style={{ flexDirection: stacked ? 'column' : 'row', alignItems: stacked ? 'stretch' : 'center', gap: NAME_GAP, minHeight: 52, paddingHorizontal: 14, paddingVertical: stacked ? 10 : 4, borderTopWidth: 1, borderTopColor: p.line }}
    >
      <Text style={{ width: stacked ? undefined : NAME_WIDTH, fontSize: 16, fontWeight: '500', color: p.ink }}>{row.name}</Text>
      {lanes ? (
        <View style={{ flex: stacked ? undefined : 1, height: lanes * (BAR_HEIGHT + 3) - 3 }}>
          {bars.map((bar, at) => (
            <Stretch key={at} bar={bar} />
          ))}
        </View>
      ) : (
        <Text style={{ flex: stacked ? undefined : 1, fontSize: 13, color: p.ink2 }}>{said}</Text>
      )}
    </Pressable>
  );
}

function Stretch({ bar }: { bar: Bar }) {
  const ink = inkOf(usePalette(), bar.ink);
  return (
    <View
      style={{
        position: 'absolute',
        top: (bar.lane - 1) * (BAR_HEIGHT + 3),
        left: `${bar.left * 100}%`,
        width: `${bar.width * 100}%`,
        minWidth: 6,
        height: BAR_HEIGHT,
        borderRadius: 6,
        borderWidth: 1.5,
        backgroundColor: ink.fill,
        borderColor: ink.edge,
        opacity: bar.season.soft ? 0.45 : 1,
      }}
    />
  );
}

/** The marks of the axis: the initials of the months, or the days, years and centuries of the dates. */
function Heads({ axis }: { axis: Axis }) {
  const p = usePalette();
  const stacked = useWindowDimensions().fontScale > STACKED;
  return (
    <View testID="season-ticks" style={{ flexDirection: 'row', alignItems: 'center', minHeight: 32, paddingLeft: 14 + (stacked ? 0 : NAME_WIDTH + NAME_GAP), paddingRight: 14 }}>
      {axis.ticks.map((tick, at) => (
        <Text key={at} numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ flex: 1, textAlign: 'center', fontSize: 11, fontWeight: tick.now ? '600' : '400', color: tick.now ? p.mossInk : p.ink3 }}>
          {axis.scale === 'anyYear' ? INITIALS[at] : tick.label}
        </Text>
      ))}
    </View>
  );
}

/** The properties drawn on this axis, each with its colour. */
function Legend({ names, drawn }: { names: readonly string[]; drawn: readonly number[] }) {
  const p = usePalette();
  if (!drawn.length) return null;
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 16, marginTop: 6, marginHorizontal: 16 }}>
      {drawn.map((place, at) => (
        <View key={place} style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          <View style={{ width: 18, height: 11, borderRadius: 4, borderWidth: 1.5, backgroundColor: inkOf(p, at).fill, borderColor: inkOf(p, at).edge }} />
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{names[place]}</Text>
        </View>
      ))}
    </View>
  );
}

/** The rows as they are, or by where each root is first named in the texts, as the Mac orders them. */
function useOrdered(rows: readonly SeasonRow[], work: string, byReading: boolean): readonly SeasonRow[] {
  const reads = useReads();
  const { reading } = useSpace();
  const nodes = reading?.views[work]?.nodes;
  const places = useEngine(() => {
    if (!byReading || !reads) return null;
    const tree = (nodes ?? []).map((node) => node.id);
    return new Map(rows.flatMap((row) => {
      const place = firstPlace(attempt(() => readMentions(reads, work, row.id))?.rows ?? [], tree);
      return place === null ? [] : [[row.id, place] as const];
    }));
  }, [reads, work, byReading, nodes, rows.length]);
  return places ? byFirstNamed(rows, places) : rows;
}

const TURNS = { first: monthsCopy.rowFirst, last: monthsCopy.rowLast, only: monthsCopy.rowOnly } as const;

/** «Este mes», only when the month opens or closes something. */
function ThisMonth({ rows, month, work }: { rows: readonly SeasonRow[]; month: number; work: string }) {
  const turns = turnsIn(rows, month);
  if (!turns.length) return null;
  return (
    <>
      <Sec>{copy.thisMonth}</Sec>
      <Group testID="this-month">
        {turns.map((turn) => (
          <Row key={`${turn.id}-${turn.property}`} title={turn.name} detail={fill(TURNS[turn.turn], { property: turn.property })} chevron="right" onPress={() => openRoot(work, turn.id)} />
        ))}
      </Group>
    </>
  );
}

/** «Sin fecha»: each opens its root on the property that would hold the date. */
function Undated({ roots, work }: { roots: Seasons['undated']; work: string }) {
  if (!roots.length) return null;
  return (
    <>
      <Sec>{copy.undated}</Sec>
      <Group testID="undated">
        {roots.map((root) => (
          <Row key={root.id} title={root.name} meta={copy.putDate} chevron="right" onPress={() => openRoot(work, root.id, root.property)} testID={`date-${root.name}`} />
        ))}
      </Group>
    </>
  );
}

interface BodyProps {
  readonly seasons: Seasons;
  readonly work: string;
  readonly byReading: boolean;
  readonly onByReading: (byReading: boolean) => void;
}

export function SeasonsBody({ seasons, work, byReading, onByReading }: BodyProps) {
  const p = usePalette();
  const [year = 0, month = 1, day = 1] = today().split('-').map(Number);
  const axis = axisOf(seasons.rows, scalesOf(seasons.rows).opens, { year, month, day }, TICKS);
  const rows = useOrdered(seasons.rows, work, byReading);
  return (
    <View testID="chronology-body">
      <View testID="seasons">
        <Text style={{ marginHorizontal: 4, marginBottom: 10, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{monthsCopy.lead}</Text>
        <Seg
          options={[
            { id: 'date' as const, label: monthsCopy.byDate },
            { id: 'reading' as const, label: monthsCopy.byReading },
          ]}
          value={byReading ? 'reading' : 'date'}
          onChange={(value) => onByReading(value === 'reading')}
          label={es.timeline.order}
          testID="seasons-order"
        />
        <View style={{ borderRadius: 12, overflow: 'hidden', backgroundColor: p.raised, marginTop: 10 }}>
          <Heads axis={axis} />
          {rows.map((row) => (
            <Strip key={row.id} row={row} axis={axis} work={work} />
          ))}
        </View>
        <Legend names={seasons.legend} drawn={axis.drawn} />
        <ThisMonth rows={seasons.rows} month={month} work={work} />
        <Undated roots={seasons.undated} work={work} />
      </View>
    </View>
  );
}
