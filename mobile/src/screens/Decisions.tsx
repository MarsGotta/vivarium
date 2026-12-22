// Decisiones (P16): what she decided about the story, and where the old version is still told. Read from the work's notebook, with
// the places the engine found; a new decision is a file the engine writes through its store.
import { router } from 'expo-router';
import { useState } from 'react';
import { Text, TextInput, View } from 'react-native';

import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { decisionRows, decisionTabs, filterDecisions, placesOf, type DecisionRow } from '../model/cuaderno';
import { decisionsCopy, notebook } from '../model/notebook-copy';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Btn, Group, prose } from '../ui/kit';
import { Page, Quiet, Seg } from '../ui/page';
import type { Notebook, RetiredPlace } from '@engine/bindings';
import type { DecisionFilter } from '@ui/rules/notebook';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';
import { useHeldText } from '../lib/held-text';

/** `.vm-dot`: moss when the decision is held in the text, a hollow ring while it waits for it, a quiet one when it was retired. */
function Dot({ standing }: { standing: DecisionRow['standing'] }) {
  const p = usePalette();
  const waiting = standing === 'pending';
  return (
    <View
      style={{
        width: 8,
        height: 8,
        borderRadius: 4,
        backgroundColor: waiting ? 'transparent' : standing === 'retired' ? p.ink4 : p.moss,
        boxShadow: waiting ? `inset 0 0 0 2px ${p.hilo[1]}` : undefined,
      }}
    />
  );
}

/** `.vm-dec`: a decision, with its standing and day above, its words in prose and the places it touches below. */
function Decision({ row, first }: { row: DecisionRow; first: boolean }) {
  const p = usePalette();
  return (
    <View testID={`decision-${row.id}`} style={{ paddingVertical: 12, paddingHorizontal: 16 }}>
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
        <Dot standing={row.standing} />
        <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{row.label}</Text>
        {row.day ? <Text style={{ marginLeft: 'auto', fontSize: 13, lineHeight: 18, color: p.ink3 }}>{row.day}</Text> : null}
      </View>
      <Text style={[prose(false), { marginTop: 4, fontSize: 16, lineHeight: 23, color: p.ink }]}>{row.text}</Text>
      {row.where ? (
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginTop: 6 }}>
          <Icon name="link" size={14} color={p.ink3} />
          <Text style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{row.where}</Text>
        </View>
      ) : null}
    </View>
  );
}

/** The sheet that starts a decision: its words, and nothing else the engine does not write. */
function NewDecision({ work, visible, onClose, onCreate }: { work: string; visible: boolean; onClose: () => void; onCreate: (title: string) => string | null }) {
  const p = usePalette();
  const insets = useInsets();
  // Held outside the sheet: the page around it is drawn again when the window crosses the iPad's breakpoint.
  const [title, setTitle] = useHeldText(`decision:${work}`);
  const [failed, setFailed] = useState(false);
  const leave = () => {
    setTitle('');
    setFailed(false);
    onClose();
  };
  const create = () => {
    const made = onCreate(title.trim());
    if (made === null) leave();
    else setFailed(true);
  };
  return (
    <AppModal visible={visible} transparent animationType="slide" onRequestClose={leave}>
      <View style={{ flex: 1, justifyContent: 'flex-end', backgroundColor: withAlpha(p.scrimRgb, 0.28) }}>
        <View testID="new-decision-sheet" style={{ backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, paddingBottom: Math.max(insets.bottom, 16), paddingHorizontal: 20 }}>
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          <Text accessibilityRole="header" style={{ marginTop: 18, fontSize: 17, fontWeight: '600', textAlign: 'center', color: p.ink }}>
            {decisionsCopy.new}
          </Text>
          <TextInput
            testID="new-decision-title"
            accessibilityLabel={decisionsCopy.titleField}
            placeholder={decisionsCopy.titleField}
            placeholderTextColor={p.ink3}
            value={title}
            onChangeText={setTitle}
            multiline
            style={{ marginTop: 14, minHeight: 88, padding: 12, borderRadius: 12, backgroundColor: p.raised, fontSize: 16, lineHeight: 23, color: p.ink, textAlignVertical: 'top' }}
          />
          {failed ? <Text style={{ marginTop: 8, fontSize: 13, color: p.ink3 }}>{decisionsCopy.createFailed}</Text> : null}
          <Btn wide label={decisionsCopy.create} disabled={title.trim().length === 0} onPress={create} style={{ marginTop: 16 }} testID="new-decision-create" />
          <Btn wide variant="quiet" label={decisionsCopy.cancel} onPress={leave} style={{ marginTop: 6 }} testID="new-decision-cancel" />
        </View>
      </View>
    </AppModal>
  );
}

export function Decisions() {
  const { space, work, view } = useWork();
  const [filter, setFilter] = useState<DecisionFilter>('all');
  const [creating, setCreating] = useState(false);
  const read = useRead<{ book: Notebook; retired: RetiredPlace[] }>(
    space && work ? () => ({ book: JSON.parse(space.notebook(work.id)) as Notebook, retired: JSON.parse(space.retiredEverywhere(work.id)) as RetiredPlace[] }) : null,
    [space, work?.id],
  );
  const rows = read.value && view ? decisionRows(read.value.book, read.value.retired, placesOf(view)) : null;
  const shown = rows ? filterDecisions(rows, filter) : [];
  const create = (title: string): string | null => {
    if (!space || !work) return decisionsCopy.createFailed;
    try {
      space.createDecision(work.id, title);
      read.reload();
      return null;
    } catch {
      return decisionsCopy.createFailed;
    }
  };
  return (
    <Page
      testID="decisions"
      title={notebook.decisions}
      back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }}
      actions={[{ label: decisionsCopy.new, icon: 'plus', onPress: () => setCreating(true), testID: 'new-decision' }]}
      max={680}
    >
      {rows ? (
        <>
          <Seg options={decisionTabs(rows).map((tab) => ({ value: tab.filter, label: tab.label }))} value={filter} onChange={setFilter} label={decisionsCopy.filterLabel} />
          {shown.length > 0 ? (
            <Group>
              {shown.map((row, at) => (
                <Decision key={row.id} row={row} first={at === 0} />
              ))}
            </Group>
          ) : (
            <Quiet>{rows.length === 0 ? decisionsCopy.empty : decisionsCopy.none}</Quiet>
          )}
        </>
      ) : read.failed ? (
        <Quiet>{notebook.failed}</Quiet>
      ) : null}
      <NewDecision key={work?.id} work={work?.id ?? ''} visible={creating} onClose={() => setCreating(false)} onCreate={create} />
    </Page>
  );
}
