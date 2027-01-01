// The Recorrido on the iPad (`iPadEscaleta`): the Mac's own drawing, the stations across with who tells each chapter, the threads and
// the parts, and below them the parts of the station chosen. A touch explains or edits where it is; only «Abrir» leaves.
import { useState } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';
import type { OutlineStation, OutlineUnit, OutlineView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { cardTitle, groupTip, lineText, markTip, markWord, stationTip } from '@ui/rules/documents/outline-edit';
import { capitalized, columnMeta, lane, shapeOf, stateWord, stopDay, unitFoot, visibleLines } from '@ui/rules/documents/outline-views';

import { toneIndex } from '../docs';
import { outlineCopy } from '../../../copy/outline-copy';
import { addUnitLabel, endOf, gapBefore, stationHeading } from './outline';
import type { Touched } from '../../../ui/touch-detail';
import { usePalette, withAlpha } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Btn, prose, proseItalic } from '../../../ui/kit';
import { H1, Pov, StateDot, toneOf } from '../chrome';
import { FoundLines } from './found';
import { Cap, capText, NarratorChoice, Squares, StopDot, SummaryEditor } from './parts';

const copy = es.outlineViews;
const LABELS = 150;

export interface WideRouteProps {
  readonly view: OutlineView;
  readonly lines: readonly string[] | null;
  readonly station: number;
  readonly editing: string | null;
  readonly changed: ReadonlySet<string>;
  readonly told: boolean;
  readonly onSelect: (station: number) => void;
  readonly onTouch: (touched: Touched | null) => void;
  readonly onToggleLine: (root: string) => void;
  readonly onAddThread: () => void;
  readonly onEdit: (id: string | null) => void;
  readonly onSummary: (unit: string, text: string) => void;
  readonly onNarrator: (unit: string, name: string) => void;
  readonly onAdd: (parent: string, before: string | null) => void;
  readonly onStation: (station: OutlineStation) => void;
  readonly onBoard: () => void;
  readonly onOpen: (unit: OutlineUnit) => void;
}

function rulesText(view: OutlineView): string {
  const rules = view.rules?.rules.map((rule) => [rule.title, rule.body.map((run) => run.text).join('')].filter(Boolean).join('. '));
  return [view.help, ...(rules ?? [])].join('\n\n');
}

function Head({ view, onTouch }: Pick<WideRouteProps, 'view' | 'onTouch'>) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 24, alignItems: 'flex-start' }}>
      <View style={{ flex: 1 }}>
        <H1>{view.name}</H1>
        <Text style={[prose(false), { marginHorizontal: 4, fontSize: 16, lineHeight: 26, color: p.ink2 }]}>
          {view.premise.map((part, at) => (
            <Text key={at} style={part.italic ? proseItalic() : undefined}>
              {part.text}
            </Text>
          ))}
        </Text>
      </View>
      <View style={{ width: 180, paddingTop: 8 }}>
        <Text style={{ fontSize: 12, color: p.ink3 }}>{capitalized(view.states[0] ?? '')}</Text>
        <Text style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{fill(outlineCopy.publishedOf, { n: String(view.published), m: String(view.units), units: view.unitType.plural })}</Text>
        <View style={{ marginTop: 6, height: 4, borderRadius: 2, backgroundColor: p.sunk }}>
          <View style={{ height: 4, borderRadius: 2, width: `${view.units ? Math.round((view.published / view.units) * 100) : 0}%`, backgroundColor: p.moss }} />
        </View>
      </View>
      <Pressable accessibilityRole="button" accessibilityLabel={fill(copy.howTo, { name: view.name })} onPress={() => onTouch({ title: view.name, summary: rulesText(view) })} testID="outline-help" style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}>
        <Icon name="circle-help" size={20} color={p.ink3} />
      </Pressable>
    </View>
  );
}

function Legend({ view, shown, onToggleLine, onAddThread }: Pick<WideRouteProps, 'view' | 'onToggleLine' | 'onAddThread'> & { shown: readonly number[] }) {
  const p = usePalette();
  const chip = { minHeight: 32, paddingHorizontal: 10, borderRadius: 16, flexDirection: 'row', alignItems: 'center', gap: 6 } as const;
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 12, marginBottom: 10 }}>
      <Text accessibilityRole="header" style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{copy.recorrido}</Text>
      {(['published', 'draft', 'toWrite'] as const).map((state) => (
        <View key={state} style={{ flexDirection: 'row', alignItems: 'center', gap: 5 }}>
          <StateDot shape={shapeOf(state)} />
          <Text style={{ fontSize: 12, color: p.ink3 }}>{stateWord(state, view.states)}</Text>
        </View>
      ))}
      <View style={{ flex: 1 }} />
      <View accessibilityLabel={copy.threadsLabel} style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 6 }}>
        <Text style={{ fontSize: 12, color: p.ink3 }}>{copy.threads}</Text>
        {view.lines.map((line, at) => {
          const on = shown.includes(at);
          return (
            <Pressable key={line.root} testID={`line-${at}`} accessibilityRole="switch" accessibilityState={{ checked: on }} accessibilityLabel={line.name} onPress={() => onToggleLine(line.root)} hitSlop={6} style={[chip, { backgroundColor: on ? toneOf(p, toneIndex(line.tone)).bg : p.sunk }]}>
              <View style={{ width: 6, height: 6, borderRadius: 3, backgroundColor: on ? p.hilo[toneIndex(line.tone)] : p.ink4 }} />
              <Text style={{ fontSize: 12, color: on ? p.ink : p.ink3 }}>{line.name}</Text>
            </Pressable>
          );
        })}
        {view.threadType ? (
          <Pressable testID="line-add" accessibilityRole="button" accessibilityLabel={copy.addThread} onPress={onAddThread} hitSlop={6} style={[chip, { backgroundColor: p.sunk }]}>
            <Icon name="plus" size={14} color={p.ink2} />
          </Pressable>
        ) : null}
      </View>
    </View>
  );
}

function Lane({ view, line, onSelect, onTouch }: Pick<WideRouteProps, 'view' | 'onSelect' | 'onTouch'> & { line: number }) {
  const p = usePalette();
  const root = view.lines[line];
  if (!root) return null;
  const tone = p.hilo[toneIndex(root.tone)];
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center' }}>
      <Text numberOfLines={1} style={{ width: LABELS, fontSize: 12, color: p.ink2 }}>{root.name}</Text>
      {lane(view.stations, line).map((cell, at) => {
        const station = view.stations[at] as OutlineStation;
        const mark = cell.mark;
        const size = mark ? (mark.key !== null ? 20 : mark.strength === 2 ? 12 : 8) : 0;
        return (
          <Pressable
            key={station.id}
            disabled={!mark}
            accessibilityLabel={mark ? fill(copy.markLabel, { thread: root.name, station: station.name, word: markWord(mark, view) }) : undefined}
            onPress={() => {
              if (!mark) return;
              onSelect(at);
              const tip = markTip(root, mark, station, view);
              onTouch({ title: tip.title, summary: tip.body ?? undefined, datum: tip.foot ?? undefined });
            }}
            testID={mark ? `mark-${line}-${at}` : undefined}
            style={{ flex: 1, height: 32, alignItems: 'center', justifyContent: 'center' }}
          >
            {cell.left ? <View style={{ position: 'absolute', left: 0, right: '50%', height: 2, backgroundColor: tone }} /> : null}
            {cell.right ? <View style={{ position: 'absolute', left: '50%', right: 0, height: 2, backgroundColor: tone }} /> : null}
            {mark ? (
              <View style={{ width: size, height: size, borderRadius: size / 2, backgroundColor: mark.key !== null ? toneOf(p, toneIndex(root.tone)).bg : tone, alignItems: 'center', justifyContent: 'center' }}>
                {mark.key !== null ? <Icon name="key-round" size={12} color={tone} /> : null}
              </View>
            ) : null}
          </Pressable>
        );
      })}
    </View>
  );
}

function Grid(props: WideRouteProps & { shown: readonly number[] }) {
  const p = usePalette();
  const { view, shown, station: chosen, onSelect, onTouch } = props;
  const label = { width: LABELS, fontSize: 12, color: p.ink3 } as const;
  return (
    <ScrollView horizontal contentContainerStyle={{ flexGrow: 1 }}>
      <View style={{ flexGrow: 1, minWidth: LABELS + view.stations.length * 96, gap: 6 }}>
        <View style={{ flexDirection: 'row' }}>
          <View style={{ width: LABELS }} />
          {view.stations.map((station, at) => (
            <Pressable key={station.id} testID={`stop-${at}`} accessibilityRole="button" accessibilityState={{ selected: chosen === at }} accessibilityLabel={stationHeading(station, view)} onPress={() => onSelect(at)} style={{ flex: 1, alignItems: 'center', gap: 4, paddingVertical: 8, borderRadius: 8, backgroundColor: chosen === at ? p.mossWash : 'transparent' }}>
              <View style={{ position: 'absolute', top: 16, left: at === 0 ? '50%' : 0, right: at === view.stations.length - 1 ? '50%' : 0, height: 2, backgroundColor: station.state === 'published' ? p.moss : p.line2 }} />
              <StopDot number={String(station.number ?? at + 1)} state={station.state} size={18} />
              <Text style={{ fontSize: 10, fontWeight: '600', letterSpacing: 0.4, textTransform: 'uppercase', color: p.moss, opacity: view.here === at ? 1 : 0 }}>{copy.here}</Text>
              <Text numberOfLines={2} style={{ fontSize: 12, lineHeight: 16, textAlign: 'center', color: p.ink }}>{station.name || copy.untitled}</Text>
              <Text style={{ fontSize: 11, color: p.ink3 }}>{stopDay(station.from)}</Text>
            </Pressable>
          ))}
        </View>
        {view.groupType ? (
          <View style={{ flexDirection: 'row', alignItems: 'center' }}>
            <Text style={label}>{`${capitalized(view.groupType.plural)} · ${copy.groupsHint}`}</Text>
            {view.stations.map((station, at) => (
              <View key={station.id} style={{ flex: 1, flexDirection: 'row', flexWrap: 'wrap', gap: 4, justifyContent: 'center' }}>
                {station.groups.map((group, index) => (
                  <Pressable
                    key={group.id}
                    accessibilityRole="button"
                    hitSlop={10}
                    testID={`cap-${at}-${index}`}
                    onPress={() => {
                      onSelect(at);
                      const tip = groupTip(group, index, station, view);
                      onTouch({ title: tip.title, summary: tip.body ?? undefined, datum: tip.foot ?? undefined });
                    }}
                  >
                    <Cap text={capText(group.number, group.narrator)} tone={group.tone} />
                  </Pressable>
                ))}
              </View>
            ))}
          </View>
        ) : null}
        {shown.map((line) => (
          <Lane key={line} view={view} line={line} onSelect={onSelect} onTouch={onTouch} />
        ))}
        <View style={{ flexDirection: 'row', alignItems: 'center' }}>
          <Text style={label}>{capitalized(view.unitType.plural)}</Text>
          {view.stations.map((station, at) => (
            <Pressable key={station.id} testID={`squares-${at}`} accessibilityRole="button" accessibilityLabel={fill(copy.joined, { a: station.heading, b: columnMeta(station, view) })} onPress={() => { onSelect(at); const tip = stationTip(station, at, view); onTouch({ title: tip.title, summary: tip.body ?? undefined, datum: tip.foot ?? undefined }); }} style={{ flex: 1, minHeight: 28, justifyContent: 'center', paddingHorizontal: 4 }}>
              <Squares states={station.units.map((unit) => unit.state)} size={10} />
            </Pressable>
          ))}
        </View>
      </View>
    </ScrollView>
  );
}

function PartCard({ unit, props }: { unit: OutlineUnit; props: WideRouteProps }) {
  const p = usePalette();
  const { view, editing, onEdit } = props;
  const [choosing, setChoosing] = useState(false);
  const said = lineText(unit);
  const open = () => props.onTouch({ title: cardTitle(unit), summary: said, datum: unitFoot(unit, view), onOpen: () => props.onOpen(unit) });
  return (
    <View testID={`part-${unit.id}`} style={{ width: editing === unit.id || choosing ? 260 : 168, minHeight: 150, padding: 10, borderRadius: 10, gap: 6, backgroundColor: props.changed.has(unit.id) ? p.mossTint : p.raised, boxShadow: unit.current || editing === unit.id ? `0 0 0 1.5px ${p.moss}` : `0 0 0 1px ${withAlpha(p.shadowRgb, 0.08)}` }}>
      <Pressable accessibilityRole="button" accessibilityLabel={cardTitle(unit)} onPress={open} testID={`part-title-${unit.id}`} hitSlop={8}>
        <Text accessibilityRole="header" style={{ fontSize: 13, fontWeight: '600', color: p.ink }}>{unit.title}</Text>
      </Pressable>
      {props.told ? (
        <Pressable accessibilityRole="button" accessibilityLabel={fill(copy.narratorLabel, { unit: unit.title })} onPress={() => setChoosing(!choosing)} testID={`pov-${unit.id}`} hitSlop={8} style={{ alignSelf: 'flex-start' }}>
          {unit.narrator ? <Pov name={unit.narrator} tone={toneIndex(unit.tone)} /> : <Text style={{ fontSize: 12, color: p.ink3 }}>{copy.narratorUnknown}</Text>}
        </Pressable>
      ) : null}
      {choosing ? (
        <NarratorChoice
          view={view}
          unit={unit}
          onPick={(name) => {
            setChoosing(false);
            props.onNarrator(unit.id, name);
          }}
        />
      ) : null}
      <View style={{ flex: 1 }}>
        {editing === unit.id ? (
          <SummaryEditor unit={unit} size={13} onSave={(text) => props.onSummary(unit.id, text)} onDone={() => onEdit(null)} />
        ) : (
          <Pressable accessibilityRole="button" accessibilityLabel={fill(copy.editSummary, { unit: unit.title })} onPress={() => onEdit(unit.id)} testID={`summary-${unit.id}`} style={{ flex: 1, minHeight: 44 }}>
            <Text style={[prose(false), { fontSize: 13, lineHeight: 19, color: said ? p.ink2 : p.ink3 }]}>{said || copy.summaryPlaceholder}</Text>
          </Pressable>
        )}
      </View>
      <FoundLines branch={unit.id} size={12} />
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
        <StateDot shape={shapeOf(unit.state)} />
        <Text style={{ fontSize: 11, color: p.ink3 }}>{unitFoot(unit, view)}</Text>
      </View>
    </View>
  );
}

function Plus({ label, onPress, testID }: { label: string; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={label} onPress={onPress} testID={testID} hitSlop={{ left: 14, right: 14 }} style={{ width: 16, alignSelf: 'stretch', alignItems: 'center', justifyContent: 'center' }}>
      <Icon name="plus" size={14} color={p.moss} />
    </Pressable>
  );
}

function Strip(props: WideRouteProps & { current: OutlineStation }) {
  const p = usePalette();
  const { view, current: station } = props;
  return (
    <View testID="strip" style={{ marginTop: 18 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 8, marginBottom: 10 }}>
        <Text accessibilityRole="header" style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{stationHeading(station, view)}</Text>
        <Text style={{ fontSize: 12, color: p.ink3 }}>{[stopDay(station.from), columnMeta(station, view)].filter(Boolean).join(' · ')}</Text>
        <View style={{ flex: 1 }} />
        <Btn small variant="quiet" label={fill(copy.editStation, { noun: view.stationType.noun })} onPress={() => props.onStation(station)} testID="edit-station" />
        <Btn small variant="quiet" label={fill(copy.moveInBoard, { units: view.unitType.plural })} onPress={props.onBoard} testID="move-in-board" />
      </View>
      {station.units.length === 0 ? (
        <View style={{ alignItems: 'flex-start', gap: 8 }}>
          <Text style={[prose(false), { fontSize: 16, color: p.ink2 }]}>{copy.firstUnitQuestion}</Text>
          <Btn small variant="secondary" label={addUnitLabel(view)} onPress={() => props.onAdd(endOf(station), null)} testID="first-unit" />
        </View>
      ) : (
        <ScrollView horizontal keyboardShouldPersistTaps="handled" contentContainerStyle={{ gap: 2, alignItems: 'stretch', padding: 2 }}>
          {station.units.map((unit, at) => {
            const gap = gapBefore(station, at);
            return (
              <View key={unit.id} style={{ flexDirection: 'row', gap: 2 }}>
                {gap ? <Plus label={fill(copy.addHere[view.unitType.gender], { noun: view.unitType.noun })} onPress={() => props.onAdd(gap.parent, gap.before)} testID={`gap-${at}`} /> : at > 0 ? <View style={{ width: 8 }} /> : null}
                <PartCard unit={unit} props={props} />
              </View>
            );
          })}
          <Plus label={addUnitLabel(view)} onPress={() => props.onAdd(endOf(station), null)} testID="gap-end" />
        </ScrollView>
      )}
    </View>
  );
}

export function WideRoute(props: WideRouteProps) {
  const p = usePalette();
  const { view, lines, station } = props;
  const shown = visibleLines(view.lines, lines);
  const current = view.stations[station];
  return (
    <View testID="recorrido" style={{ paddingHorizontal: 32, paddingTop: 22 }}>
      <Head view={view} onTouch={props.onTouch} />
      <View style={{ marginTop: 18, padding: 16, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 1px 3px ${withAlpha(p.shadowRgb, 0.08)}` }}>
        <Legend view={view} shown={shown} onToggleLine={props.onToggleLine} onAddThread={props.onAddThread} />
        <Grid {...props} shown={shown} />
      </View>
      {current ? <Strip {...props} current={current} /> : null}
    </View>
  );
}
