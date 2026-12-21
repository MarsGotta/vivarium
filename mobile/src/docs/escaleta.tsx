// P19 Escaleta: the work's route and its board. On the iPhone the route is a vertical line of stops with the episode in progress open, and
// the board goes column by column; on the iPad both are the Mac's own, with the sidebar folded. They read, and «Añadir parte» adds a
// part as the desktop's column does (the bar's «+» on the iPhone, the foot of each column on the iPad). Moving a part on the board is
// not drawn: the hint of dragging is left out. «Hilos que se ven» chooses the lines drawn, and «Cómo leerla» unfolds the outline's
// reading rules, as on the desktop.
import { KiButton } from '@kimen/react-native/ki-button';
import { KiIcon } from '@kimen/react-native/ki-icon';
import { useEffect, useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { docCopy, stationHead, type OutlineModel, type StopModel, type UnitRow } from '../model/docs';
import { addLabel } from '../model/settings';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { prose, proseItalic } from '../ui/kit';
import '../ui/settings-icons';
import { DocHead, Ini, Notes, Pov, Segment, StateDot, Wrap, toneOf, useWide } from './chrome';
import { es, fill } from '@ui/copy/es';
import { cardTone, columnMeta, visibleLines } from '@ui/rules/outline-views';
import type { Block, OutlineUnit, OutlineView } from '@engine/bindings';

const copy = es.outlineViews;

export interface EscaletaProps {
  readonly view: OutlineView;
  readonly model: OutlineModel;
  readonly mode: 'recorrido' | 'tablero';
  readonly notes: readonly Block[];
  readonly onOpenPart: (id: string, label: string) => void;
  readonly onOpenBoard: () => void;
  /** The iPhone's three-way switch sits in the page, under the figures. */
  readonly onMode: (mode: 'recorrido' | 'tablero') => void;
  readonly onText: () => void;
  /** The lines she chose to draw, or null while she has not chosen (the outline's own). */
  readonly lines?: readonly string[] | null;
  /** «Hilos que se ven»: the menu of the lines. */
  readonly onLines?: () => void;
  /** «Añadir parte» in the column of this station. */
  readonly onAdd?: (station: number) => void;
  /** The iPhone's board shows one column at a time: the one in view. */
  readonly onStation?: (station: number) => void;
  /** «Cómo leerla» unfolded from the start. */
  readonly rulesOpen?: boolean;
}

/** `.vm-dotn` and `.de-dot`: a stop numbered, full when published, ringed when it is being written, empty when it is to come. */
function Dot({ stop, size }: { stop: StopModel; size: number }) {
  const p = usePalette();
  const pub = stop.shape === 'pub';
  const bor = stop.shape === 'bor';
  return (
    <View style={{ width: size, height: size, borderRadius: size / 2, borderWidth: 2, borderColor: pub || bor ? p.moss : p.line2, backgroundColor: pub ? p.moss : bor ? p.mossTint : p.paper, alignItems: 'center', justifyContent: 'center', boxShadow: bor ? `0 0 0 4px ${withAlpha(p.mossRgb, 0.16)}` : undefined }}>
      <Text style={{ fontSize: size > 20 ? 12 : 10, fontWeight: '600', color: pub ? p.onAccent : bor ? p.mossInk : p.ink3 }}>{stop.number}</Text>
    </View>
  );
}

function Squares({ squares, size = 8 }: { squares: StopModel['squares']; size?: number }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 2, justifyContent: 'center' }}>
      {squares.map((shape, at) => (
        <View key={at} style={{ width: size, height: size, borderRadius: 2, borderWidth: 1.5, borderColor: shape === 'no' ? p.ink4 : p.ink3, backgroundColor: shape === 'pub' ? p.ink3 : 'transparent', overflow: 'hidden', flexDirection: 'row' }}>
          {shape === 'bor' ? <View style={{ width: '50%', height: '100%', backgroundColor: p.ink3 }} /> : null}
        </View>
      ))}
    </View>
  );
}

function Cap({ text, tone }: { text: string; tone: number }) {
  const p = usePalette();
  const t = toneOf(p, tone);
  return (
    <View style={{ height: 20, paddingHorizontal: 6, borderRadius: 4, justifyContent: 'center', backgroundColor: t.bg }}>
      <Text style={{ fontSize: 11, fontWeight: '500', color: t.ink }}>{text}</Text>
    </View>
  );
}

// ── iPhone: Recorrido ───────────────────────────────────────────────────────────────────────────────────────────────────

function PhoneStop({ stop, eveLabel, last, open, onToggle, onOpenPart }: { stop: StopModel; eveLabel: string; last: boolean; open: boolean; onToggle: () => void; onOpenPart: EscaletaProps['onOpenPart'] }) {
  const p = usePalette();
  return (
    <View testID={`stop-${stop.index}`} style={{ flexDirection: 'row', gap: 10, paddingBottom: 14 }}>
      {last ? null : <View style={{ position: 'absolute', left: 13, top: 24, bottom: -2, width: 2, backgroundColor: stop.shape === 'pub' ? p.moss : p.line2 }} />}
      <Dot stop={stop} size={28} />
      <View style={{ flex: 1 }}>
        <Pressable accessibilityRole="button" accessibilityState={{ expanded: open }} onPress={onToggle} testID={`stop-toggle-${stop.index}`}>
          <View style={{ flexDirection: 'row', alignItems: 'baseline', gap: 8, marginTop: 3 }}>
            <Text style={{ flexShrink: 1, fontSize: 16, lineHeight: 21, fontWeight: '600', color: p.ink }}>{stop.name}</Text>
            <Text style={{ fontSize: 13, color: p.ink3 }}>{stop.day}</Text>
            {stop.here ? <Text style={{ marginLeft: 'auto', fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: p.moss }}>{copy.here}</Text> : null}
          </View>
          <View style={{ flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 6, marginTop: 5 }}>
            {stop.caps.map((cap) => (
              <Cap key={cap.text} text={cap.text} tone={cap.tone} />
            ))}
            {stop.eve ? <Text style={{ fontSize: 12, color: p.ink3 }}>{`${eveLabel} · ${stop.eve}`}</Text> : null}
            <View style={{ flexDirection: 'row', gap: 3 }}>
              {stop.threads.map((on, at) => (
                <View key={at} style={{ width: 7, height: 7, borderRadius: 4, backgroundColor: on ? p.moss : p.ink4 }} />
              ))}
            </View>
            <View style={{ marginLeft: 'auto' }}>
              <Squares squares={stop.squares} />
            </View>
          </View>
        </Pressable>
        {open ? (
          <View testID={`units-${stop.index}`} style={{ marginTop: 8, borderRadius: 12, backgroundColor: p.raised, overflow: 'hidden', boxShadow: `0 0 0 1px ${p.mossLine}, 0 0 0 4px ${p.mossTint}` }}>
            {stop.units.map((unit, at) => (
              <Pressable key={unit.id} accessibilityRole="button" onPress={() => onOpenPart(unit.id, unit.code)} testID={`unit-${unit.id}`} style={{ minHeight: 40, paddingVertical: 8, paddingHorizontal: 12, flexDirection: 'row', alignItems: 'center', gap: 12, backgroundColor: unit.current ? p.mossTint : 'transparent' }}>
                {at > 0 ? <View style={{ position: 'absolute', top: 0, left: 12, right: 0, height: 1, backgroundColor: p.line }} /> : null}
                <Text style={{ flex: 1, fontSize: 15, lineHeight: 20, color: p.ink }}>{unit.code}</Text>
                {unit.narrator ? <Pov name={unit.narrator} tone={unit.tone} /> : null}
                <StateDot shape={unit.shape} />
              </Pressable>
            ))}
          </View>
        ) : null}
      </View>
    </View>
  );
}

function PhoneRecorrido({ model, onOpenPart }: Pick<EscaletaProps, 'model' | 'onOpenPart'>) {
  const [opened, setOpened] = useState<ReadonlySet<number>>(() => new Set(model.hereIndex === null ? [] : [model.hereIndex]));
  const toggle = (index: number) => {
    const next = new Set(opened);
    if (next.has(index)) next.delete(index);
    else next.add(index);
    setOpened(next);
  };
  return (
    <View testID="recorrido" style={{ marginLeft: 6 }}>
      {model.stops.map((stop, at) => (
        <PhoneStop key={stop.id} stop={stop} eveLabel={model.eveLabel} last={at === model.stops.length - 1} open={opened.has(stop.index)} onToggle={() => toggle(stop.index)} onOpenPart={onOpenPart} />
      ))}
    </View>
  );
}

// ── The Tablero ─────────────────────────────────────────────────────────────────────────────────────────────────────────

function cardTitle(unit: OutlineUnit, wide: boolean): string {
  if (wide || unit.eve) return unit.card;
  return `${unit.code}${unit.narrator ? ` · ${unit.narrator}` : ''}`;
}

function Card({ unit, view, colour, visible, wide, onOpenPart }: { unit: OutlineUnit; view: OutlineView; colour: 'pov' | 'line'; visible: readonly number[]; wide: boolean; onOpenPart: EscaletaProps['onOpenPart'] }) {
  const p = usePalette();
  const tone = cardTone(unit, colour, visible, view.lines);
  const edge = tone === null ? p.hilo[0] : (p.hilo[Math.min(Math.max(tone - 1, 0), 3)] ?? p.hilo[0]);
  const none = unit.state === 'toWrite';
  const line = unit.line.map((run) => run.text).join('');
  const shape = unit.state === 'published' ? 'pub' : unit.state === 'draft' ? 'bor' : 'no';
  return (
    <Pressable
      accessibilityRole="button"
      onPress={() => onOpenPart(unit.id, unit.code)}
      testID={`card-${unit.id}`}
      style={{ padding: 10, paddingHorizontal: 12, borderRadius: wide ? 8 : 10, backgroundColor: none ? 'transparent' : p.raised, borderLeftWidth: 3, borderLeftColor: edge, borderWidth: none ? 1.5 : 1, borderStyle: none ? 'dashed' : 'solid', borderColor: unit.current ? p.mossLine : none ? p.line2 : p.line, boxShadow: unit.current ? `0 0 0 3px ${p.mossTint}` : undefined }}
    >
      <View style={{ flexDirection: 'row', alignItems: 'center' }}>
        <Text style={{ flex: 1, fontSize: wide ? 12 : 14, lineHeight: wide ? 16 : 20, fontWeight: '600', color: p.ink }}>{cardTitle(unit, wide)}</Text>
        <StateDot shape={shape} />
      </View>
      {line ? (
        <Text style={[prose(false), { marginTop: wide ? 4 : 3, fontSize: wide ? 13 : 14, lineHeight: wide ? 19 : 20, color: p.ink2 }]}>{line}</Text>
      ) : none ? (
        <Text style={[prose(false), { marginTop: 4, fontSize: wide ? 13 : 14, lineHeight: wide ? 19 : 20, color: p.ink3 }]}>{`${(view.states[2] ?? '').replace(/^./, (c) => c.toLocaleUpperCase('es'))}.`}</Text>
      ) : null}
      {wide && unit.roots.length ? (
        <View style={{ flexDirection: 'row', gap: 4, marginTop: 8 }}>
          {unit.roots.map((root) => (
            <Ini key={root.id} text={root.name.split(/\s+/).slice(0, 2).map((w) => w[0]?.toLocaleUpperCase('es') ?? '').join('')} tone={0} size={20} />
          ))}
        </View>
      ) : null}
    </Pressable>
  );
}

/** `.dt-add`: the foot of a column, 30 points tall, the plus at 14 and the outline's own words at 12. */
function AddPart({ label, onPress, testID }: { label: string; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={label} onPress={onPress} testID={testID} style={({ pressed }) => ({ height: 30, paddingHorizontal: 10, borderRadius: 8, flexDirection: 'row', alignItems: 'center', gap: 6, backgroundColor: pressed ? p.sunk : 'transparent' })}>
      <Icon name="plus" size={14} color={p.ink3} />
      <Text style={{ fontSize: 12, color: p.ink3 }}>{label}</Text>
    </Pressable>
  );
}

function Column({ view, at, colour, visible, hidePublished, wide, onOpenPart, onAdd }: { view: OutlineView; at: number; colour: 'pov' | 'line'; visible: readonly number[]; hidePublished: boolean; wide: boolean; onOpenPart: EscaletaProps['onOpenPart']; onAdd?: (station: number) => void }) {
  const p = usePalette();
  const station = view.stations[at];
  if (!station) return null;
  const shown = station.units.filter((unit) => !(hidePublished && unit.state === 'published'));
  const entries: ({ kind: 'cap'; index: number } | { kind: 'unit'; unit: OutlineUnit })[] = [];
  for (const unit of shown) if (unit.eve) entries.push({ kind: 'unit', unit });
  station.groups.forEach((_group, index) => {
    entries.push({ kind: 'cap', index });
    for (const unit of shown) if (!unit.eve && unit.group === index) entries.push({ kind: 'unit', unit });
  });
  for (const unit of shown) if (!unit.eve && unit.group === null) entries.push({ kind: 'unit', unit });
  const shape = station.state === 'published' ? 'pub' : station.state === 'draft' ? 'bor' : 'no';
  return (
    <View testID={`column-${at}`} style={{ width: wide ? 252 : 300, gap: 8 }}>
      <View style={{ flexDirection: 'row', alignItems: 'baseline', gap: 8, paddingHorizontal: 2 }}>
        {wide ? (
          <View style={{ alignSelf: 'center', width: 18, height: 18, borderRadius: 9, alignItems: 'center', justifyContent: 'center', backgroundColor: shape === 'pub' ? p.moss : shape === 'bor' ? p.mossTint : p.sunk }}>
            <Text style={{ fontSize: 10, fontWeight: '600', color: shape === 'pub' ? p.onAccent : shape === 'bor' ? p.mossInk : p.ink2 }}>{station.number ?? at + 1}</Text>
          </View>
        ) : null}
        <Text style={{ fontSize: wide ? 13 : 15, fontWeight: '600', color: p.ink }}>{wide ? station.name : `${station.number ?? at + 1} · ${station.name}`}</Text>
        <Text style={{ fontSize: wide ? 11 : 13, color: p.ink3 }}>{columnMeta(station, view)}</Text>
      </View>
      {entries.map((entry) => {
        if (entry.kind === 'unit') return <Card key={entry.unit.id} unit={entry.unit} view={view} colour={colour} visible={visible} wide={wide} onOpenPart={onOpenPart} />;
        const group = station.groups[entry.index];
        if (!group || !wide) return null;
        const tone = toneOf(p, Math.min(Math.max((group.tone ?? 1) - 1, 0), 3));
        return (
          <View key={group.id} style={{ paddingTop: 6, paddingHorizontal: 4, flexDirection: 'row' }}>
            {group.narrator ? (
              <View style={{ flexDirection: 'row', alignItems: 'center', gap: 5, height: 20, paddingHorizontal: 8, borderRadius: 10, backgroundColor: tone.bg }}>
                <View style={{ width: 6, height: 6, borderRadius: 3, backgroundColor: tone.ink }} />
                <Text style={{ fontSize: 11, fontWeight: '600', color: tone.ink }}>{`${group.number ?? group.label} · ${group.narrator}`}</Text>
              </View>
            ) : (
              <Text style={{ fontSize: 11, fontWeight: '600', color: p.ink3 }}>{group.label}</Text>
            )}
          </View>
        );
      })}
      {wide && onAdd ? <AddPart label={addLabel(view)} onPress={() => onAdd(at)} testID={`add-part-${at}`} /> : null}
    </View>
  );
}

function PhoneTablero({ view, lines, onOpenPart, onStation }: Pick<EscaletaProps, 'view' | 'lines' | 'onOpenPart' | 'onStation'>) {
  const p = usePalette();
  const visible = visibleLines(view.lines, lines ?? null);
  const { width } = useWindowDimensions();
  const step = 310;
  const first = view.here ?? 0;
  const [page, setPage] = useState(first);
  useEffect(() => {
    onStation?.(page);
  }, [page, onStation]);
  return (
    <View testID="tablero">
      <ScrollView
        horizontal
        showsHorizontalScrollIndicator={false}
        decelerationRate="fast"
        snapToInterval={step}
        contentOffset={{ x: first * step, y: 0 }}
        onScroll={(event) => setPage(Math.min(view.stations.length - 1, Math.max(0, Math.round(event.nativeEvent.contentOffset.x / step))))}
        scrollEventThrottle={32}
        contentContainerStyle={{ gap: 10, paddingHorizontal: 16, paddingRight: Math.max(16, width - 16 - 300) }}
        style={{ marginHorizontal: -16 }}
      >
        {view.stations.map((_station, at) => (
          <Column key={at} view={view} at={at} colour="pov" visible={visible} hidePublished={false} wide={false} onOpenPart={onOpenPart} />
        ))}
      </ScrollView>
      <View style={{ flexDirection: 'row', justifyContent: 'center', gap: 6, marginTop: 10 }}>
        {view.stations.map((_station, at) => (
          <View key={at} style={{ width: 7, height: 7, borderRadius: 4, backgroundColor: at === page ? p.ink2 : p.line2 }} />
        ))}
      </View>
    </View>
  );
}

function WideTablero({ view, lines, onOpenPart, onAdd }: Pick<EscaletaProps, 'view' | 'lines' | 'onOpenPart' | 'onAdd'>) {
  const p = usePalette();
  const [colour, setColour] = useState<'pov' | 'line'>('pov');
  const [hidePublished, setHide] = useState(false);
  const visible = visibleLines(view.lines, lines ?? null);
  return (
    // Down to the bottom edge, over the 32 points the page keeps under a document.
    <View testID="tablero" style={{ backgroundColor: p.panel, flex: 1, marginBottom: -32 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10, paddingTop: 18, paddingBottom: 14, paddingHorizontal: 24, backgroundColor: p.paper, borderBottomWidth: 1, borderBottomColor: p.line }}>
        <Text accessibilityRole="header" style={[prose(), { fontSize: 22, lineHeight: 28, color: p.ink }]}>{view.name}</Text>
        <View style={{ flex: 1 }} />
        <Text style={{ fontSize: 13, color: p.ink3 }}>{copy.colourBy}</Text>
        <View style={{ flexDirection: 'row', padding: 2, borderRadius: 9, backgroundColor: p.sunk }}>
          {([['pov', copy.colourPov], ['line', copy.colourLine]] as const).map(([value, label]) => (
            <Pressable key={value} accessibilityRole="button" accessibilityState={{ selected: colour === value }} onPress={() => setColour(value)} testID={`colour-${value}`} style={{ minHeight: 28, paddingHorizontal: 12, borderRadius: 7, justifyContent: 'center', backgroundColor: colour === value ? p.raised : 'transparent' }}>
              <Text style={{ fontSize: 13, fontWeight: colour === value ? '600' : '500', color: p.ink }}>{label}</Text>
            </Pressable>
          ))}
        </View>
        <Pressable accessibilityRole="button" accessibilityState={{ selected: hidePublished }} onPress={() => setHide(!hidePublished)} testID="hide-published" style={{ minHeight: 28, paddingHorizontal: 12, borderRadius: 14, flexDirection: 'row', alignItems: 'center', gap: 6, backgroundColor: hidePublished ? p.mossTint : p.sunk }}>
          <Icon name="eye-off" size={14} color={p.ink2} />
          <Text style={{ fontSize: 13, fontWeight: '500', color: p.ink2 }}>{fill(copy.hide, { done: (view.states[0] ?? '').replace(/o$/, 'as').replace(/ado$/, 'adas') })}</Text>
        </Pressable>
      </View>
      <ScrollView horizontal contentContainerStyle={{ gap: 12, padding: 16, paddingHorizontal: 24, alignItems: 'flex-start' }}>
        {view.stations.map((_station, at) => (
          <Column key={at} view={view} at={at} colour={colour} visible={visible} hidePublished={hidePublished} wide onOpenPart={onOpenPart} onAdd={onAdd} />
        ))}
      </ScrollView>
    </View>
  );
}

// ── iPad: Recorrido ─────────────────────────────────────────────────────────────────────────────────────────────────────

function WideRecorrido({ view, model, onOpenPart, onOpenBoard, onLines, rulesOpen: unfolded }: Pick<EscaletaProps, 'view' | 'model' | 'onOpenPart' | 'onOpenBoard' | 'onLines' | 'rulesOpen'>) {
  const p = usePalette();
  const [rulesOpen, setRulesOpen] = useState(unfolded ?? false);
  const stops = model.stops;
  const here = model.hereIndex === null ? null : stops[model.hereIndex];
  const hereStation = model.hereIndex === null ? null : view.stations[model.hereIndex];
  const label = (title: string, sub: string) => (
    <View style={{ width: 150, paddingRight: 12 }}>
      <Text style={{ fontSize: 12, lineHeight: 16, fontWeight: '500', color: p.ink }}>{title}</Text>
      <Text style={{ fontSize: 12, lineHeight: 16, color: p.ink3 }}>{sub}</Text>
    </View>
  );
  const cell = (stop: StopModel, children: React.ReactNode) => (
    <View key={stop.id} style={{ flex: 1, minWidth: 0, alignItems: 'center', justifyContent: 'center' }}>
      {children}
    </View>
  );
  return (
    <View testID="recorrido">
      <View style={{ marginTop: 16, paddingVertical: 12, paddingHorizontal: 20, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10, marginBottom: 2 }}>
          <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{copy.recorrido}</Text>
          <View style={{ marginLeft: 'auto', flexDirection: 'row', alignItems: 'center', gap: 16 }}>
            <Text style={{ fontSize: 11, color: p.ink3 }}>{`● ${model.legend.published}`}</Text>
            <Text style={{ fontSize: 11, color: p.ink3 }}>{`◐ ${model.legend.underway}`}</Text>
            <Text style={{ fontSize: 11, color: p.ink3 }}>{`○ ${model.legend.toWrite}`}</Text>
            {view.lines.length ? (
              <KiButton variant="quaternary" size="xs" onClick={onLines} start={<KiIcon name="sliders-horizontal" />} testID="lines-button">
                {fill(copy.linesShown, { n: String(model.lines.length) })}
              </KiButton>
            ) : null}
          </View>
        </View>
        {/* Episodes */}
        <View style={{ flexDirection: 'row', alignItems: 'flex-start' }}>
          <View style={{ paddingTop: 22 }}>{label(view.stationType.plural.replace(/^./, (c) => c.toLocaleUpperCase('es')), view.axisHint)}</View>
          {stops.map((stop, at) => (
            <Pressable key={stop.id} accessibilityRole="button" onPress={() => stop.units[0] && onOpenPart(stop.units.find((u) => u.current)?.id ?? stop.units[0].id, stop.name)} testID={`wide-stop-${stop.index}`} style={{ flex: 1, minWidth: 0, alignItems: 'center', paddingTop: 22, paddingHorizontal: 4, borderRadius: 10, backgroundColor: stop.here ? p.mossWash : 'transparent' }}>
              {stop.here ? <Text style={{ position: 'absolute', top: 4, fontSize: 10, fontWeight: '600', letterSpacing: 0.4, textTransform: 'uppercase', color: p.moss }}>{copy.here}</Text> : null}
              {at > 0 ? <View style={{ position: 'absolute', top: 31, left: 0, right: '50%', height: 2, backgroundColor: stops[at - 1]?.shape === 'pub' ? p.moss : p.line2 }} /> : null}
              {at < stops.length - 1 ? <View style={{ position: 'absolute', top: 31, left: '50%', right: 0, height: 2, backgroundColor: stop.shape === 'pub' ? p.moss : p.line2 }} /> : null}
              <Dot stop={stop} size={18} />
              <Text style={{ marginTop: 8, minHeight: 32, textAlign: 'center', fontSize: 12, lineHeight: 16, fontWeight: '500', color: p.ink }}>{stop.name}</Text>
              <Text style={{ fontSize: 11, color: p.ink3 }}>{stop.day}</Text>
            </Pressable>
          ))}
        </View>
        {/* Groups */}
        {stops.some((stop) => stop.caps.length) ? (
          <View style={{ flexDirection: 'row', alignItems: 'center', borderTopWidth: 1, borderTopColor: p.line, paddingVertical: 6, marginTop: 2 }}>
            {label(view.groupType?.plural.replace(/^./, (c) => c.toLocaleUpperCase('es')) ?? '', copy.groupsHint)}
            {stops.map((stop) =>
              cell(
                stop,
                <View style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'center', gap: 3 }}>
                  {stop.caps.map((cap) => (
                    <Cap key={cap.text} text={cap.text} tone={cap.tone} />
                  ))}
                </View>,
              ),
            )}
          </View>
        ) : null}
        {/* Eves */}
        {stops.some((stop) => stop.eve !== null) && view.eveType ? (
          <View style={{ flexDirection: 'row', alignItems: 'center', paddingBottom: 8 }}>
            {label(view.eveType.label, view.eveHint ?? '')}
            {stops.map((stop) =>
              cell(stop, stop.eve === null ? null : <Text numberOfLines={1} style={{ fontSize: 11, color: p.ink3 }}>{stop.eve}</Text>),
            )}
          </View>
        ) : null}
        {/* Lines */}
        {model.lines.map((line) => {
          return (
            <View key={line.root} style={{ flexDirection: 'row', alignItems: 'center', borderTopWidth: 1, borderTopColor: p.line, paddingVertical: 5 }}>
              {label(line.name, line.kind)}
              {line.marks.map((mark, at) => {
                const left = mark !== null && at > 0 && line.marks[at - 1] !== null;
                const right = mark !== null && line.marks[at + 1] !== undefined && line.marks[at + 1] !== null;
                const key = mark?.key;
                return (
                  <View key={at} style={{ flex: 1, height: 20, alignItems: 'center', justifyContent: 'center' }}>
                    {left ? <View style={{ position: 'absolute', top: 9, left: 0, right: '50%', height: 2, backgroundColor: p.line2 }} /> : null}
                    {right ? <View style={{ position: 'absolute', top: 9, left: '50%', right: 0, height: 2, backgroundColor: p.line2 }} /> : null}
                    {mark ? (
                      key ? (
                        <View accessibilityLabel={fill(copy.keyMoment, { text: key })} style={{ width: 20, height: 20, borderRadius: 10, backgroundColor: p.leaf, alignItems: 'center', justifyContent: 'center' }}>
                          <Icon name="key-round" size={12} color={p.hilo[1]} />
                        </View>
                      ) : (
                        <View style={{ width: mark.strength >= 2 ? 12 : 8, height: mark.strength >= 2 ? 12 : 8, borderRadius: 6, backgroundColor: mark.strength >= 2 ? p.ink2 : p.ink4 }} />
                      )
                    ) : null}
                  </View>
                );
              })}
            </View>
          );
        })}
        {/* Units */}
        <View style={{ flexDirection: 'row', alignItems: 'center', borderTopWidth: 1, borderTopColor: p.line, paddingVertical: 6 }}>
          {label(view.unitType.plural.replace(/^./, (c) => c.toLocaleUpperCase('es')), model.doneLine)}
          {stops.map((stop) => cell(stop, <Squares squares={stop.squares} size={10} />))}
        </View>
      </View>
      {here && hereStation ? (
        <View testID="open-station">
          <View style={{ marginTop: 16, flexDirection: 'row', alignItems: 'baseline', gap: 10 }}>
            <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{stationHead(hereStation, view).heading}</Text>
            <Text style={{ fontSize: 12, color: p.ink3 }}>{stationHead(hereStation, view).meta}</Text>
            <View style={{ marginLeft: 'auto', flexDirection: 'row', gap: 16 }}>
              {model.rules ? (
                <KiButton variant="quaternary" size="xs" onClick={() => setRulesOpen(!rulesOpen)} start={<KiIcon name="book-open" />} testID="rules-button">
                  {model.rules.count}
                </KiButton>
              ) : null}
              <KiButton variant="quaternary" size="xs" onClick={onOpenBoard} start={<KiIcon name="columns-3" />} testID="open-board">
                {copy.openBoard}
              </KiButton>
            </View>
          </View>
          {rulesOpen && view.rules ? <Rules rules={view.rules} /> : null}
          <ScrollView horizontal style={{ marginTop: 10 }} contentContainerStyle={{ gap: 8 }}>
            {hereStation.units.map((unit) => (
              <View key={unit.id} style={{ width: 150 }}>
                <StripCard unit={unit} row={here.units.find((row) => row.id === unit.id)} onOpenPart={onOpenPart} />
              </View>
            ))}
          </ScrollView>
        </View>
      ) : null}
    </View>
  );
}

/** `.de-rules`: the outline's reading rules, numbered, each with its title in bold, as the desktop unfolds them. */
function Rules({ rules }: { rules: NonNullable<OutlineView['rules']> }) {
  const p = usePalette();
  return (
    <View accessibilityLabel={copy.rulesLabel} testID="rules" style={{ marginTop: 10, gap: 6, padding: 14, borderRadius: 10, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      {rules.rules.map((rule, at) => (
        <View key={rule.blockId} style={{ flexDirection: 'row', gap: 8 }}>
          <Text style={{ width: 18, fontSize: 13, lineHeight: 20, color: p.ink3 }}>{`${at + 1}.`}</Text>
          <Text style={{ flex: 1, fontSize: 13, lineHeight: 20, color: p.ink2 }}>
            {rule.title ? <Text style={{ fontWeight: '600', color: p.ink }}>{`${rule.title}. `}</Text> : null}
            {rule.body.map((run) => run.text).join('')}
          </Text>
        </View>
      ))}
    </View>
  );
}

function StripCard({ unit, row, onOpenPart }: { unit: OutlineUnit; row: UnitRow | undefined; onOpenPart: EscaletaProps['onOpenPart'] }) {
  const p = usePalette();
  const none = unit.state === 'toWrite';
  return (
    <Pressable accessibilityRole="button" onPress={() => onOpenPart(unit.id, unit.code)} style={{ minHeight: 118, gap: 8, padding: 12, borderRadius: 10, backgroundColor: none ? 'transparent' : p.raised, borderWidth: 1, borderStyle: none ? 'dashed' : 'solid', borderColor: unit.current ? p.mossLine : p.line, boxShadow: unit.current ? `0 0 0 3px ${p.mossTint}` : undefined }}>
      <Text style={{ fontSize: 13, lineHeight: 18, fontWeight: '600', color: p.ink }}>{unit.eve ? unit.card : unit.card.startsWith('Parte') ? `${unit.code}` : unit.card}</Text>
      {unit.narrator ? (
        <View style={{ flexDirection: 'row' }}>
          <Pov name={unit.narrator} tone={Math.min(Math.max((unit.tone ?? 1) - 1, 0), 3)} />
        </View>
      ) : null}
      <Text style={[prose(false), { flex: 1, fontSize: 13, lineHeight: 19, color: p.ink2 }]}>{unit.line.map((run) => run.text).join('')}</Text>
      <Text style={{ fontSize: 11, color: p.ink3 }}>{row?.foot ?? ''}</Text>
    </Pressable>
  );
}

// ── The page ────────────────────────────────────────────────────────────────────────────────────────────────────────────

export function Escaleta({ view, model, mode, notes, onOpenPart, onOpenBoard, onMode, onText, lines, onLines, onAdd, onStation, rulesOpen }: EscaletaProps) {
  const p = usePalette();
  const wide = useWide();
  if (!wide) {
    return (
      <View testID="escaleta">
        <DocHead icon="list-ordered">{es.documentPage.eyebrow.outline.replace('Ramas · {name}', `La obra · ${model.name}`)}</DocHead>
        <View style={{ flexDirection: 'row', gap: 18, marginHorizontal: 4, marginBottom: 14 }}>
          {[...model.stats.slice(0, model.stats.length - 1), model.publishedStat].map((stat) => (
            <View key={stat.label}>
              <Text style={[prose(), { fontSize: 22, lineHeight: 26, color: p.ink }]}>{stat.n}</Text>
              <Text style={{ fontSize: 13, color: p.ink3 }}>{stat.label}</Text>
            </View>
          ))}
        </View>
        <View style={{ marginBottom: 14 }}>
          <Segment
            options={[
              { value: 'recorrido', label: docCopy.recorrido },
              { value: 'tablero', label: docCopy.tablero },
              { value: 'text', label: docCopy.text },
            ]}
            value={mode}
            onChange={(value) => (value === 'text' ? onText() : onMode(value))}
            label={docCopy.view}
            testID="phone-switch"
          />
        </View>
        {mode === 'recorrido' ? <PhoneRecorrido model={model} onOpenPart={onOpenPart} /> : <PhoneTablero view={view} lines={lines} onOpenPart={onOpenPart} onStation={onStation} />}
        <Notes notes={notes} />
      </View>
    );
  }
  if (mode === 'tablero') return <WideTablero view={view} lines={lines} onOpenPart={onOpenPart} onAdd={onAdd} />;
  return (
    <Wrap max={1180}>
      <View style={{ flexDirection: 'row', alignItems: 'flex-end', gap: 32 }}>
        <View style={{ flex: 1 }}>
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
            <Icon name="list-ordered" size={14} color={p.moss} />
            <Text style={{ fontSize: 13, color: p.ink3 }}>{fill(copy.eyebrow, { name: model.name })}</Text>
          </View>
          <Text accessibilityRole="header" style={[prose(), { marginTop: 2, fontSize: 32, lineHeight: 40, color: p.ink }]}>{model.name}</Text>
          {model.premise.length ? (
            <Text style={[prose(false), { marginTop: 4, fontSize: 16, lineHeight: 26, color: p.ink2, maxWidth: 680 }]}>
              {model.premise.map((segment, at) => (
                <Text key={at} style={{ ...(segment.italic ? proseItalic(false) : {}), textDecorationLine: segment.root ? 'underline' : 'none', textDecorationStyle: 'dotted', textDecorationColor: p.moss }}>
                  {segment.text}
                </Text>
              ))}
            </Text>
          ) : null}
        </View>
        <View style={{ flexDirection: 'row', gap: 24, alignItems: 'flex-end' }}>
          {model.stats.map((stat) => (
            <View key={stat.label}>
              <Text style={[prose(), { fontSize: 26, lineHeight: 30, color: p.ink }]}>{stat.n}</Text>
              <Text style={{ fontSize: 12, color: p.ink3 }}>{stat.label}</Text>
            </View>
          ))}
          <View style={{ width: 190 }}>
            <View style={{ flexDirection: 'row', justifyContent: 'space-between' }}>
              <Text style={{ fontSize: 12, color: p.ink3 }}>{es.badge.published.masculine}</Text>
              <Text style={{ fontSize: 12, color: p.ink3 }}>{fill(copy.ofTotal, { n: String(view.published), m: String(view.units) })}</Text>
            </View>
            <View style={{ height: 6, marginTop: 6, borderRadius: 3, backgroundColor: p.sunk }}>
              <View style={{ width: `${view.units ? Math.round((view.published / view.units) * 100) : 0}%`, height: 6, borderRadius: 3, backgroundColor: p.moss }} />
            </View>
            <Text style={{ marginTop: 6, fontSize: 12, color: p.ink3 }}>{model.range}</Text>
          </View>
        </View>
      </View>
      <WideRecorrido view={view} model={model} onOpenPart={onOpenPart} onOpenBoard={onOpenBoard} onLines={onLines} rulesOpen={rulesOpen} />
      <Notes notes={notes} />
    </Wrap>
  );
}

