// The field of the search and its chips (iPhoneBuscar, iPadBuscar).
import { useEffect, useRef, type ComponentRef } from 'react';
import { ActivityIndicator, Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import type { SearchReport } from '@engine/bindings';

import { es, fill } from '@ui/copy/es';
import { filtersOf } from '@ui/rules/search/search';
import { areaName } from '@ui/rules/search/search-faces';
import type { SearchSession, SearchState } from './search-model';
import { useWorkViews } from '../../space/use-work-views';
import { usePalette } from '../../theme/palette';
import { useWide } from '../../ui/board';
import { Icon } from '../../ui/Icon';
import '../../ui/icons';
import { IconButton } from '../../ui/kit';

const words = es.search;

export function SearchField({ session, state, focus }: { session: SearchSession; state: SearchState; focus: boolean }) {
  const p = usePalette();
  const wide = useWide();
  const input = useRef<ComponentRef<typeof TextInput>>(null);
  // An empty page is there to be written in; one that holds results comes back as she left it, without the keyboard.
  useEffect(() => {
    if (focus) input.current?.focus();
  }, [focus]);
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10, minHeight: wide ? 48 : 44, paddingLeft: wide ? 16 : 14, borderRadius: wide ? 12 : 10, backgroundColor: wide ? p.raised : p.sunk, borderWidth: wide ? 1 : 0, borderColor: p.line2 }}>
      <Icon name="search" size={17} color={p.ink3} />
      <TextInput
        ref={input}
        testID="search-field"
        accessibilityLabel={words.heading}
        placeholder={words.placeholder}
        placeholderTextColor={p.ink3}
        value={state.words}
        onChangeText={(text) => session.type(text)}
        onSubmitEditing={() => void session.enter()}
        returnKeyType="search"
        autoCorrect={false}
        autoCapitalize="none"
        spellCheck={false}
        style={{ flex: 1, paddingVertical: 10, fontSize: wide ? 16 : 17, color: p.ink }}
      />
      {state.searching ? (
        <View testID="search-busy" accessible accessibilityLabel={words.searching} style={{ width: 44, alignItems: 'center' }}>
          <ActivityIndicator color={p.ink3} />
        </View>
      ) : state.words ? (
        <IconButton name="x" label={words.empty} onPress={() => session.type('')} testID="search-empty" />
      ) : (
        <View style={{ width: 8 }} />
      )}
    </View>
  );
}

export function SearchChips({ session, state, report }: { session: SearchSession; state: SearchState; report: SearchReport }) {
  const p = usePalette();
  const wide = useWide();
  const materialName = useWorkViews().views?.materialName ?? '';
  const chips = filtersOf(report.counts, state.filter).map(({ filter, count }) => {
    const on = state.filter === filter;
    const label = fill(words.chip, { name: filter === null ? words.all : areaName(filter, materialName), count: String(count) });
    return (
      <Pressable
        key={filter ?? 'all'}
        testID={`search-chip-${filter ?? 'all'}`}
        accessibilityRole="tab"
        accessibilityLabel={label}
        accessibilityState={{ selected: on }}
        onPress={() => session.filterBy(filter)}
        hitSlop={{ top: wide ? 10 : 5, bottom: wide ? 10 : 5 }}
        style={{ minHeight: wide ? 24 : 34, justifyContent: 'center', paddingHorizontal: wide ? 9 : 13, borderRadius: 17, backgroundColor: on ? p.mossTint : p.sunk }}
      >
        <Text style={{ fontSize: wide ? 12 : 15, fontWeight: on ? '600' : '400', color: on ? p.mossInk : p.ink2 }}>{label}</Text>
      </Pressable>
    );
  });
  if (wide) return <View accessibilityRole="tablist" style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 14 }}>{chips}</View>;
  return (
    <ScrollView horizontal accessibilityRole="tablist" showsHorizontalScrollIndicator={false} style={{ marginHorizontal: -16, marginTop: 10, flexGrow: 0 }} contentContainerStyle={{ paddingHorizontal: 16, gap: 6 }}>
      {chips}
    </ScrollView>
  );
}
