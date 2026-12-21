// The Escaleta's page (P19): its Recorrido and its Tablero, with what the desktop's views let her do from them. «Añadir parte» adds a
// part through the phone's store exactly as the desktop's column does (the engine's `add_branch`, in the column's last group, of the
// outline's unit type), opens it to write, and the part travels to the Mac with the next sync. «Hilos que se ven» chooses the lines the
// Recorrido draws, for as long as the app runs, as on the desktop.
import { useLocalSearchParams } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import { Alert, Text, View } from 'react-native';
import type { AddedBranch, DocumentViewData, OutlineView, WorkView } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { visibleLines } from '@ui/rules/outline-views';

import { DocFrame, ReadState, type SegmentOption } from '../docs/chrome';
import { Escaleta } from '../docs/escaleta';
import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { docCopy, outlineModel } from '../model/docs';
import { addLabel, addTarget, toggleLine } from '../model/settings';
import { settingsCopy } from '../model/settings-copy';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Btn, Group, IconButton, Row } from '../ui/kit';
import { AppModal } from '../ui/modal';

/** The lines she chose to draw, work by work, while the app runs: the engine holds none of it, as on the desktop. */
const chosenLines = new Map<string, readonly string[]>();

/** What the bridge's `Space` offers for this (`crates/mobile/src/settings.rs`). */
interface AddSpace {
  addBranch(workId: string, parentId: string | undefined, typeId: string | undefined): string;
  workTree(workId: string): string;
}

/** The note a journey reads back; written only in a build made with `EXPO_PUBLIC_E2E=1`. */
const note = process.env.EXPO_PUBLIC_E2E === '1' ? (require('../e2e/note') as typeof import('../e2e/note')).note : () => undefined;

function LinesSheet({ view, visible, onToggle, onClose }: { view: OutlineView; visible: readonly number[]; onToggle: (root: string) => void; onClose: () => void }) {
  const p = usePalette();
  return (
    <AppModal visible animationType="slide" presentationStyle="pageSheet" onRequestClose={onClose}>
      <View testID="lines-sheet" style={{ flex: 1, backgroundColor: p.window, paddingHorizontal: 16 }}>
        <View style={{ height: 56, flexDirection: 'row', alignItems: 'center' }}>
          <Text accessibilityRole="header" style={{ flex: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>
            {es.outlineViews.linesMenu}
          </Text>
          <Btn small variant="quiet" label={settingsCopy.close} onPress={onClose} testID="lines-close" />
        </View>
        <Group>
          {view.lines.map((line, at) => (
            <Row key={line.root} title={line.name} detail={line.kind} trailing={visible.includes(at) ? <Icon name="check" size={20} color={p.moss} /> : undefined} onPress={() => onToggle(line.root)} testID={`line-${at}`} />
          ))}
        </Group>
      </View>
    </AppModal>
  );
}

/** The label the writing screen shows for the new part: the tree's own short line for it. */
function labelOf(port: AddSpace, work: string, id: string, fallback: string): string {
  try {
    const tree = JSON.parse(port.workTree(work)) as WorkView;
    return tree.nodes.find((node) => node.id === id)?.short ?? fallback;
  } catch {
    return fallback;
  }
}

export function OutlineDocument({ frame, work, data, failed, reload, initialMode, onOpenPart }: {
  frame: Pick<Parameters<typeof DocFrame>[0], 'testID' | 'title' | 'back' | 'onText'>;
  work: string;
  data: DocumentViewData | null;
  failed: boolean;
  reload: () => void;
  initialMode: 'recorrido' | 'tablero';
  onOpenPart: (work: string, id: string, title: string) => void;
}) {
  const { space, reload: reloadSpace } = useSpace();
  const sync = useSync();
  const [mode, setMode] = useState<'recorrido' | 'tablero'>(initialMode);
  const [lines, setLines] = useState<readonly string[] | null>(chosenLines.get(work) ?? null);
  // `open=lines` or `open=rules` unfolds one of them at launch: the screenshots' way to them, only in a build made with EXPO_PUBLIC_E2E=1.
  const { open: unfolded } = useLocalSearchParams<{ open?: string }>();
  const shown = process.env.EXPO_PUBLIC_E2E === '1' ? unfolded : undefined;
  const [linesOpen, setLinesOpen] = useState(shown === 'lines');
  const station = useRef(0);
  const outline = data?.view.kind === 'outline' ? data.view : null;
  const view = outline?.outline ?? null;
  const visible = view ? visibleLines(view.lines, lines) : [];
  const toggle = (root: string) => {
    if (!view) return;
    const next = toggleLine(view, visible, root);
    chosenLines.set(work, next);
    setLines(next);
  };
  const add = useCallback(
    (at: number) => {
      const port = space as unknown as AddSpace | null;
      const target = view ? addTarget(view, at) : null;
      if (!port || !view || !target) return;
      try {
        const added = JSON.parse(port.addBranch(work, target.parent, target.type)) as AddedBranch;
        note('added.json', { id: added.id, parent: target.parent });
        reload();
        reloadSpace();
        sync.now('saved');
        onOpenPart(work, added.id, labelOf(port, work, added.id, addLabel(view)));
      } catch {
        Alert.alert(docCopy.failedAction);
      }
    },
    [space, view, work, reload, reloadSpace, sync, onOpenPart],
  );
  useLaunchAdd(view, add);
  const options: SegmentOption<string>[] = [
    { value: 'recorrido', label: docCopy.recorrido },
    { value: 'tablero', label: docCopy.tablero },
    { value: 'text', label: docCopy.text },
  ];
  const phoneNav =
    mode === 'tablero' ? (
      <IconButton name="plus" label={view ? addLabel(view) : es.outlineViews.add} onPress={view ? () => add(station.current) : undefined} testID="add-part" />
    ) : (
      <>
        <IconButton name="sliders-horizontal" label={es.outlineViews.linesMenu} onPress={view?.lines.length ? () => setLinesOpen(true) : undefined} testID="lines-button" />
        <IconButton name="plus" label="Episodio" disabled />
      </>
    );
  return (
    <DocFrame {...frame} switchOptions={options} switchValue={mode} onSwitch={(value) => setMode(value as 'recorrido' | 'tablero')} switchWidth={300} phoneNav={phoneNav}>
      {view && outline ? (
        <Escaleta
          view={view}
          model={outlineModel(view, lines)}
          mode={mode}
          notes={outline.view.notes}
          lines={lines}
          rulesOpen={shown === 'rules'}
          onLines={() => setLinesOpen(true)}
          onAdd={add}
          onStation={(at) => {
            station.current = at;
          }}
          onOpenPart={(id, label) => onOpenPart(work, id, label)}
          onOpenBoard={() => setMode('tablero')}
          onMode={setMode}
          onText={frame.onText}
        />
      ) : (
        <ReadState failed={data ? false : failed} onRetry={reload} />
      )}
      {linesOpen && view ? <LinesSheet view={view} visible={visible} onToggle={toggle} onClose={() => setLinesOpen(false)} /> : null}
    </DocFrame>
  );
}

/** `add=N` presses «Añadir parte» in the column of station N once the outline is read: the journeys' way to it. */
function useLaunchAdd(view: OutlineView | null, add: (at: number) => void) {
  const { add: asked } = useLocalSearchParams<{ add?: string }>();
  const done = useRef(false);
  useEffect(() => {
    if (process.env.EXPO_PUBLIC_E2E !== '1' || done.current || !view || asked === undefined) return;
    done.current = true;
    add(Number(asked) || 0);
  }, [view, asked, add]);
}
