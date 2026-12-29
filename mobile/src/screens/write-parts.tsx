// The pieces of the writing screen that the boards `iPhoneEscribir` and `iPadEscribir` draw around the text: the meta line, the
// folded Preparar line, the toolbar under the text and the notice of a file that changed on disk. Sizes and colours are the boards'.
import { useLaunchStep } from '../lib/launch-step';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Animated, Dimensions, Easing, Keyboard, Platform, Pressable, Text, View } from 'react-native';

import { es } from '@ui/copy/es';
import { protectedLine } from '@ui/rules/lock';

import { useLate } from '../lib/use-wait';
import { write } from '../model/copy';
import { saveStateWord, type PartStatus, type SaveState } from '../model/part';
import type { ToolId, ToolState } from '../model/toolbar';
import type { PartBar } from '../model/layout';
import { SAVING_AFTER } from '../model/waits';
import { BarButton, WideBar } from '../shell/bar';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Btn, IconButton, prose } from '../ui/kit';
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

/** `.vm-ptitle`: the part's name in Literata, 26 over 32. */
export function PartTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text testID="write-title" accessibilityRole="header" style={[prose(true, 26), { marginTop: 4, marginBottom: 2, fontSize: 26, lineHeight: 32, color: p.ink }]}>
      {children}
    </Text>
  );
}

/** `.vm-meta`: the state in a pill, how long it reads, its number, who narrates and the planned day, and «Guardado» at the far end; «Guardando…» only when a save takes over a second. */
export function MetaLine({ state, line, save, saving }: { state: string | null; line: string; save: SaveState; saving: boolean }) {
  const p = usePalette();
  const slow = useLate(saving, SAVING_AFTER);
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 8, marginTop: 2, marginBottom: 14 }}>
      {state ? (
        <View testID="write-badge" style={{ paddingHorizontal: 8, paddingVertical: 2, borderRadius: 6, borderWidth: 1, borderColor: p.line2, backgroundColor: p.sunk }}>
          <Text style={{ fontSize: 12, fontWeight: '600', color: p.ink2 }}>{state}</Text>
        </View>
      ) : null}
      <Text testID="write-meta" style={{ flexShrink: 1, fontSize: 13, color: p.ink3 }}>
        {line}
      </Text>
      <Text testID="write-state" accessibilityLiveRegion="polite" style={{ marginLeft: 'auto', fontSize: 13, color: p.ink3 }}>
        {slow ? es.waits.saving : saveStateWord(save)}
      </Text>
    </View>
  );
}

/** The line under the title of a locked text (`LockNotice` on the Mac): it changes only when she asks, and the ask is written
 * down. `unlock` answers whether it was. */
export function LockLine({ status, unlock }: { status: PartStatus; unlock: () => Promise<boolean> }) {
  const p = usePalette();
  const [failed, setFailed] = useState(false);
  const sentence = protectedLine(status === 'none' ? null : status);
  if (!sentence) return null;
  return (
    <View testID="lock-line" accessibilityLabel={es.lock.region} style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', columnGap: 8, marginTop: -6, marginBottom: 10 }}>
      <Icon name="lock" size={14} color={p.ink3} />
      <Text style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, color: p.ink2 }}>{failed ? es.lock.failed : sentence}</Text>
      <Pressable testID="unlock" accessibilityRole="button" onPress={() => void unlock().then((done) => setFailed(!done))} style={{ minHeight: 44, justifyContent: 'center' }}>
        <Text style={{ fontSize: 13, fontWeight: '600', color: p.moss }}>{es.lock.unlock}</Text>
      </Pressable>
    </View>
  );
}

export interface PrepareCard {
  /** What the folded line says after «Preparar ·». */
  readonly folded: string;
  /** The unfolded lines, one for each of the plan, who comes out and what to practise. */
  readonly lines: readonly string[];
  /** Under the plan, as on the Mac: what is found out around the part, read once the card is open. */
  readonly more?: ReactNode;
  /** What follows it: who comes out and what to practise. */
  readonly after?: readonly string[];
}

/** `.vm-prep`: «Preparar · …» folded in one line; a press unfolds the three parts under it. */
export function PrepareLine({ card }: { card: PrepareCard }) {
  const p = usePalette();
  const [open, setOpen] = useState(false);
  useLaunchStep('prepare', () => setOpen(true));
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
          {card.more}
          {card.after?.map((line) => (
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
  { id: 'insert', icon: 'plus', label: write.tools.insert },
  { id: 'comment', icon: 'message-square-plus', label: write.tools.comment },
  { id: 'dictate', icon: 'mic', label: write.tools.dictate },
  { id: 'ai', icon: 'sparkles', label: write.tools.ai },
  { id: 'review', icon: 'list-checks', label: write.tools.review },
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
            <Text numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ fontSize: 10, fontWeight: '500', color: p.ink2 }}>{tool.label}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

interface WriteBarProps {
  readonly crumb: string | null;
  readonly title: string;
  readonly reviewReady: boolean;
  /** What the bar has room for, with what is open at the right. */
  readonly room: PartBar;
  /** Whether that column is the chat and comments, which the button at the end opens and closes. */
  readonly panelOpen: boolean;
  readonly onReview: () => void;
  /** «⋯»: publishing and the close of its cycle. */
  readonly onMore: () => void;
  readonly onPanel: () => void;
  readonly onDraft: () => void;
  /** «Marcar como publicada», for a part that may be and is not yet; undefined otherwise. */
  readonly onPublish?: (() => void) | undefined;
  /** «Aprobar el …», always in sight on a draft of a work that comes out together. */
  readonly approve?: { readonly label: string; readonly press: () => void } | undefined;
  /** How many actions have left the bar so that the name stays on one line, and the call for one more (`useBarFit`). */
  readonly dropped?: number;
  readonly onTight?: (() => void) | undefined;
}

/** The iPad's bar over the text: where the part is, its name and what can be done with it. */
export function WriteBar({ crumb, title, reviewReady, room, panelOpen, onReview, onMore, onPanel, onDraft, onPublish, approve, dropped = 0, onTight }: WriteBarProps) {
  const p = usePalette();
  return (
    <WideBar crumb={crumb} title={title} iconPlaces words={room.words} panel={panelOpen} onTight={onTight}>
      {room.tools === false ? null : (
        <>
          {dropped < 2 ? <BarButton label={write.bar.review} icon="list-checks" disabled={!reviewReady} onPress={onReview} testID="bar-review" /> : null}
          {dropped < 1 ? <BarButton label={write.bar.draft} icon="sparkles" disabled={!reviewReady} onPress={onDraft} testID="bar-draft" /> : null}
        </>
      )}
      {approve && room.approve && dropped < 3 ? <Btn small label={approve.label} disabled={!reviewReady} onPress={approve.press} testID="bar-approve" /> : null}
      {approve && !(room.approve && dropped < 3) ? <IconButton name="check" label={approve.label} disabled={!reviewReady} onPress={approve.press} testID="bar-approve" /> : null}
      {room.publish && onPublish ? <Btn small label={es.norm.mark} disabled={!reviewReady} onPress={onPublish} testID="bar-publish" /> : null}
      <IconButton name="ellipsis" label={write.more} disabled={!reviewReady} onPress={onMore} testID="bar-more" />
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
    </WideBar>
  );
}
