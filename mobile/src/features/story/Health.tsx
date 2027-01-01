// Salud (P15): what the project asks to have put right, in a sheet over the page that opened it. It shows only what asks for a fix,
// in one quiet dot and never in red, and it reads the work's files and index as the Mac does. The fixes the phone can make are the
// engine's own: the owner of a repeated alias, and the index read again.
import { useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { useRead } from '../../space/use-read';
import { useWork } from '../../space/use-work';
import { healthRows, healthMeta, healthTitle, parseHealth, type Fix, type HealthRow } from './health-model';
import { healthCopy } from '../../copy/notebook-copy';
import { shellFor } from '../../platform/layout';
import { usePalette, withAlpha } from '../../theme/palette';
import { Btn, Foot, Group, IconButton } from '../../ui/kit';
import { RowsGaps } from '../../ui/skeletons';
import { es, fill } from '@ui/copy/es';
import { AppModal } from '../../ui/modal';
import { useInsets } from '../../ui/insets';

/** The rows of the tree she is in, read through the bridge. */
export function useHealth() {
  const { space, work } = useWork();
  const id = work?.id;
  const title = work?.title;
  const read = useRead(() => (space && id !== undefined && title !== undefined ? healthRows(parseHealth(space.projectHealth(id)), title) : undefined), [space, id, title]);
  return { rows: read.value, failed: read.failed, reload: read.reload, meta: read.value ? healthMeta(read.value.length) : undefined };
}

/** The sheet for a page that only opens it: the project is read for its health once it is drawn. */
export function HealthAsked({ onClose }: { onClose: () => void }) {
  return <HealthSheet visible onClose={onClose} health={useHealth()} />;
}

/** `.vm-row` of a warning: the dot, its words and, when the phone can put it right, its button. */
function Warning({ row, first, onFix }: { row: HealthRow; first: boolean; onFix: (fix: Fix, choice?: string) => void }) {
  const p = usePalette();
  const [asking, setAsking] = useState(false);
  const fix = row.fix;
  return (
    <View testID={`health-${row.key}`}>
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      <View style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12 }}>
        <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p.warn }} />
        <Text style={{ flex: 1, fontSize: 17, lineHeight: 22, color: p.ink }}>{row.text}</Text>
      </View>
      {fix ? (
        <View style={{ paddingHorizontal: 16, paddingBottom: 12, paddingLeft: 36, flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
          {fix.kind === 'rebuild' ? (
            <Btn small variant="secondary" label={es.health.rebuild} onPress={() => onFix(fix)} />
          ) : asking ? (
            fix.choices.map((choice) => (
              <Btn key={choice.rootId} small variant="secondary" label={fill(es.health.rows.aliasKeep, { root: choice.root })} onPress={() => onFix(fix, choice.rootId)} />
            ))
          ) : (
            <Btn small label={healthCopy.choose} onPress={() => setAsking(true)} testID="health-choose" />
          )}
        </View>
      ) : null}
    </View>
  );
}

/** The sheet itself: a handle, «Salud · 1 aviso» and the way to close it, then the note and the warnings. */
/** `health` is what `useHealth` read, so the row that opens the sheet and the sheet read the project once. */
export function HealthSheet({ visible, onClose, health }: { visible: boolean; onClose: () => void; health: ReturnType<typeof useHealth> }) {
  const p = usePalette();
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const insets = useInsets();
  const { space, work } = useWork();
  const { rows, failed, reload } = health;
  const fix = (kind: Fix, choice?: string) => {
    if (!space || !work) return;
    try {
      if (kind.kind === 'alias' && choice) space.resolveAlias(work.id, kind.alias, choice);
      if (kind.kind === 'rebuild') space.rebuildIndex(work.id);
    } finally {
      reload();
    }
  };
  const title = rows && rows.length > 0 ? healthTitle(rows.length) : healthCopy.title;
  const list = (
    <>
      <Foot style={{ marginTop: 0, marginHorizontal: 4, marginBottom: 10 }}>{healthCopy.note}</Foot>
      {rows && rows.length > 0 ? (
        <Group>
          {rows.map((row, at) => (
            <Warning key={row.key} row={row} first={at === 0} onFix={fix} />
          ))}
        </Group>
      ) : rows ? (
        <Foot>{healthCopy.nothing}</Foot>
      ) : failed ? (
        <Foot>{healthCopy.failed}</Foot>
      ) : (
        <RowsGaps count={2} />
      )}
    </>
  );
  if (wide) {
    // `.vt-pop` of the iPad's Ajustes: 360 points and its padding beside the list of sections, over the page, on the window's colour.
    // As the board draws it there is no close button: a touch outside it closes it, as a popover does.
    return (
      <AppModal visible={visible} transparent animationType="fade" onRequestClose={onClose}>
        <Pressable accessibilityLabel={healthCopy.close} style={{ flex: 1 }} onPress={onClose} />
        <View
          testID="health-sheet"
          style={{ position: 'absolute', left: 300, top: insets.top + 126, width: 392, maxHeight: '70%', paddingVertical: 14, paddingHorizontal: 16, borderRadius: 14, backgroundColor: p.window, boxShadow: `0 0 0 1px ${withAlpha(p.shadowRgb, 0.08)}, 0 12px 32px -8px ${withAlpha(p.shadowRgb, 0.24)}` }}
        >
          <Text accessibilityRole="header" style={{ marginBottom: 10, fontSize: 17, color: p.ink }}>
            {title}
          </Text>
          <ScrollView>{list}</ScrollView>
        </View>
      </AppModal>
    );
  }
  return (
    <AppModal visible={visible} transparent animationType="slide" onRequestClose={onClose}>
      <View style={{ flex: 1, justifyContent: 'flex-end', backgroundColor: withAlpha(p.scrimRgb, 0.28) }}>
        <Pressable accessibilityLabel={healthCopy.close} style={{ flex: 1 }} onPress={onClose} />
        <View
          testID="health-sheet"
          style={{ maxHeight: '60%', backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, overflow: 'hidden', paddingBottom: Math.max(insets.bottom, 16) }}
        >
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
            <View style={{ flex: 1 }} />
            <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
              {title}
            </Text>
            <View style={{ flex: 1, alignItems: 'flex-end' }}>
              <IconButton name="x" label={healthCopy.close} onPress={onClose} color={p.moss} testID="health-close" />
            </View>
          </View>
          <ScrollView contentContainerStyle={{ paddingHorizontal: 16 }}>{list}</ScrollView>
        </View>
      </View>
    </AppModal>
  );
}
