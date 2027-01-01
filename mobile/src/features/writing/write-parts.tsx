// The pieces of the writing screen that the boards `iPhoneEscribir` and `iPadEscribir` draw around the text: the meta line, the
// folded Preparar line, the toolbar under the text and the notice of a file that changed on disk. Sizes and colours are the boards'.
import { useLaunchStep } from '../../platform/launch-step';
import { useState, type ReactNode } from 'react';
import { Pressable, Text, View } from 'react-native';

import { agree, es } from '@ui/copy/es';
import type { Gender } from '@engine/bindings';
import { notes } from '@ui/copy/notes';
import { protectedLine } from '@ui/rules/writing/lock';

import { useLate } from '../../platform/use-wait';
import { write } from '../../copy/copy';
import { saveStateWord } from './part';
import { type SaveState } from '../../space/part';
import { type PartStatus } from '../../space/part';
import type { ToolId, ToolState } from './toolbar';
import type { PartBar } from '../../platform/layout';
import { SAVING_AFTER } from '../../platform/waits';
import { BarButton, WideBar } from '../../shell/bar';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Btn, IconButton, prose } from '../../ui/kit';
import { useInsets } from '../../ui/insets';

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

/** Under the meta line while the folder does not take her text: it is tried again by itself, and at once when she asks. */
export function NotSavedLine({ retry }: { retry: () => void }) {
  const p = usePalette();
  return (
    <View testID="not-saved" accessibilityRole="alert" style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', columnGap: 8, marginTop: -6, marginBottom: 10 }}>
      <Text style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, color: p.ink2 }}>{notes.failed}</Text>
      <Pressable testID="save-again" accessibilityRole="button" onPress={retry} style={{ minHeight: 44, justifyContent: 'center' }}>
        <Text style={{ fontSize: 13, fontWeight: '600', color: p.moss }}>{notes.retry}</Text>
      </Pressable>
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
        accessibilityLabel={`${es.prepare.title}, ${card.folded}`}
        accessibilityHint={open ? write.prepare.fold : write.prepare.unfold}
        accessibilityState={{ expanded: open }}
        onPress={() => setOpen(!open)}
        style={{ minHeight: 40, paddingHorizontal: 12, flexDirection: 'row', alignItems: 'center', gap: 8 }}
      >
        <Icon name="compass" size={16} color={p.moss} />
        <Text numberOfLines={1} style={{ flex: 1, fontSize: 14, color: p.ink2 }}>
          <Text style={{ fontWeight: '600', color: p.ink }}>{es.prepare.title}</Text>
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
  /** The gender of the noun of the part's level, for what publishing it is called. */
  readonly gender?: Gender;
  /** «Aprobar el …», always in sight on a draft of a work that comes out together. */
  readonly approve?: { readonly label: string; readonly press: () => void } | undefined;
  /** How many actions have left the bar so that the name stays on one line, and the call for one more (`useBarFit`). */
  readonly dropped?: number;
  readonly onTight?: (() => void) | undefined;
}

/** The iPad's bar over the text: where the part is, its name and what can be done with it. */
export function WriteBar({ crumb, title, reviewReady, room, panelOpen, onReview, onMore, onPanel, onDraft, onPublish, gender = 'feminine', approve, dropped = 0, onTight }: WriteBarProps) {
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
      {room.publish && onPublish ? <Btn small label={agree(es.norm.mark, gender)} disabled={!reviewReady} onPress={onPublish} testID="bar-publish" /> : null}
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
