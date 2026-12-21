// The pieces of the writing screen that the boards `iPhoneEscribir` and `iPadEscribir` draw around the text: the meta line, the
// folded Preparar line, the toolbar under the text and the notice of a file that changed on disk. Sizes and colours are the boards'.
import { KiButton } from '@kimen/react-native/ki-button';
import { KiIcon } from '@kimen/react-native/ki-icon';
import { useEffect, useRef, useState } from 'react';
import { Animated, Dimensions, Easing, Keyboard, Platform, Pressable, Text, View } from 'react-native';

import { write } from '../model/copy';
import { saveStateWord, type PartStatus, type SaveState } from '../model/part';
import type { ToolId, ToolState } from '../model/toolbar';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { prose } from '../ui/kit';
import { useInsets } from '../ui/insets';

/** The keyboard's height over the bottom of the window, animated as the keyboard moves, and whether it is up. */
export function useKeyboard() {
  const height = useRef(new Animated.Value(0)).current;
  const [shown, setShown] = useState(false);
  useEffect(() => {
    if (Platform.OS !== 'ios') return undefined;
    const move = (to: number, duration: number) => {
      setShown(to > 0);
      Animated.timing(height, { toValue: to, duration, easing: Easing.bezier(0.25, 0.1, 0.25, 1), useNativeDriver: false }).start();
    };
    const change = Keyboard.addListener('keyboardWillChangeFrame', (event) => {
      const { screenY, height: size } = event.endCoordinates;
      const window = Dimensions.get('window').height;
      // A keyboard that floats or is split does not sit on the bottom edge: the text keeps all its room.
      move(screenY + size >= window - 1 ? Math.max(0, window - screenY) : 0, event.duration ?? 250);
    });
    const hide = Keyboard.addListener('keyboardWillHide', (event) => move(0, event.duration ?? 250));
    return () => {
      change.remove();
      hide.remove();
    };
  }, [height]);
  return { height, shown };
}

/** `.vv-st`: the state's dot, 9 points with a 1.5 point ring; half filled for a draft and filled for a published part. */
function StateDot({ status }: { status: PartStatus }) {
  const p = usePalette();
  const fill = status === 'published' ? 'full' : status === 'draft' ? 'half' : 'none';
  return (
    <View
      style={{ width: 9, height: 9, borderRadius: 4.5, borderWidth: 1.5, borderColor: p.ink3, overflow: 'hidden', flexDirection: 'row', backgroundColor: fill === 'full' ? p.ink3 : 'transparent' }}
    >
      {fill === 'half' ? <View style={{ width: 3, height: 9, backgroundColor: p.ink3 }} /> : null}
    </View>
  );
}

/** `.vm-ptitle`: the part's name in Literata, 26 over 32. */
export function PartTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text testID="write-title" accessibilityRole="header" style={[prose(), { marginTop: 4, marginBottom: 2, fontSize: 26, lineHeight: 32, color: p.ink }]}>
      {children}
    </Text>
  );
}

/** `.vm-meta`: the state, the words and how long it reads, and «Guardado» at the far end. */
export function MetaLine({ status, line, save }: { status: PartStatus; line: string; save: SaveState }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginTop: 2, marginBottom: 14 }}>
      <StateDot status={status} />
      <Text testID="write-meta" numberOfLines={1} style={{ flexShrink: 1, fontSize: 13, color: p.ink3 }}>
        {line}
      </Text>
      <Text testID="write-state" accessibilityLiveRegion="polite" style={{ marginLeft: 'auto', fontSize: 13, color: p.ink3 }}>
        {saveStateWord(save)}
      </Text>
    </View>
  );
}

export interface PrepareCard {
  /** What the folded line says after «Preparar ·». */
  readonly folded: string;
  /** The unfolded lines, one for each of the plan, who comes out and what to practise. */
  readonly lines: readonly string[];
}

/** `.vm-prep`: «Preparar · …» folded in one line; a press unfolds the three parts under it. */
export function PrepareLine({ card }: { card: PrepareCard }) {
  const p = usePalette();
  const [open, setOpen] = useState(false);
  return (
    <View testID="write-prepare" style={{ marginBottom: 16, borderRadius: 10, backgroundColor: p.mossWash }}>
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={`Preparar, ${card.folded}`}
        accessibilityHint={open ? write.prepare.fold : write.prepare.unfold}
        accessibilityState={{ expanded: open }}
        onPress={() => setOpen(!open)}
        style={{ minHeight: 40, paddingHorizontal: 12, flexDirection: 'row', alignItems: 'center', gap: 8 }}
      >
        <Icon name="compass" size={16} color={p.moss} />
        <Text numberOfLines={1} style={{ flex: 1, fontSize: 14, color: p.ink2 }}>
          <Text style={{ fontWeight: '600', color: p.ink }}>Preparar</Text>
          {` · ${card.folded}`}
        </Text>
        <Icon name={open ? 'chevron-up' : 'chevron-down'} size={16} color={p.ink2} />
      </Pressable>
      {open ? (
        <View style={{ paddingHorizontal: 12, paddingBottom: 10, gap: 4 }}>
          {card.lines.map((line) => (
            <Text key={line} style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>
              {line}
            </Text>
          ))}
        </View>
      ) : null}
    </View>
  );
}

const TOOLS: readonly { id: ToolId; icon: string; label: string }[] = [
  { id: 'mention', icon: 'at-sign', label: write.tools.mention },
  { id: 'comment', icon: 'message-square-plus', label: write.tools.comment },
  { id: 'dictate', icon: 'mic', label: write.tools.dictate },
  { id: 'ai', icon: 'sparkles', label: write.tools.ai },
  { id: 'check', icon: 'list-checks', label: write.tools.check },
];

/**
 * `.vm-bar`: the five tools under the text, 10 point labels over 22 point icons, on the panel colour. It sits on the keyboard when the
 * keyboard is up, with 6 points under the labels, and on the home indicator when it is not. A tool that cannot act now is drawn dimmed:
 * the AI waits for the Mac, and the tools that write wait while a published part is locked.
 */
export function Toolbar({ keyboard, states, onTool }: { keyboard: boolean; states: Readonly<Record<ToolId, ToolState>>; onTool: (tool: ToolId) => void }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <View
      testID="write-toolbar"
      accessibilityRole="toolbar"
      accessibilityLabel={write.toolbar}
      style={{
        flexDirection: 'row',
        justifyContent: 'space-between',
        paddingTop: 6,
        paddingHorizontal: 10,
        paddingBottom: keyboard ? 6 : Math.max(insets.bottom, 6),
        borderTopWidth: 1,
        borderTopColor: p.line,
        backgroundColor: p.panel,
      }}
    >
      {TOOLS.map((tool) => {
        const ready = states[tool.id] === 'ready';
        return (
          <Pressable
            key={tool.id}
            testID={`tool-${tool.icon}`}
            accessibilityRole="button"
            accessibilityLabel={tool.label}
            accessibilityState={{ disabled: !ready }}
            disabled={!ready}
            // The keyboard stays up while a tool is pressed: the text keeps its caret and its selection.
            onPress={() => onTool(tool.id)}
            style={{ minWidth: 56, alignItems: 'center', gap: 1, paddingVertical: 4, opacity: ready ? 1 : 0.4 }}
          >
            <Icon name={tool.icon} size={22} color={p.ink2} />
            <Text style={{ fontSize: 10, fontWeight: '500', color: p.ink2 }}>{tool.label}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

/** `.vt-bar`: the iPad's bar over the text: where the part is, its name and its actions, which wait for their waves. */
export function WideBar({ crumb, title, checkReady, panelOpen, onCheck, onPanel, onDraft }: { crumb: string | null; title: string; checkReady: boolean; panelOpen: boolean; onCheck: () => void; onPanel: () => void; onDraft: () => void }) {
  const p = usePalette();
  return (
    <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
      {crumb ? (
        <Text numberOfLines={1} style={{ paddingLeft: 8, fontSize: 15, color: p.ink3 }}>
          {`${crumb} /`}
        </Text>
      ) : null}
      <Text numberOfLines={1} style={{ flexShrink: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>
        {title}
      </Text>
      <View style={{ flex: 1 }} />
      <KiButton variant="quaternary" size="sm" disabled={!checkReady} onClick={onCheck} start={<KiIcon name="list-checks" />} testID="bar-check">
        {write.bar.check}
      </KiButton>
      <KiButton variant="quaternary" size="sm" disabled={!checkReady} onClick={onDraft} start={<KiIcon name="sparkles" />} testID="bar-draft">
        {write.bar.draft}
      </KiButton>
      <Pressable
        testID="bar-panel"
        accessibilityRole="button"
        accessibilityLabel={write.bar.panel}
        accessibilityState={{ selected: panelOpen }}
        onPress={onPanel}
        // `.vm-ib`: the board draws the open column with the bare icon, never a filled circle.
        style={{ width: 44, height: 44, borderRadius: 22, alignItems: 'center', justifyContent: 'center' }}
      >
        <Icon name="panel-right" size={22} color={p.moss} />
      </Pressable>
    </View>
  );
}
