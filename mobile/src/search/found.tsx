// The words of the result she opened, marked where they are read (E91). The mark is drawn over the text; nothing is added to it.
import { useEffect, useRef, type ReactNode } from 'react';
import { Text, View, type TextStyle } from 'react-native';
import type { SearchRange, SearchResult } from '@engine/bindings';

import { piecesOf } from '@ui/rules/search';
import { contextLine } from '@ui/rules/search-faces';
import { useTrip } from '../lib/search-context';
import { usePalette, useScheme, withAlpha } from '../theme/palette';
import { prose } from '../ui/kit';

export function useHitStyle(): TextStyle {
  const p = usePalette();
  const dark = useScheme() === 'dark';
  return { backgroundColor: withAlpha(p.mossRgb, dark ? 0.38 : 0.2), fontWeight: '600' };
}

/** `text` with the ranges marked, as runs inside the `Text` that draws it. */
export function Hits({ text, matches }: { text: string; matches: readonly SearchRange[] }) {
  const hit = useHitStyle();
  return (
    <>
      {piecesOf(text, matches).map((piece, index) => (
        <Text key={index} style={piece.hit ? hit : undefined}>
          {piece.text}
        </Text>
      ))}
    </>
  );
}

/** The ranges of `text` to mark, when `here` says it is the place a result took her to and its sentence is in it. */
export function useMarked(text: string, here: (result: SearchResult) => boolean): readonly SearchRange[] {
  const trip = useTrip(here);
  const at = trip ? text.indexOf(trip.text) : -1;
  return trip && at >= 0 ? trip.matches.map(({ start, end }) => ({ start: start + at, end: end + at })) : [];
}

/** The same text to draw, with its words marked when a result took her to it: the string itself otherwise. */
export function useFound(text: string, here: (result: SearchResult) => boolean): ReactNode {
  const matches = useMarked(text, here);
  return matches.length ? <Hits text={text} matches={matches} /> : text;
}

/** Text of a place a result may have taken her to. */
export function Found({ text, here }: { text: string; here: (result: SearchResult) => boolean }) {
  return useFound(text, here);
}

/** Whether a result is in this entry of the Cuaderno, or among the entries of this kind. */
export const inEntry = (id: string) => (result: SearchResult): boolean => result.place.area === 'notebook' && result.place.entryId === id;
export const inEntries = (kind: string) => (result: SearchResult): boolean => result.place.area === 'notebook' && result.place.entryKind === kind;

/** Calls `pick` with the entry a result took her to, on a page that was already open. */
export function useFoundEntry(kind: string, pick: (id: string) => void): void {
  const trip = useTrip(inEntries(kind));
  const id = trip?.place.area === 'notebook' ? trip.place.entryId : null;
  const latest = useRef(pick);
  latest.current = pick;
  useEffect(() => {
    if (id) latest.current(id);
  }, [id, trip]);
}

/** The sentence of a result that the page of its place does not draw: between the one before and the one after. */
export function FoundSentence({ result }: { result: SearchResult }) {
  const p = usePalette();
  const around = [prose(false), { fontSize: 16, lineHeight: 25, color: p.ink2 }];
  return (
    <View testID="found-sentence" style={{ marginBottom: 6, paddingVertical: 12, paddingHorizontal: 16, gap: 6, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      {result.before ? <Text style={around}>{contextLine(result.before)}</Text> : null}
      <Text style={[around, { color: p.ink }]}>
        <Hits text={result.text} matches={result.matches} />
      </Text>
      {result.after ? <Text style={around}>{contextLine(result.after)}</Text> : null}
    </View>
  );
}
