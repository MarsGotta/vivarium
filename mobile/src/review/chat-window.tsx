// The chat at the whole screen of the iPad (E82, iPadChatPantalla): the panel's own conversation in the middle, and the work's
// conversations beside it, searched and grouped by day. It is the same controller and the same place to write, so nothing is lost
// on the way there or back.
import { type ComponentRef, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { KeyboardAvoidingView, Platform, Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import { es, fill } from '@ui/copy/es';

import { groupedByAge, lastWords, speakingOf } from '../../../ui/src/rules/conversations';
import { conversationRows } from '../model/ai';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { useInsets } from '../ui/insets';
import { IconButton } from '../ui/kit';
import { TextAction } from '../ui/board';
import { AppModal } from '../ui/modal';
import { ChatBody } from './chat';
import type { ChatPlace } from './chat-place';
import type { ChatController, Quoted } from './use-chat';

const copy = es.chat.whole;
const COLUMN = 264;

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

function List({ chat, onFold, onSearch }: { chat: ChatController; onFold: () => void; onSearch?: ((words?: string) => void) | undefined }) {
  const p = usePalette();
  const [query, setQuery] = useState('');
  const rows = useMemo(() => conversationRows(chat.conversations), [chat.conversations]);
  const groups = groupedByAge(speakingOf(rows, query), Math.floor(Date.now() / 1000));
  return (
    <View testID="chat-list" style={{ width: COLUMN, backgroundColor: p.window, borderRightWidth: 1, borderRightColor: p.line, paddingHorizontal: 10, paddingTop: 4 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 44, paddingLeft: 8 }}>
        <Text accessibilityRole="header" style={{ flex: 1, fontSize: 13, fontWeight: '600', color: p.ink }}>{copy.conversations}</Text>
        <IconButton name="plus" label={es.chat.newTitle} onPress={() => chat.pick(null)} disabled={chat.running} testID="chat-new" />
        <IconButton name="panel-left" label={copy.fold} onPress={onFold} testID="chat-fold" />
      </View>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8, minHeight: 44, paddingHorizontal: 10, borderRadius: 8, backgroundColor: p.sunk }}>
        <Icon name="search" size={15} color={p.ink3} />
        <TextInput
          testID="chat-search"
          accessibilityLabel={copy.searchLabel}
          placeholder={copy.search}
          placeholderTextColor={p.ink3}
          value={query}
          onChangeText={setQuery}
          autoCorrect={false}
          autoCapitalize="none"
          style={{ flex: 1, fontSize: 14, color: p.ink }}
        />
      </View>
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingBottom: 24 }}>
        {groups.map((group) => (
          <View key={group.age ?? 'kept'}>
            {group.age ? <Text accessibilityRole="header" style={{ marginTop: 14, marginHorizontal: 10, marginBottom: 4, fontSize: 12, fontWeight: '600', color: p.ink3 }}>{copy.ages[group.age]}</Text> : <View style={{ height: 8 }} />}
            {group.rows.map((row) => {
              const on = row.id === chat.current?.id;
              return (
                <Pressable
                  key={row.id}
                  testID={`conversation-${row.id}`}
                  accessibilityRole="button"
                  accessibilityState={{ selected: on }}
                  accessibilityLabel={row.title}
                  onPress={() => chat.pick(row)}
                  style={{ minHeight: 44, justifyContent: 'center', paddingVertical: 7, paddingHorizontal: 10, borderRadius: 8, backgroundColor: on ? p.mossTint : 'transparent' }}
                >
                  <Text numberOfLines={1} style={{ fontSize: 13, lineHeight: 18, fontWeight: on ? '600' : '400', color: on ? p.mossInk : p.ink }}>{row.title}</Text>
                  <Text numberOfLines={1} style={{ fontSize: 12, lineHeight: 18, color: p.ink3 }}>{lastWords(row)}</Text>
                </Pressable>
              );
            })}
          </View>
        ))}
        {query.trim() && groups.length === 0 ? (
          <View style={{ paddingHorizontal: 10 }}>
            <Text accessibilityLiveRegion="polite" style={{ paddingTop: 10, fontSize: 13, color: p.ink3 }}>{fill(copy.none, { words: query.trim() })}</Text>
            {onSearch ? <TextAction label={es.search.heading} onPress={() => onSearch(query.trim())} testID="chat-search-everywhere" /> : null}
          </View>
        ) : null}
      </ScrollView>
    </View>
  );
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
  readonly onDraft?: () => void;
  readonly prefill: string | null;
  readonly onBack: () => void;
  /** «Mapa» and «Métricas», in the bar. */
  readonly pages: readonly { readonly label: string; readonly icon: string; readonly open: () => void }[];
  /** The search of the whole work: with the words she looked for in the list, or as she left it. */
  readonly onSearch?: (words?: string) => void;
}

export function WholeChat({ chat, space, place, hold, part, quoted, onClearQuote, onDraft, prefill, onBack, pages, onSearch }: WholeChatProps) {
  const p = usePalette();
  const insets = useInsets();
  const [beside, setBeside] = useBeside(space);
  const scroll = useRef<ComponentRef<typeof ScrollView>>(null);
  const list = useMemo(
    () => place.list((y) => scroll.current?.scrollTo({ y, animated: false }), () => scroll.current?.scrollToEnd({ animated: false })),
    // Another conversation is another list.
    [place, chat.current?.id], // eslint-disable-line react-hooks/exhaustive-deps
  );
  const { load } = chat;
  const reload = useCallback(() => void load(), [load]);
  // A conversation started here joins the list once its answer is in.
  useEffect(reload, [reload, chat.running]);
  const title = chat.current?.title ?? copy.welcome;
  return (
    <AppModal visible animationType="fade" onRequestClose={onBack}>
      <View testID="chat-window" accessibilityViewIsModal onAccessibilityEscape={onBack} style={{ flex: 1, backgroundColor: p.paper, paddingTop: insets.top }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 50, paddingHorizontal: 8, gap: 4, borderBottomWidth: 1, borderBottomColor: p.line }}>
          <IconButton name="chevron-left" label={copy.back} onPress={onBack} testID="chat-window-close" />
          <Text accessibilityRole="header" style={{ flex: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>Chat</Text>
          {onSearch ? <IconButton name="search" label={es.search.heading} onPress={() => onSearch()} testID="chat-open-search" /> : null}
          {pages.map((page) => (
            <Pressable key={page.label} accessibilityRole="button" accessibilityLabel={page.label} onPress={page.open} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 6, paddingHorizontal: 12 }}>
              <Icon name={page.icon} size={16} color={p.ink2} />
              <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink2 }}>{page.label}</Text>
            </Pressable>
          ))}
        </View>
        <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} style={{ flex: 1, flexDirection: 'row' }}>
          {beside ? <List chat={chat} onFold={() => setBeside(false)} onSearch={onSearch} /> : null}
          <View style={{ flex: 1, minWidth: 0 }}>
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 52, paddingHorizontal: 14 }}>
              {beside ? null : <IconButton name="panel-left" label={copy.unfold} onPress={() => setBeside(true)} testID="chat-unfold" />}
              <Text numberOfLines={1} style={{ flex: 1, paddingLeft: 8, fontSize: 14, fontWeight: '600', color: p.ink }}>{title}</Text>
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
              <ChatBody chip={part ? fill(es.chat.at, { branch: part }) : null} chat={chat} quoted={quoted} onClearQuote={onClearQuote} onDraft={onDraft} prefill={prefill} hold={hold} list={list} wide />
            </ScrollView>
          </View>
        </KeyboardAvoidingView>
      </View>
    </AppModal>
  );
}
