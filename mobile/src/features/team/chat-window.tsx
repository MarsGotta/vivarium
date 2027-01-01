// The chat at the whole screen of the iPad (E82, iPadChatPantalla): the panel's own conversation in the middle, and the work's
// conversations beside it, searched and grouped by day. It is the same controller and the same place to write, so nothing is lost
// on the way there or back.
import { type ComponentRef, useRef, useState } from 'react';
import { KeyboardAvoidingView, Platform, Pressable, ScrollView, Text, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import type { Conversation } from '@engine/bindings';

import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { useInsets } from '../../ui/insets';
import { IconButton } from '../../ui/kit';
import { useLaunchStep } from '../../platform/launch-step';
import { ActionMenu } from '../../ui/action-menu';
import { NoticeBar } from '../../ui/board';
import { AppModal } from '../../ui/modal';
import { ChatBody } from './chat';
import { List } from './talk-list';
import type { ChatPlace } from './chat-place';
import { useTalkActions } from './talk-actions';
import type { ChatController } from './use-chat';
import type { Quoted } from '../../editor/part-ports';
import { useRemade } from '../../platform/use-remade';

const copy = es.chat.whole;
/** The space's own setting of whether the list stands beside the chat, on this device. */
export interface FoldSpace {
  conversationsBeside(next: boolean | undefined): boolean;
}

function useBeside(space: FoldSpace | null): [boolean, (next: boolean) => void] {
  const [beside, setBeside] = useState(() => {
    try {
      return space?.conversationsBeside(undefined) ?? true;
    } catch {
      return true;
    }
  });
  const choose = (next: boolean) => {
    setBeside(next);
    try {
      space?.conversationsBeside(next);
    } catch {
      // It is kept while the screen is open.
    }
  };
  return [beside, choose];
}

export interface WholeChatProps {
  readonly chat: ChatController;
  readonly space: FoldSpace | null;
  readonly place: ChatPlace;
  readonly hold: string;
  /** The open part as the line over the text names it, or none. */
  readonly part: string | null;
  readonly quoted: Quoted | null;
  readonly onClearQuote: () => void;
  readonly onSent: () => void;
  readonly onDraft?: () => void;
  readonly prefill: string | null;
  readonly onBack: () => void;
  /** «Mapa» and «Métricas», in the bar. */
  readonly pages: readonly { readonly label: string; readonly icon: string; readonly open: () => void }[];
  /** The search of the whole work: with the words she looked for in the list, or as she left it. */
  readonly onSearch?: (words?: string) => void;
}

export function WholeChat({ chat, space, place, hold, part, quoted, onClearQuote, onSent, onDraft, prefill, onBack, pages, onSearch }: WholeChatProps) {
  const p = usePalette();
  const insets = useInsets();
  const [beside, setBeside] = useBeside(space);
  const scroll = useRef<ComponentRef<typeof ScrollView>>(null);
  const list = useRemade(
    () => place.list((y) => scroll.current?.scrollTo({ y, animated: false }), () => scroll.current?.scrollToEnd({ animated: false })),
    [place],
    // Another conversation is another list.
    [chat.current?.id],
  );
  const title = chat.current?.title ?? copy.welcome;
  const own = useTalkActions(chat);
  const [menu, setMenu] = useState<{ row: Conversation; at: { x: number; y: number } } | null>(null);
  const open = (row: Conversation, at: { x: number; y: number }) => setMenu({ row, at });
  useLaunchStep('list-menu', () => chat.current && open(chat.current, { x: 300, y: 190 }), chat.current !== null);
  useLaunchStep('talk-keep', () => chat.current && void own.keep(chat.current).onPress(), chat.current !== null);
  useLaunchStep('talk-pin', () => chat.current && void own.actions(chat.current)[1]?.onPress(), chat.current !== null);
  return (
    <AppModal visible animationType="fade" onRequestClose={onBack}>
      <View testID="chat-window" accessibilityViewIsModal onAccessibilityEscape={onBack} style={{ flex: 1, backgroundColor: p.paper, paddingTop: insets.top }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 50, paddingHorizontal: 8, gap: 4, borderBottomWidth: 1, borderBottomColor: p.line }}>
          <IconButton name="chevron-left" label={copy.back} onPress={onBack} testID="chat-window-close" />
          <Text accessibilityRole="header" style={{ flex: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>{es.panel.chatTab}</Text>
          {onSearch ? <IconButton name="search" label={es.search.heading} onPress={() => onSearch()} testID="chat-open-search" /> : null}
          {pages.map((page) => (
            <Pressable key={page.label} accessibilityRole="button" accessibilityLabel={page.label} onPress={page.open} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 6, paddingHorizontal: 12 }}>
              <Icon name={page.icon} size={16} color={p.ink2} />
              <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink2 }}>{page.label}</Text>
            </Pressable>
          ))}
        </View>
        <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} style={{ flex: 1, flexDirection: 'row' }}>
          {beside ? <List chat={chat} onFold={() => setBeside(false)} onSearch={onSearch} onMenu={open} /> : null}
          <View style={{ flex: 1, minWidth: 0 }}>
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 52, paddingHorizontal: 14 }}>
              {beside ? null : <IconButton name="panel-left" label={copy.unfold} onPress={() => setBeside(true)} testID="chat-unfold" />}
              {/* The name opens what can be done with the conversation, as its chevron says (iPadChatPantalla). */}
              <Pressable
                testID="chat-more"
                accessibilityRole="button"
                accessibilityLabel={chat.current ? `${title}, ${es.voice.more}` : title}
                disabled={!chat.current}
                onPress={(event) => chat.current && open(chat.current, { x: event.nativeEvent.pageX + 260, y: event.nativeEvent.pageY })}
                style={{ flexShrink: 1, minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 6, paddingLeft: 8 }}
              >
                <Text numberOfLines={1} style={{ flexShrink: 1, fontSize: 14, fontWeight: '600', color: p.ink }}>{title}</Text>
                {chat.current ? <Icon name="chevron-down" size={16} color={p.ink3} /> : null}
              </Pressable>
              <View style={{ flex: 1 }} />
              <Pressable testID="chat-back" accessibilityRole="button" accessibilityLabel={copy.back} onPress={onBack} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 6, paddingHorizontal: 8 }}>
                <Icon name="minimize-2" size={16} color={p.ink2} />
                <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink2 }}>{copy.back}</Text>
              </Pressable>
            </View>
            <ScrollView
              ref={scroll}
              keyboardShouldPersistTaps="handled"
              scrollEventThrottle={64}
              onScroll={({ nativeEvent: e }) => list.scrolled(e.contentOffset.y, e.layoutMeasurement.height, e.contentSize.height)}
              contentContainerStyle={{ flexGrow: 1, width: '100%', maxWidth: 784, alignSelf: 'center', paddingHorizontal: 32, paddingTop: 20, paddingBottom: Math.max(insets.bottom, 16) }}
            >
              <ChatBody chip={part ? fill(es.chat.at, { branch: part }) : null} chat={chat} quoted={quoted} onClearQuote={onClearQuote} onSent={onSent} onDraft={onDraft} prefill={prefill} hold={hold} list={list} wide />
            </ScrollView>
          </View>
        </KeyboardAvoidingView>
        <NoticeBar notice={own.notice} onDone={own.hush} />
        {own.dialogs}
        {menu ? <ActionMenu at={menu.at} wide={340} actions={own.actions(menu.row).map(({ icon: _, ...action }) => action)} onClose={() => setMenu(null)} testID="talk-menu" /> : null}
      </View>
    </AppModal>
  );
}
