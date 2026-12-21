// The sheet where she chooses between her version of a text and the Mac's, or of a note both changed. It lists the paragraphs both
// changed, or the two versions of the note; nothing is chosen by itself, and she can also close it and edit the text to keep both.
import { ScrollView, Text, View } from 'react-native';

import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { sync as words } from '../model/copy';
import { sheetItem, splitPath, type Names } from '../model/sync';
import { usePalette, withAlpha } from '../theme/palette';
import { Btn, Card, Eyebrow, prose } from '../ui/kit';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';

/** What the works and parts of the open space are called, for the sheet and for the mark on a part. */
export function useNames(): Names {
  const { reading } = useSpace();
  return {
    workTitle: (id) => reading?.works.find((work) => work.id === id)?.title,
    partLabel: (work, part) => reading?.views[work]?.nodes.find((node) => node.id === part)?.label,
  };
}

export function ConflictSheet() {
  const p = usePalette();
  const insets = useInsets();
  const { state, sheetOpen, closeSheet, resolve } = useSync();
  const names = useNames();
  const first = state.conflicts[0];
  const item = first ? sheetItem(first, names) : null;
  const visible = sheetOpen && item !== null;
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
              <Btn wide label={words.sheet.keepMine} onPress={() => resolve(item.path, 'mine', item.noteId)} testID="sync-keep-mine" />
              <Btn wide variant="secondary" disabled={!item.canKeepMac} label={words.sheet.keepMac} onPress={() => resolve(item.path, 'mac', item.noteId)} testID="sync-keep-mac" />
              <Btn wide variant="quiet" label={words.sheet.close} onPress={closeSheet} testID="sync-close" />
            </View>
          </View>
        ) : null}
      </View>
    </AppModal>
  );
}

export { splitPath };
