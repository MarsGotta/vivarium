// The work's conversations, searched and grouped by day: beside the chat at the iPad's whole screen, or in its place in the panel.
import { useMemo, useState } from 'react';
import { Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import type { Conversation } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';

import { groupedByAge, lastWords, speakingOf } from '@ui/rules/team/conversations';
import { useLaunchStep } from '../../platform/launch-step';
import { conversationRows } from './ai';
import { touched } from '../../copy/copy';
import { usePalette } from '../../theme/palette';
import { TextAction } from '../../ui/board';
import { Icon } from '../../ui/Icon';
import { IconButton } from '../../ui/kit';
import type { ChatController } from './use-chat';

const copy = es.chat.whole;
const COLUMN = 264;

/** The work's conversations: beside the chat at the whole screen, or in its place in the panel (`full`). */
export function List({ chat, onFold, onSearch, onMenu, onPicked, full = false }: { chat: ChatController; onFold: () => void; onSearch?: ((words?: string) => void) | undefined; /** The menu of a conversation: her ⋯, or holding its line. */ onMenu?: (row: Conversation, at: { x: number; y: number }) => void; onPicked?: () => void; full?: boolean }) {
  const p = usePalette();
  const [query, setQuery] = useState('');
  useLaunchStep('talk-search', setQuery);
  const rows = useMemo(() => conversationRows(chat.conversations), [chat.conversations]);
  const groups = groupedByAge(speakingOf(rows, query), Math.floor(Date.now() / 1000));
  return (
    <View testID="chat-list" style={{ width: full ? '100%' : COLUMN, flexGrow: full ? 1 : 0, backgroundColor: p.window, borderRightWidth: full ? 0 : 1, borderRightColor: p.line, paddingHorizontal: full ? 0 : 10, paddingTop: 4 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 44, paddingLeft: 8 }}>
        <Text accessibilityRole="header" style={{ flex: 1, fontSize: 13, fontWeight: '600', color: p.ink }}>{copy.conversations}</Text>
        <IconButton name="plus" label={es.chat.newTitle} onPress={() => (chat.pick(null), onPicked?.())} disabled={chat.running} testID="chat-new" />
        <IconButton name={full ? 'x' : 'panel-left'} label={full ? touched.close : copy.fold} onPress={onFold} testID="chat-fold" />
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
                <View key={row.id} style={{ flexDirection: 'row', alignItems: 'center', borderRadius: 8, backgroundColor: on ? p.mossTint : 'transparent' }}>
                  <Pressable
                    testID={`conversation-${row.id}`}
                    accessibilityRole="button"
                    accessibilityState={{ selected: on }}
                    accessibilityLabel={row.pinned ? `${row.title}, ${copy.pinned}` : row.title}
                    accessibilityActions={onMenu ? [{ name: 'menu', label: es.voice.more }] : undefined}
                    onAccessibilityAction={() => onMenu?.(row, { x: COLUMN, y: 120 })}
                    onPress={() => (chat.pick(row), onPicked?.())}
                    onLongPress={onMenu ? (event) => onMenu(row, { x: event.nativeEvent.pageX, y: event.nativeEvent.pageY }) : undefined}
                    style={{ flex: 1, minHeight: 44, justifyContent: 'center', paddingVertical: 7, paddingHorizontal: 10 }}
                  >
                    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 5 }}>
                      {row.pinned ? (
                        <View accessible accessibilityLabel={copy.pinned} testID={`pinned-${row.id}`}>
                          <Icon name="pin" size={12} color={p.ink3} />
                        </View>
                      ) : null}
                      <Text numberOfLines={1} style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, fontWeight: on ? '600' : '400', color: on ? p.mossInk : p.ink }}>{row.title}</Text>
                    </View>
                    <Text numberOfLines={1} style={{ fontSize: 12, lineHeight: 18, color: p.ink3 }}>{lastWords(row)}</Text>
                  </Pressable>
                  {onMenu && on ? (
                    <Pressable testID={`conversation-more-${row.id}`} accessibilityRole="button" accessibilityLabel={es.voice.more} onPress={(event) => onMenu(row, { x: event.nativeEvent.pageX, y: event.nativeEvent.pageY })} style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}>
                      <Icon name="ellipsis" size={16} color={p.ink2} />
                    </Pressable>
                  ) : null}
                </View>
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
