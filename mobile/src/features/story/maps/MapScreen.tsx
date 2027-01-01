// P12 Mapa: the roots of the work and the lines between them, drawn with SVG and moved by touch (one finger pans, two pinch). It
// draws what the desktop's layout rules choose; the detail of what is touched rises in a sheet on the iPhone and sits in a panel on
// the iPad. Nothing here changes a file: lines are only read.
import { router, useLocalSearchParams } from 'expo-router';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { PanResponder, Pressable, ScrollView, Text, View, useWindowDimensions, type GestureResponderEvent, type LayoutChangeEvent } from 'react-native';
import Svg, { Circle, G, Path, Rect, Text as SvgText } from 'react-native-svg';

import type { MapEdgeDetail, MapView, RelationScenes } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';

import { openPart, openRoot, useRequest } from '../../../space/routes';
import { useEngine } from '../../../space/use-fresh';
import { useReads } from '../../../space/use-reads';
import { useSpace } from '../../../space/space-context';
import { roots as copy, tabs } from '../../../copy/copy';
import { PANEL, shellFor } from '../../../platform/layout';
import {
  edgeSummary,
  firstCentre,
  fitCamera,
  phoneMap,
  typeChoices,
  zoomAt,
  type DrawnEdge,
  type DrawnNode,
  type MapMode,
  type MoreMark,
  type PhoneMap,
} from './map';
import { attempt, readEdge, readMap, readTogether, type RootsReads } from '../../../space/roots-reads';
import { WideBar } from '../../../shell/bar';
import { NavBar, PhoneScreen } from '../../../ui/phone';
import { usePanelPlacement } from '../../../ui/side';
import { LowSheet } from '../../../ui/touch-detail';
import { Detail } from '../../../ui/wide';
import { usePalette, withAlpha, type Palette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Btn, Group, IconButton, Row, Sec } from '../../../ui/kit';
import { BarTitle, Ini, Seg, tone } from '../../../ui/roots-kit';
import { AppModal } from '../../../ui/modal';
import { useInsets } from '../../../ui/insets';

type Camera = { x: number; y: number; scale: number };
type Selection = { kind: 'edge'; key: string } | { kind: 'node'; id: string } | { kind: 'more'; ring: MoreMark['ring'] } | null;

/** One finger pans, two pinch; a touch that does not move is left to the node or the line under it. */
function useCamera(initial: Camera | null) {
  const [camera, setCamera] = useState<Camera>(initial ?? { x: 0, y: 0, scale: 1 });
  const live = useRef(camera);
  live.current = camera;
  const start = useRef<{ camera: Camera; distance: number; middle: { x: number; y: number } } | null>(null);
  const touches = (event: GestureResponderEvent) => event.nativeEvent.touches;
  const responder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => false,
        onMoveShouldSetPanResponder: (event, gesture) => touches(event).length > 1 || Math.abs(gesture.dx) + Math.abs(gesture.dy) > 6,
        onPanResponderGrant: () => {
          start.current = null;
        },
        onPanResponderMove: (event, gesture) => {
          const points = touches(event);
          const [a, b] = [points[0], points[1]];
          if (a && b) {
            const distance = Math.hypot(a.pageX - b.pageX, a.pageY - b.pageY);
            const middle = { x: (a.locationX + b.locationX) / 2, y: (a.locationY + b.locationY) / 2 };
            if (!start.current || start.current.distance === 0) start.current = { camera: live.current, distance, middle };
            const from = start.current;
            if (from.distance > 0) setCamera(zoomAt(from.camera, from.camera.scale * (distance / from.distance), from.middle));
            return;
          }
          if (!start.current) start.current = { camera: live.current, distance: 0, middle: { x: 0, y: 0 } };
          const from = start.current.camera;
          setCamera({ ...from, x: from.x + gesture.dx, y: from.y + gesture.dy });
        },
        onPanResponderRelease: () => {
          start.current = null;
        },
        onPanResponderTerminate: () => {
          start.current = null;
        },
      }),
    [],
  );
  return { camera, setCamera, handlers: responder.panHandlers };
}

/** A name over the lines of the map: the ground's colour round its letters keeps a line from running through it. */
function Label({ x, y, size, weight, p, children }: { x: number; y: number; size: number; weight: '500' | '600'; p: Palette; children: string }) {
  return (
    <>
      <SvgText x={x} y={y} textAnchor="middle" fontSize={size} fontWeight={weight} fill={p.paper} stroke={p.paper} strokeWidth={5} strokeLinejoin="round">
        {children}
      </SvgText>
      <SvgText x={x} y={y} textAnchor="middle" fontSize={size} fontWeight={weight} fill={p.ink}>
        {children}
      </SvgText>
    </>
  );
}

function NodeShape({ node, selected, camera, p, onPress }: { node: DrawnNode; selected: boolean; camera: Camera; p: Palette; onPress: () => void }) {
  const colours = tone(p, node.tone);
  const target = Math.max(44, 44 / camera.scale);
  if (node.kind === 'place') {
    return (
      <G onPress={onPress} testID={`node-${node.id}`}>
        <Rect x={node.x - target / 2 - Math.max(0, (node.w - target) / 2)} y={node.y - target / 2} width={Math.max(target, node.w)} height={target} fill="transparent" />
        <Rect
          x={node.x - node.w / 2}
          y={node.y - node.h / 2}
          width={node.w}
          height={node.h}
          rx={13}
          fill={p.panel}
          stroke={selected ? p.moss : p.line2}
          strokeWidth={selected ? 2 : 1}
        />
        <SvgText x={node.x} y={node.y + 4} textAnchor="middle" fontSize={12} fill={p.ink2}>
          {node.name.length > 26 ? `${node.name.slice(0, 25)}…` : node.name}
        </SvgText>
      </G>
    );
  }
  const centre = node.kind === 'centre';
  const radius = node.w / 2;
  return (
    <G onPress={onPress} testID={`node-${node.id}`}>
      <Circle cx={node.x} cy={node.y} r={Math.max(radius, target / 2)} fill="transparent" />
      <Circle
        cx={node.x}
        cy={node.y}
        r={radius}
        fill={colours.fill}
        stroke={centre ? colours.ink : selected ? p.moss : p.raised}
        strokeWidth={centre ? 2.5 : selected ? 3 : 2}
      />
      <SvgText x={node.x} y={node.y + (centre ? 5 : 4)} textAnchor="middle" fontSize={centre ? 15 : 12} fontWeight="600" fill={colours.ink}>
        {node.initials}
      </SvgText>
      <Label x={node.x} y={node.nameAbove ? node.y - radius - 8 : node.y + radius + 18} size={centre ? 14 : 13} weight={centre ? '600' : '500'} p={p}>
        {node.name.split(/\s+/)[0] ?? node.name}
      </Label>
    </G>
  );
}

function lineLook(edge: DrawnEdge, selected: boolean, p: Palette): { stroke: string; width: number; dash?: string } {
  if (selected) return { stroke: p.moss, width: 2.5 };
  if (edge.kind === 'suggested') return { stroke: p.line, width: 1, dash: '3 4' };
  if (edge.relation) return { stroke: p.line2, width: 1.5 };
  return { stroke: p.line, width: 1, dash: '3 4' };
}

function Canvas({
  drawing,
  selection,
  onSelect,
  room,
  mode,
  resetKey,
}: {
  drawing: PhoneMap;
  selection: Selection;
  onSelect: (selection: Selection) => void;
  room: { width: number; height: number };
  mode: MapMode;
  resetKey: string;
}) {
  const p = usePalette();
  const { camera, setCamera, handlers } = useCamera(null);
  const fitted = useRef('');
  useEffect(() => {
    if (!room.width || fitted.current === resetKey) return;
    fitted.current = resetKey;
    setCamera(fitCamera(drawing.bounds, room));
  }, [resetKey, room, mode, drawing.bounds, setCamera]);
  const byId = new Map(drawing.nodes.map((node) => [node.id, node] as const));
  const chosen = selection?.kind === 'edge' ? selection.key : null;
  return (
    <View testID="map-canvas" style={{ flex: 1 }} {...handlers}>
      <Svg width={room.width} height={room.height} accessibilityLabel={copy.mapTitle}>
        <Rect x={0} y={0} width={room.width} height={room.height} fill="transparent" onPress={() => onSelect(null)} />
        <G transform={`translate(${camera.x} ${camera.y}) scale(${camera.scale})`}>
          {drawing.edges.map((edge) => {
            const look = lineLook(edge, edge.key === chosen, p);
            return (
              <Path key={edge.key} d={edge.d} fill="none" stroke={look.stroke} strokeWidth={look.width} strokeDasharray={look.dash} strokeLinecap="round" />
            );
          })}
          {drawing.edges.map((edge) => (
            <Path
              key={`hit-${edge.key}`}
              testID={`edge-${edge.key}`}
              d={edge.d}
              fill="none"
              stroke="transparent"
              strokeWidth={Math.max(44, 44 / camera.scale)}
              onPress={() => onSelect({ kind: 'edge', key: edge.key })}
            />
          ))}
          {mode !== 'around'
            ? drawing.edges.map((edge) =>
                edge.label ? (
                  <SvgText key={`label-${edge.key}`} x={edge.labelAt.x} y={edge.labelAt.y + 4} textAnchor="middle" fontSize={11} fill={p.ink3}>
                    {edge.label}
                  </SvgText>
                ) : null,
              )
            : null}
          {drawing.more.map((chip) => (
            <G key={chip.ring} onPress={() => onSelect({ kind: 'more', ring: chip.ring })} testID={`more-${chip.ring}`}>
              <Rect x={chip.x - 36} y={chip.y - 22} width={72} height={44} fill="transparent" />
              <Rect x={chip.x - 32} y={chip.y - 13} width={64} height={26} rx={13} fill={p.paper} stroke={p.line2} strokeDasharray="3 3" />
              <SvgText x={chip.x} y={chip.y + 4} textAnchor="middle" fontSize={12} fill={p.ink2}>
                {chip.label}
              </SvgText>
            </G>
          ))}
          {drawing.nodes
            .slice()
            .sort((a, b) => Number(a.kind === 'centre') - Number(b.kind === 'centre'))
            .map((node) => (
              <NodeShape
                key={node.id}
                node={byId.get(node.id) ?? node}
                selected={selection?.kind === 'node' && selection.id === node.id}
                camera={camera}
                p={p}
                onPress={() => onSelect({ kind: 'node', id: node.id })}
              />
            ))}
        </G>
      </Svg>
    </View>
  );
}

/** What the sheet or the panel says about what was touched. */
interface DetailModel {
  readonly initials: string;
  readonly toneAt: number;
  readonly title: string;
  readonly line: string;
  readonly primary: { label: string; run: () => void } | null;
  readonly secondary: { label: string; run: () => void } | null;
  readonly together: { key: string; title: string; state: string; run: () => void }[];
  readonly list: readonly { id: string; name: string }[];
}

function useDetail(
  reads: RootsReads | null,
  work: string,
  view: MapView | null,
  drawing: PhoneMap | null,
  selection: Selection,
  around: (id: string) => void,
): DetailModel | null {
  return useEngine(() => {
    if (!reads || !view || !drawing || !selection) return null;
    const names = new Map(view.nodes.map((node) => [node.root.id, node.root.name] as const));
    const nodes = new Map(drawing.nodes.map((node) => [node.id, node] as const));
    if (selection.kind === 'more') {
      const chip = drawing.more.find((item) => item.ring === selection.ring);
      return chip
        ? { initials: '', toneAt: 0, title: fill(es.maps.moreTitle, { name: names.get(drawing.centre ?? '') ?? '' }), line: es.maps.moreHint, primary: null, secondary: null, together: [], list: chip.roots.map((root) => ({ id: root.id, name: root.name })) }
        : null;
    }
    if (selection.kind === 'node') {
      const node = nodes.get(selection.id);
      if (!node) return null;
      return {
        initials: node.initials,
        toneAt: node.tone,
        title: node.name,
        line: [node.typeLabel, node.mentions ? fill(es.maps.mentionsShort, { mentions: String(node.mentions) }) : null].filter(Boolean).join(' · '),
        primary: { label: copy.map.openThis, run: () => openRoot(work, node.id) },
        secondary: drawing.centre === node.id ? null : { label: fill(es.maps.moreTitle, { name: node.name }), run: () => around(node.id) },
        together: [],
        list: [],
      };
    }
    const edge = drawing.edges.find((item) => item.key === selection.key);
    if (!edge) return null;
    const detail: MapEdgeDetail | null = attempt(() => readEdge(reads, work, edge.from, edge.to));
    const other = [edge.from, edge.to].find((id) => id !== drawing.centre) ?? edge.to;
    const otherNode = nodes.get(other);
    const together: RelationScenes | null = edge.relationshipId ? attempt(() => readTogether(reads, work, edge.relationshipId ?? '')) : null;
    return {
      initials: otherNode?.initials ?? '',
      toneAt: otherNode?.tone ?? 0,
      title: fill(es.maps.edge.title, { first: names.get(drawing.centre ?? edge.from) ?? names.get(edge.from) ?? '', second: names.get(other) ?? '' }),
      line: edgeSummary(edge.label, detail?.scenes ?? null),
      primary: edge.relationshipId ? { label: copy.map.openRelation, run: () => openRoot(work, edge.relationshipId ?? '') } : null,
      secondary: otherNode ? { label: fill(copy.map.openRoot, { name: otherNode.name.split(/\s+/)[0] ?? otherNode.name }), run: () => openRoot(work, other) } : null,
      together: (together?.parts ?? [])
        .flatMap((part) => part.scenes.filter((scene) => !scene.setAside).map((scene) => ({ part, scene })))
        .slice(-3)
        .reverse()
        .map(({ part, scene }) => ({
          key: `${part.branchId}#${scene.number}`,
          title: `${part.short} · ${scene.title ?? scene.row.sentence}`,
          state: '',
          run: () => openPart(work, part.branchId, part.short),
        })),
      list: [],
    };
  }, [reads, work, view, drawing, selection, around]);
}

function DetailBody({ detail, wide, onPickRoot }: { detail: DetailModel; wide: boolean; onPickRoot: (id: string) => void }) {
  const p = usePalette();
  return (
    <View>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
        {detail.initials ? <Ini text={detail.initials} toneAt={detail.toneAt} /> : null}
        <View style={{ flex: 1 }}>
          <Text style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{detail.title}</Text>
          <Text style={{ fontSize: 14, color: p.ink3 }}>{detail.line}</Text>
        </View>
      </View>
      {detail.primary || detail.secondary ? (
        <View style={{ flexDirection: 'row', gap: 8, marginTop: 12 }}>
          {detail.primary ? <Btn small label={detail.primary.label} onPress={detail.primary.run} testID="detail-primary" /> : null}
          {detail.secondary ? <Btn small variant="secondary" label={detail.secondary.label} onPress={detail.secondary.run} testID="detail-secondary" /> : null}
        </View>
      ) : null}
      {wide && detail.together.length ? (
        <>
          <Sec>{es.maps.edge.together}</Sec>
          <Group>
            {detail.together.map((scene) => (
              <Row key={scene.key} title={scene.title} onPress={scene.run} testID={`together-${scene.key}`} />
            ))}
          </Group>
        </>
      ) : null}
      {detail.list.length ? (
        <Group style={{ marginTop: 12 }}>
          {detail.list.map((root) => (
            <Row key={root.id} title={root.name} chevron="right" onPress={() => onPickRoot(root.id)} testID={`pick-${root.id}`} />
          ))}
        </Group>
      ) : null}
    </View>
  );
}

/** `.vm-sheet`: the detail of what was touched, rising from the bottom over the map, with no scrim. */
function Sheet({ detail, onPickRoot, onClose }: { detail: DetailModel; onPickRoot: (id: string) => void; onClose: () => void }) {
  return (
    <LowSheet testID="map-sheet" onClose={onClose}>
      <DetailBody detail={detail} wide={false} onPickRoot={onPickRoot} />
    </LowSheet>
  );
}

function FilterSheet({
  visible,
  onClose,
  view,
  filters,
  suggestions,
  onToggle,
  onSuggestions,
}: {
  visible: boolean;
  onClose: () => void;
  view: MapView | null;
  filters: ReadonlyMap<string, boolean>;
  suggestions: boolean;
  onToggle: (id: string, on: boolean) => void;
  onSuggestions: () => void;
}) {
  const p = usePalette();
  const choices = view ? typeChoices(view, filters) : [];
  const mark = (on: boolean) => (on ? <Icon name="check" size={20} color={p.moss} /> : <View style={{ width: 20 }} />);
  return (
    <AppModal visible={visible} transparent animationType="fade" onRequestClose={onClose}>
      <Pressable accessibilityLabel={copy.map.close} style={{ flex: 1, backgroundColor: withAlpha(p.shadowRgb, 0.28), justifyContent: 'flex-end' }} onPress={onClose}>
        <Pressable
          testID="map-filter"
          accessible={false}
          style={{ backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, paddingBottom: 34, boxShadow: `0 -8px 30px -10px ${withAlpha(p.shadowRgb, 0.3)}` }}
        >
          <View style={{ width: 36, height: 5, borderRadius: 3, marginTop: 6, alignSelf: 'center', backgroundColor: p.line2 }} />
          <View style={{ height: 50, alignItems: 'center', justifyContent: 'center' }}>
            <BarTitle>{copy.map.types}</BarTitle>
          </View>
          <View style={{ paddingHorizontal: 16 }}>
            <Group>
              {choices.map((choice) => (
                <Row key={choice.id} title={choice.label} trailing={mark(choice.on)} onPress={() => onToggle(choice.id, !choice.on)} testID={`filter-${choice.id}`} />
              ))}
            </Group>
            <Group style={{ marginTop: 12 }}>
              <Row title={es.maps.suggestions} trailing={mark(suggestions)} onPress={onSuggestions} testID="filter-suggestions" />
            </Group>
          </View>
        </Pressable>
      </Pressable>
    </AppModal>
  );
}

export function MapScreen() {
  const { width } = useWindowDimensions();
  const insets = useInsets();
  const wide = shellFor(width) === 'sidebar';
  /** The detail goes in the sheet over the map, not in the column beside it. */
  const under = usePanelPlacement() === 'over' && wide;
  const p = usePalette();
  const params = useLocalSearchParams<{ work?: string; centre?: string; asked?: string; mode?: string; edge?: string; group?: string }>();
  const reads = useReads();
  const { current } = useSpace();
  const work = params.work ?? current?.id ?? '';
  const [mode, setMode] = useState<MapMode>(params.mode === 'all' || params.mode === 'chapter' ? params.mode : 'around');
  const [group, setGroup] = useState<string | null>(params.group ?? null);
  const [centre, setCentre] = useState<string | null>(params.centre ?? null);
  const [selection, setSelection] = useState<Selection>(null);
  const [suggestions, setSuggestions] = useState(false);
  const [filters, setFilters] = useState<ReadonlyMap<string, boolean>>(new Map());
  const [filterOpen, setFilterOpen] = useState(false);
  const [room, setRoom] = useState({ width: 0, height: 0 });
  const view = useEngine(() => (reads && work ? attempt(() => readMap(reads, work, mode === 'chapter' ? group : null)) : null), [reads, work, mode, group]);
  useEffect(() => {
    if (mode !== 'chapter') return;
    // The one in front may be gone, taken out on the Mac: the map is asked for again without it.
    if (!view) setGroup(null);
    else if (group === null && view.suggestedGroup) setGroup(view.suggestedGroup);
  }, [view, mode, group]);
  const around = view ? (centre && view.nodes.some((node) => node.root.id === centre) ? centre : firstCentre(view)) : null;
  const drawing = useMemo(
    () => (view && room.width ? phoneMap(view, { mode, centre: mode === 'around' ? around : null, suggestions, filters }, room) : null),
    [view, room, mode, around, suggestions, filters],
  );
  // A line asked for by the route (`edge=from|to`) is chosen once the map is drawn.
  const asked = useRef<string | null>(null);
  useEffect(() => {
    if (!drawing || !params.edge || asked.current === params.edge) return;
    asked.current = params.edge;
    const [from, to] = params.edge.split('|');
    const found = drawing.edges.find((edge) => (edge.from === from && edge.to === to) || (edge.from === to && edge.to === from));
    if (found) setSelection({ kind: 'edge', key: found.key });
  }, [drawing, params.edge]);
  const chooseAround = useCallback((id: string) => {
    setCentre(id);
    setMode('around');
    setSelection(null);
  }, []);
  // From a root's page: its place in the map, wherever she had taken it.
  const { centre: root = '', asked: request = root } = params;
  useRequest(request, () => chooseAround(root));
  const detail = useDetail(reads, work, view, drawing, selection, chooseAround);
  const groupLevel = view?.groupLevel;
  const options = [
    { id: 'around' as const, label: es.maps.around },
    {
      id: 'chapter' as const,
      label: groupLevel ? fill(es.maps.oneOf[groupLevel.gender], { level: groupLevel.noun }) : es.maps.chapter,
      disabled: !(view?.groups.length || group),
    },
    { id: 'all' as const, label: es.maps.all },
  ];
  const seg = (
    <Seg
      options={options}
      value={mode}
      onChange={(next) => {
        setMode(next);
        setSelection(null);
      }}
      label={es.maps.view}
      testID="map-modes"
    />
  );
  const onLayout = (event: LayoutChangeEvent) => {
    const { width: w, height: h } = event.nativeEvent.layout;
    if (Math.round(w) !== room.width || Math.round(h) !== room.height) setRoom({ width: Math.round(w), height: Math.round(h) });
  };
  const resetKey = `${work}|${mode}|${around}|${group}|${room.width}x${room.height}|${[...filters].join()}|${suggestions}`;
  const canvas = (
    <View style={{ flex: 1 }} onLayout={onLayout}>
      {drawing && drawing.nodes.length ? <Canvas drawing={drawing} selection={selection} onSelect={setSelection} room={room} mode={mode} resetKey={resetKey} /> : null}
      {/* Read and not measured yet is not «nothing»: the map is drawn in the next frame. */}
      {!view || drawing?.nodes.length === 0 ? <Text style={{ padding: 28, textAlign: 'center', color: p.ink3 }}>{copy.map.nothing}</Text> : null}
      {/* The iPhone's sheet over the map, and an upright iPad's too: a column there would hide two thirds of the map. */}
      {(!wide || under) && detail ? <Sheet detail={detail} onPickRoot={chooseAround} onClose={() => setSelection(null)} /> : null}
    </View>
  );
  const filter = (
    <FilterSheet
      visible={filterOpen}
      onClose={() => setFilterOpen(false)}
      view={view}
      filters={filters}
      suggestions={suggestions}
      onToggle={(id, on) => setFilters(new Map(filters).set(id, on))}
      onSuggestions={() => setSuggestions(!suggestions)}
    />
  );
  if (wide) {
    // `.vt-panel`: the detail is a column of its own beside the map, from the top of the screen, as on the writing screen.
    return (
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <Detail tone="paper" testID="mapa">
          <WideBar title={copy.mapTitle} panel={detail !== null && !under}>
            {under ? null : <View style={{ width: 290 }}>{seg}</View>}
            <IconButton name="sliders-horizontal" label={copy.map.filter} onPress={() => setFilterOpen(true)} testID="map-filter-open" />
          </WideBar>
          {/* The bar of an upright iPad has no room for the switch beside the page's name: it goes under it, as on the iPhone. */}
          {under ? <View style={{ paddingHorizontal: 16, paddingBottom: 8 }}>{seg}</View> : null}
          {canvas}
          {filter}
        </Detail>
        {detail && !under ? (
          <View testID="map-panel" style={{ width: PANEL, borderLeftWidth: 1, borderLeftColor: p.line, backgroundColor: p.panel, paddingTop: insets.top }}>
            <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 6, paddingHorizontal: 12 }}>
              <Text style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{copy.map.sheet}</Text>
              <View style={{ flex: 1 }} />
              <IconButton name="x" label={copy.map.close} color={p.ink2} onPress={() => setSelection(null)} />
            </View>
            <ScrollView contentContainerStyle={{ paddingHorizontal: 14, paddingTop: 4, paddingBottom: 24 }}>
              <DetailBody detail={detail} wide onPickRoot={chooseAround} />
            </ScrollView>
          </View>
        ) : null}
      </View>
    );
  }
  return (
    <PhoneScreen testID="mapa" paper>
      <NavBar
        back={{ label: tabs.raices, onPress: () => router.back() }}
        title={<BarTitle>{copy.mapTitle}</BarTitle>}
        actions={<IconButton name="sliders-horizontal" label={copy.map.filter} onPress={() => setFilterOpen(true)} testID="map-filter-open" />}
      />
      <View style={{ paddingHorizontal: 16, paddingBottom: 8 }}>{seg}</View>
      {canvas}
      {filter}
    </PhoneScreen>
  );
}

