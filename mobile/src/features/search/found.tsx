// The words of the result she opened, marked where they are read (E91). The mark is drawn over the text; nothing is added to it.
import { useEffect, useRef, type ReactNode } from 'react';
import { Text, View, type TextStyle } from 'react-native';
import type { SearchRange, SearchResult } from '@engine/bindings';

import { piecesOf } from '@ui/rules/search/search';
import { contextLine } from '@ui/rules/search/search-faces';
import { useTrip } from './search-context';
import { usePalette, useScheme, withAlpha } from '../../theme/palette';
import { PROSE_FONT_SEMIBOLD } from '../../theme/vivarium-theme';
import { prose } from '../../ui/kit';

export function useHitStyle(onAccent = false): TextStyle {
  const p = usePalette();
  const dark = useScheme() === 'dark';
  // On her green bubble the moss would not be seen: the mark lightens the ground, or darkens it under dark letters.
  const rgb = onAccent ? (dark ? '0, 0, 0' : '255, 255, 255') : p.mossRgb;
  return { backgroundColor: withAlpha(rgb, onAccent ? 0.24 : dark ? 0.38 : 0.2), fontWeight: '600' };
}

/** `text` with the ranges marked, as runs inside the `Text` that draws it. */
export function Hits({ text, matches, onAccent, serif }: { text: string; matches: readonly SearchRange[]; onAccent?: boolean; /** In Literata, whose weights are faces of their own. */ serif?: boolean }) {
  const drawn = useHitStyle(onAccent);
  const hit = serif ? { backgroundColor: drawn.backgroundColor, fontFamily: PROSE_FONT_SEMIBOLD } : drawn;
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
export function useFound(text: string, here: (result: SearchResult) => boolean, onAccent?: boolean, serif?: boolean): ReactNode {
  const matches = useMarked(text, here);
  return matches.length ? <Hits text={text} matches={matches} onAccent={onAccent} serif={serif} /> : text;
}

/** Text of a place a result may have taken her to. */
export function Found({ text, here, serif }: { text: string; here: (result: SearchResult) => boolean; serif?: boolean }) {
  return useFound(text, here, false, serif);
}

/** Whether a result is in this entry of the Cuaderno, or among the entries of this kind. */
export const inEntry = (id: string) => (result: SearchResult): boolean => result.place.area === 'notebook' && result.place.entryId === id;
export const inEntries = (kind: string) => (result: SearchResult): boolean => result.place.area === 'notebook' && result.place.entryKind === kind;

/** Whether a result is in an entry that the roots' own view keeps. */
export const inKnowledge = (result: SearchResult): boolean => result.place.area === 'notebook' && result.place.inRoots;

/** The entry a result took her to on a page that lists none of them: its title, and the sentence when it is not the title. */
export function FoundUnlisted() {
  const p = usePalette();
  const trip = useTrip(inKnowledge);
  if (trip?.place.area !== 'notebook') return null;
  return (
    <View testID="found-unlisted" style={{ gap: 6 }}>
      {trip.at.kind === 'title' ? null : <Text accessibilityRole="header" style={{ fontSize: 16, fontWeight: '600', color: p.ink }}>{trip.place.title}</Text>}
      <FoundSentence result={trip} />
    </View>
  );
}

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
        <Hits serif text={result.text} matches={result.matches} />
      </Text>
      {result.after ? <Text style={around}>{contextLine(result.after)}</Text> : null}
    </View>
  );
}

/** The sentence card for a result whose sentence is in none of the texts the page draws of that place. */
export function FoundElsewhere({ here, drawn }: { here: (result: SearchResult) => boolean; drawn: readonly string[] }) {
  const trip = useTrip(here);
  return trip && !drawn.some((text) => text.includes(trip.text)) ? <FoundSentence result={trip} /> : null;
}
