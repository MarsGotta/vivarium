// The sheet where she chooses between her version of a text and the Mac's, or of a note both changed. It lists the paragraphs both
// changed, or the two versions of the note; nothing is chosen by itself, and she can also close it and edit the text to keep both.
import { useEffect, useState } from 'react';
import { ScrollView, Text, View } from 'react-native';
import type { NotePage } from '@engine/bindings';

import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { sync as words } from '../model/copy';
import { sheetItem, splitPath, type Names } from '../model/sync';
import { usePalette, withAlpha } from '../theme/palette';
import { Btn, Card, Eyebrow, prose } from '../ui/kit';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';

/** What the works and parts of the open space are called. A part goes with the branch it is in, as many are «Parte (I)». */
export function useNames(): Names {
  const { reading, space } = useSpace();
  return {
    noteTitle: (work, path) => {
      try {
        const page = space ? (JSON.parse(space.readNote(work, path)) as NotePage) : null;
        return page?.title || undefined;
      } catch {
        return undefined;
      }
    },
    workTitle: (id) => reading?.works.find((work) => work.id === id)?.title,
    partLabel: (work, part) => {
      const nodes = reading?.views[work]?.nodes ?? [];
      const node = nodes.find((one) => one.id === part);
      const within = node?.parentId ? nodes.find((one) => one.id === node.parentId) : undefined;
      return node && within ? `${within.label} · ${node.label}` : node?.label;
    },
  };
}

/** How long a conflict that took another's place is on screen before a press settles it: longer than a double tap. */
const SETTLE_MS = 700;

/** Whether the conflict drawn (`shown`, its identity) is one she has had in front of her: the first at once, one that replaced it a moment later. */
function useSeen(shown: string | null): boolean {
  const [seen, setSeen] = useState(shown);
  // Nothing was on screen before it, or nothing is now: there is no other conflict a press could have been meant for.
  if (seen !== shown && (seen === null || shown === null)) setSeen(shown);
  useEffect(() => {
    if (shown === seen) return;
    const timer = setTimeout(() => setSeen(shown), SETTLE_MS);
    return () => clearTimeout(timer);
  }, [shown, seen]);
  return shown === seen;
}

export function ConflictSheet() {
  const p = usePalette();
  const insets = useInsets();
  const { state, sheetOpen, closeSheet, resolve } = useSync();
  const names = useNames();
  const first = state.conflicts[0];
  const item = first ? sheetItem(first, names) : null;
  const visible = sheetOpen && item !== null;
  const seen = useSeen(visible ? JSON.stringify([item.path, item.noteId, item.stamp]) : null);
  const [refused, setRefused] = useState<string | null>(null);
  const settle = (choice: 'mine' | 'mac') => {
    if (item && seen) setRefused(resolve(item.path, choice, item.stamp, item.noteId) ? null : item.path);
  };
  return (
    <AppModal visible={visible} transparent animationType="slide" onRequestClose={closeSheet}>
      <View style={{ flex: 1, justifyContent: 'flex-end', backgroundColor: withAlpha(p.shadowRgb, 0.28) }}>
        {item ? (
          <View
            testID="sync-conflict-sheet"
            style={{ maxHeight: '85%', backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, paddingBottom: Math.max(insets.bottom, 16), paddingHorizontal: 20 }}
          >
            <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
            <Text accessibilityRole="header" style={{ marginTop: 18, fontSize: 17, fontWeight: '600', textAlign: 'center', color: p.ink }}>
              {item.title}
            </Text>
            <Text style={{ marginTop: 8, fontSize: 15, lineHeight: 21, textAlign: 'center', color: p.ink2 }}>{item.lead}</Text>
            {refused === item.path ? (
              <Text testID="sync-changed" accessibilityLiveRegion="polite" style={{ marginTop: 8, fontSize: 15, lineHeight: 21, textAlign: 'center', color: p.ink }}>
                {words.sheet.changed}
              </Text>
            ) : null}
            <ScrollView style={{ marginTop: 14 }} contentContainerStyle={{ gap: 10 }}>
              {item.note ? <Text testID="sync-binary" style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{item.note}</Text> : null}
              {item.rows.map((row) => (
                <Card key={row.key} testID={`sync-paragraph-${row.key}`}>
                  <Eyebrow>{words.sheet.mine}</Eyebrow>
                  <Text style={[prose(false), { fontSize: 16, lineHeight: 24, color: p.ink }]}>{row.mine}</Text>
                  <View style={{ height: 10 }} />
                  <Eyebrow>{words.sheet.mac}</Eyebrow>
                  <Text style={[prose(false), { fontSize: 16, lineHeight: 24, color: p.ink }]}>{row.mac}</Text>
                </Card>
              ))}
            </ScrollView>
            <Text style={{ marginTop: 12, fontSize: 13, lineHeight: 18, textAlign: 'center', color: p.ink3 }}>{item.hint}</Text>
            {!item.canKeepMac ? <Text style={{ marginTop: 6, fontSize: 13, lineHeight: 18, textAlign: 'center', color: p.ink3 }}>{words.sheet.noMac}</Text> : null}
            <View style={{ marginTop: 14, gap: 8 }}>
              <Btn wide label={words.sheet.keepMine} onPress={() => settle('mine')} testID="sync-keep-mine" />
              <Btn wide variant="secondary" disabled={!item.canKeepMac} label={words.sheet.keepMac} onPress={() => settle('mac')} testID="sync-keep-mac" />
              <Btn wide variant="quiet" label={words.sheet.close} onPress={closeSheet} testID="sync-close" />
            </View>
          </View>
        ) : null}
      </View>
    </AppModal>
  );
}

export { splitPath };
