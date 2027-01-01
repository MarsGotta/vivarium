// The Escaleta's page (P19): its Recorrido and its Tablero, with what the desktop lets her change from them, each change kept in
// `escaleta.md` by the desktop's own `outline_change` and sent to the Mac. A press explains or edits where it is; only «Abrir» leaves.
import { useLocalSearchParams } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import { Text, View } from 'react-native';
import type { DocumentViewData, OutlineStation, OutlineUnit, OutlineView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { changedUnits, unitsSeen } from '@ui/rules/documents/outline-edit';
import { visibleLines } from '@ui/rules/documents/outline-views';

import { Segment, useWide, type SegmentOption } from '../chrome';
import { DocFrame, ReadState } from '../frame';
import { Board } from './board';
import { LinesSheet, StationSheet, ThreadSheet, type StationActions } from './forms';
import { FoundInParts } from './found';
import { PhoneRoute } from './phone-route';
import { DayQuestionDialog, EmptyOutline, MovedNotice } from './states';
import { UnitSheet } from './unit-sheet';
import { WideRoute } from './wide-route';
import { useOutlineEdit, type OutlineEdit } from './use-outline-edit';
import { docCopy } from '../docs';
import { outlineCopy } from '../../../copy/outline-copy';
import { addStationLabel, endOf, findUnit, hideLabel } from './outline';
import { toggleLine } from '../../settings/settings-model';
import { TouchDetail, type Touched } from '../../../ui/touch-detail';
import { useTold } from '../../../space/use-narrative';
import { usePalette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { IconButton, Btn, prose } from '../../../ui/kit';
import { OutlineGaps } from '../../../ui/skeletons';
import { ReadingBar, useReadingOrder } from './reading-bar';
import { ReadingOrder } from './reading';
import { SinceLine } from '../../publishing/SinceLine';

/** The lines she chose to draw, work by work, while the app runs: the engine holds none of it, as on the desktop. */
const chosenLines = new Map<string, readonly string[]>();

/** What each work's units said when she last looked, to mark what changed from the text or the AI. */
const seen = new Map<string, ReadonlyMap<string, string>>();

/** How long a part that changed elsewhere stays marked. */
const MARKED_MS = 4000;

type Mode = 'recorrido' | 'tablero';

function useChanged(work: string, view: OutlineView | null, own: Set<string>): ReadonlySet<string> {
  const [changed, setChanged] = useState<ReadonlySet<string>>(new Set());
  useEffect(() => {
    if (!view) return;
    const now = unitsSeen(view);
    const before = seen.get(work);
    seen.set(work, now);
    if (!before) return;
    const moved = changedUnits(before, now).filter((id) => !own.delete(id));
    if (moved.length === 0) return;
    setChanged(new Set(moved));
    const timer = setTimeout(() => setChanged(new Set()), MARKED_MS);
    return () => clearTimeout(timer);
  }, [work, view, own]);
  return changed;
}

/** What the launch of a build made with EXPO_PUBLIC_E2E=1 opens, the screenshots' way in: `open=lines`, `unit=ID`, `edit=ID`. */
function useLaunch() {
  const asked = useLocalSearchParams<{ open?: string; unit?: string; edit?: string }>();
  return process.env.EXPO_PUBLIC_E2E === '1' ? asked : {};
}

/** Before the outline is read, or when it could not be. The iPhone's switch is in the page, and is there before the outline. */
function Unopened({ unread, onRetry, options, mode, onMode }: { unread: boolean; onRetry: () => void; options: SegmentOption<string>[]; mode: string; onMode: (value: string) => void }) {
  const wide = useWide();
  return (
    <>
      {wide || unread ? null : (
        <View style={{ marginBottom: 14 }}>
          <Segment options={options} value={mode} onChange={onMode} label={docCopy.view} />
        </View>
      )}
      <ReadState failed={unread} onRetry={onRetry} gaps={<OutlineGaps />} />
    </>
  );
}

interface Shown {
  readonly unit: string;
  readonly writing: boolean;
}

/** Everything the page holds open: the card being edited, the sheets, the touched panel and the chosen station. */
function useOpened(view: OutlineView | null, launch: { open?: string; unit?: string; edit?: string }) {
  const [editing, setEditing] = useState<string | null>(launch.edit ?? null);
  const [sheet, setSheet] = useState<Shown | null>(launch.unit ? { unit: launch.unit, writing: false } : null);
  const [touched, setTouched] = useState<Touched | null>(null);
  const [station, setStation] = useState<string | null>(null);
  const [chosen, setChosen] = useState<number | null>(null);
  const [linesOpen, setLinesOpen] = useState(launch.open === 'lines');
  const [threading, setThreading] = useState(launch.open === 'thread');
  const last = (view?.stations.length ?? 1) - 1;
  const at = Math.min(chosen ?? view?.here ?? 0, Math.max(last, 0));
  return { editing, setEditing, sheet, setSheet, touched, setTouched, station, setStation, chosen: at, setChosen, linesOpen, setLinesOpen, threading, setThreading };
}

type Opened = ReturnType<typeof useOpened>;

interface Acts {
  readonly summary: (unit: string, text: string) => void;
  readonly narrator: (unit: string, name: string) => void;
  /** Adds a part and opens it to be written: in its sheet on the iPhone, in its card on the iPad. */
  readonly add: (parent: string, before: string | null) => void;
  readonly addStation: () => void;
}

function actsOf(edit: OutlineEdit, opened: Opened, own: Set<string>, sheets: boolean): Acts {
  const written = (branch: string) => own.add(branch);
  return {
    summary: (branch, text) => {
      written(branch);
      edit.change({ kind: 'summary', branch, text });
    },
    narrator: (branch, name) => {
      written(branch);
      edit.change({ kind: 'narrator', branch, name });
    },
    add: (parent, before) => {
      const id = edit.change({ kind: 'addUnit', parent, before })?.id;
      if (!id) return;
      if (sheets) opened.setSheet({ unit: id, writing: true });
      else opened.setEditing(id);
    },
    addStation: () => {
      const id = edit.change({ kind: 'addStation' })?.id;
      if (id) opened.setStation(id);
    },
  };
}

function stationActions(edit: OutlineEdit, station: OutlineStation): StationActions {
  return {
    save: (changed) => edit.change({ kind: 'station', station: station.id, name: changed.name ?? null, summary: changed.summary ?? null, day: changed.day ?? null }),
    duplicate: () => edit.change({ kind: 'duplicate', station: station.id }),
    move: (kind) => edit.move(station.id, { kind }),
    remove: () => edit.change({ kind: 'remove', station: station.id }),
  };
}

/** The sheets the page raises over itself. */
function Sheets({ view, told, opened, edit, acts, shown, toggle, onOpen }: { view: OutlineView; told: boolean; opened: Opened; edit: OutlineEdit; acts: Acts; shown: readonly number[]; toggle: (root: string) => void; onOpen: (unit: OutlineUnit) => void }) {
  const { sheet, setSheet } = opened;
  const found = sheet ? findUnit(view, sheet.unit) : null;
  const station = view.stations.find((one) => one.id === opened.station);
  return (
    <>
      {sheet && found ? (
        <UnitSheet
          key={sheet.unit}
          view={view}
          unit={found.unit}
          station={found.station}
          at={found.at}
          writing={sheet.writing}
          told={told}
          onSummary={(text) => acts.summary(sheet.unit, text)}
          onNarrator={(name) => acts.narrator(sheet.unit, name)}
          onOpen={() => {
            setSheet(null);
            onOpen(found.unit);
          }}
          onClose={() => setSheet(null)}
        />
      ) : null}
      {station ? <StationSheet key={station.id} view={view} station={station} actions={stationActions(edit, station)} onClose={() => opened.setStation(null)} /> : null}
      {opened.linesOpen ? (
        <LinesSheet
          view={view}
          shown={shown}
          onToggle={toggle}
          onAdd={() => {
            opened.setLinesOpen(false);
            opened.setThreading(true);
          }}
          onClose={() => opened.setLinesOpen(false)}
        />
      ) : null}
      {opened.threading ? <ThreadSheet view={view} onAdd={(name, marks) => edit.change({ kind: 'thread', name, marks })} onClose={() => opened.setThreading(false)} /> : null}
      {edit.asking ? <DayQuestionDialog asking={edit.asking} onAnswer={edit.answer} onUndo={edit.takeBack} /> : null}
    </>
  );
}

/** The Tablero's top: what a press and a held card do, and «Ocultar publicadas». */
function BoardBar({ view, hide, onHide }: { view: OutlineView; hide: boolean; onHide: () => void }) {
  const p = usePalette();
  const wide = useWide();
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 12, marginBottom: 12, paddingHorizontal: wide ? 16 : 0, paddingTop: wide ? 14 : 0 }}>
      {wide ? <Text style={[prose(), { fontSize: 18, color: p.ink }]}>{es.outlineViews.tablero}</Text> : null}
      <Text style={{ flex: 1, minWidth: 200, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{outlineCopy.tapHint[view.unitType.gender]}</Text>
      <Btn small variant={hide ? 'primary' : 'secondary'} label={hideLabel(view)} onPress={onHide} testID="hide-published" />
    </View>
  );
}

export function OutlineDocument({ frame, work, data, failed, reload, initialMode, onOpenPart }: {
  frame: Pick<Parameters<typeof DocFrame>[0], 'testID' | 'title' | 'back' | 'onText'>;
  work: string;
  data: DocumentViewData | null;
  failed: boolean;
  reload: () => void;
  initialMode: Mode;
  onOpenPart: (work: string, id: string, title: string) => void;
}) {
  const wide = useWide();
  const p = usePalette();
  const [mode, setMode] = useState<Mode>(initialMode);
  const [lines, setLines] = useState<readonly string[] | null>(chosenLines.get(work) ?? null);
  const [hide, setHide] = useState(false);
  const own = useRef(new Set<string>()).current;
  const outline = data?.view.kind === 'outline' ? data.view : null;
  const view = outline?.outline ?? null;
  const edit = useOutlineEdit(work, reload);
  const opened = useOpened(view, useLaunch());
  const changed = useChanged(work, view, own);
  const told = useTold(work);
  // Read, but not an outline: it is said as a document that could not be read, and never waited for.
  const unread = failed || data !== null;
  const shown = view ? visibleLines(view.lines, lines) : [];
  const toggle = (root: string) => {
    if (!view) return;
    const next = toggleLine(view, shown, root);
    chosenLines.set(work, next);
    setLines(next);
  };
  const acts = actsOf(edit, opened, own, !wide);
  const openPart = (unit: OutlineUnit) => onOpenPart(work, unit.id, unit.code);
  // A work that comes out together has no road to walk: its outline is the order it is read in (LibreOrden).
  const listed = useReadingOrder(work) && mode === 'recorrido';
  const choose = (value: string) => {
    opened.setTouched(null);
    opened.setEditing(null);
    if (value === 'text') frame.onText();
    else setMode(value as Mode);
  };
  const options: SegmentOption<string>[] = [
    { value: 'recorrido', label: docCopy.recorrido },
    { value: 'tablero', label: docCopy.tablero },
    { value: 'text', label: docCopy.text },
  ];
  const phoneNav = (
    <>
      {mode === 'recorrido' ? <IconButton name="sliders-horizontal" label={es.outlineViews.threadsLabel} onPress={view ? () => opened.setLinesOpen(true) : undefined} testID="lines-button" /> : null}
      <IconButton name="plus" label={view ? addStationLabel(view) : fill(es.outlineViews.add, { noun: '' }).trim()} onPress={view ? acts.addStation : undefined} testID="add-station" />
    </>
  );
  const aside = (
    <>
      {wide && opened.touched ? <TouchDetail touched={opened.touched} onClose={() => opened.setTouched(null)} /> : null}
      {edit.moved ? <MovedNotice moved={edit.moved} onUndo={edit.undo} onGone={edit.dismiss} /> : null}
    </>
  );
  const readingActions = {
    work,
    onBoard: () => choose('tablero'),
    onText: frame.onText,
    onAddStation: acts.addStation,
    onAddUnit: () => {
      const station = view?.stations[view.here ?? view.stations.length - 1];
      if (station) acts.add(endOf(station), null);
    },
  };
  const body = () => {
    if (!view) return <Unopened unread={unread} onRetry={reload} options={options} mode={mode} onMode={choose} />;
    const phoneSwitch = wide ? null : (
      <>
        {/* The Tablero's board says whose outline it is; the Recorrido's starts at its switch. */}
        {mode === 'tablero' ? (
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginHorizontal: 4, marginBottom: 10 }}>
            <Icon name="list" size={14} color={p.moss} />
            <Text numberOfLines={1} style={{ fontSize: 13, color: p.ink3 }}>{fill(es.outlineViews.joined, { a: view.title, b: view.name })}</Text>
          </View>
        ) : null}
        <View style={{ marginBottom: 14 }}>
          <Segment options={options} value={mode} onChange={choose} label={docCopy.view} testID="doc-switch" />
        </View>
      </>
    );
    if (view.stations.length === 0) {
      return (
        <>
          {phoneSwitch}
          <EmptyOutline view={view} onFirst={acts.addStation} onScheme={(stations) => edit.change({ kind: 'scheme', stations })} />
        </>
      );
    }
    if (listed) {
      return (
        <View style={{ paddingHorizontal: wide ? 16 : 0, paddingTop: wide ? 12 : 0 }}>
          <ReadingOrder view={view} onUnit={(unit) => opened.setSheet({ unit, writing: false })} onStation={(one) => opened.setStation(one.id)} />
        </View>
      );
    }
    if (mode === 'tablero') {
      return (
        <>
          {phoneSwitch}
          <BoardBar view={view} hide={hide} onHide={() => setHide(!hide)} />
          <Board
            view={view}
            wide={wide}
            hide={hide}
            editing={opened.editing}
            changed={changed}
            told={told}
            onEdit={opened.setEditing}
            onSummary={acts.summary}
            onNarrator={acts.narrator}
            onMove={edit.move}
            onAdd={(parent) => {
              const id = edit.change({ kind: 'addUnit', parent, before: null })?.id;
              if (id) opened.setEditing(id);
            }}
            onAddStation={acts.addStation}
            onStation={(one) => opened.setStation(one.id)}
            onOpen={openPart}
          />
        </>
      );
    }
    return wide ? (
      <WideRoute
        view={view}
        lines={lines}
        station={opened.chosen}
        editing={opened.editing}
        changed={changed}
        told={told}
        onSelect={opened.setChosen}
        onTouch={opened.setTouched}
        onToggleLine={toggle}
        onAddThread={() => opened.setThreading(true)}
        onEdit={opened.setEditing}
        onSummary={acts.summary}
        onNarrator={acts.narrator}
        onAdd={acts.add}
        onStation={(one) => opened.setStation(one.id)}
        onBoard={() => choose('tablero')}
        onOpen={openPart}
      />
    ) : (
      <>
        {phoneSwitch}
        <PhoneRoute view={view} lines={lines} changed={changed} onUnit={(unit) => opened.setSheet({ unit, writing: false })} onAdd={(parent) => acts.add(parent, null)} onStation={(one) => opened.setStation(one.id)} />
      </>
    );
  };
  return (
    <FoundInParts work={work} after={data}>
      <DocFrame
        {...frame}
        switchOptions={options}
        switchValue={mode}
        onSwitch={choose}
        switchWidth={300}
        phoneNav={listed && view ? <ReadingBar {...readingActions} view={view} /> : phoneNav}
        bar={listed && view ? <ReadingBar {...readingActions} view={view} /> : undefined}
        phoneTitle
        aside={aside}
      >
        {view ? <SinceLine work={work} /> : null}
        {body()}
        {view ? <Sheets view={view} told={told} opened={opened} edit={edit} acts={acts} shown={shown} toggle={toggle} onOpen={openPart} /> : null}
      </DocFrame>
    </FoundInParts>
  );
}
