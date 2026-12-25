// P9 Borrador de la IA: the draft the Mac's team wrote, over the part's text in a dashed moss box. What she reads is exactly what would be
// inserted; nothing of it is in her file until she presses «Aceptar» and the Mac's engine writes it. «Otra versión» asks again,
// «Descartar» drops it. Asking for one is a small sheet with the direction she wants.
import { useState } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';

import { es } from '@ui/copy/es';

import { useAi } from '../lib/ai-context';
import { draftView, queueState } from '../model/ai';
import { ai as words } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { prose } from '../ui/kit';
import { Lines } from '../ui/skeletons';
import { AnswerWait, WaitButton } from '../ui/waits';
import { Pill } from './comments';
import type { DraftController } from './use-draft';
import { AppModal } from '../ui/modal';

/** The Mac writes it. Each of its answers about the draft says that it is still at it. */
function Writing({ draft }: { draft: DraftController }) {
  return (
    <AnswerWait who={es.waits.mac} title={words.draft.writing} beat={draft.state} onStop={draft.stop} onGoOn={() => void draft.resume()} testID="draft-writing" style={{ marginBottom: 10 }}>
      <Lines widths={['100%', '94%', '60%']} gap={18} h={14} />
    </AnswerWait>
  );
}

/** `.vm-draft`. */
export function DraftBlock({ draft }: { draft: DraftController }) {
  const p = usePalette();
  const view = draftView(draft.state);
  const waiting = useAi().queue.filter((item) => item.kind === 'draft');
  const writing = draft.asked || view?.writing === true;
  if (!view && !writing && !draft.trouble && waiting.length === 0) return null;
  return (
    <View testID="draft-block" style={{ marginBottom: 14, paddingHorizontal: 14, paddingTop: 12, paddingBottom: 6, borderRadius: 12, borderWidth: 1.5, borderStyle: 'dashed', borderColor: p.mossLine, backgroundColor: p.mossWash }}>
      {waiting.map((item) => (
        <Text key={item.id} testID={`draft-queued-${item.id}`} style={{ fontSize: 13, lineHeight: 19, color: p.ink2, marginBottom: 8 }}>
          <Text style={{ fontWeight: '600', color: p.mossInk }}>{words.draft.title}</Text>
          {` · ${queueState(item)}`}
        </Text>
      ))}
      {writing ? <Writing draft={draft} /> : null}
      {view?.failed ? <Text style={{ fontSize: 13, lineHeight: 19, color: p.ink2, marginBottom: 8 }}>{words.draft.failed}</Text> : null}
      {view && view.id ? (
        <>
          <Text style={{ fontSize: 13, lineHeight: 19, color: p.ink2, marginBottom: 8 }}>
            <Text style={{ fontWeight: '600', color: p.mossInk }}>{words.draft.title}</Text>
            {view.note.map((line) => ` · ${line.label}: ${line.text}`).join('')}
          </Text>
          {view.paragraphs.map((text, index) => (
            <Text key={index} testID={`draft-paragraph-${index}`} style={[prose(false), { marginBottom: 10, fontSize: 18, lineHeight: 28, color: p.ink2 }]}>{text}</Text>
          ))}
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 4, marginBottom: 10 }}>
            <WaitButton small label={words.draft.accept} doing={words.draft.accept} disabled={draft.busy} work={() => draft.accept(view.id as string)} testID="draft-accept" />
            <WaitButton small label={words.draft.again} doing={words.draft.again} variant="secondary" disabled={draft.busy || writing} work={() => draft.again(view.id as string)} testID="draft-again" />
            <WaitButton small label={words.draft.discard} doing={words.draft.discard} variant="secondary" disabled={draft.busy} work={() => draft.discard(view.id as string)} testID="draft-discard" />
          </View>
        </>
      ) : null}
      {draft.trouble ? <Text accessibilityLiveRegion="polite" style={{ fontSize: 13, color: p.warn, marginBottom: 8 }}>{draft.trouble}</Text> : null}
    </View>
  );
}

/** The small sheet where she says what should happen in the draft. */
export function DraftAsk({ visible, onClose, onAsk }: { visible: boolean; onClose: () => void; onAsk: (direction: string) => void }) {
  const p = usePalette();
  const [direction, setDirection] = useState('');
  return (
    <AppModal visible={visible} transparent animationType="fade" onRequestClose={onClose}>
      <Pressable accessibilityLabel="Cerrar" onPress={onClose} style={{ flex: 1, backgroundColor: withAlpha(p.scrimRgb, 0.28), justifyContent: 'flex-end' }}>
        <Pressable accessible={false} style={{ padding: 16, paddingBottom: 28, borderTopLeftRadius: 14, borderTopRightRadius: 14, backgroundColor: p.window }}>
          <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink, marginBottom: 10 }}>{words.draft.askTitle}</Text>
          <TextInput
            testID="draft-direction"
            accessibilityLabel={words.draft.direction}
            placeholder={words.draft.direction}
            placeholderTextColor={p.ink3}
            value={direction}
            onChangeText={setDirection}
            multiline
            autoFocus
            style={{ minHeight: 80, padding: 12, borderRadius: 10, backgroundColor: p.raised, fontSize: 16, lineHeight: 22, color: p.ink, textAlignVertical: 'top' }}
          />
          <View style={{ flexDirection: 'row', gap: 6, marginTop: 12 }}>
            <Pill
              label={words.draft.ask}
              variant="primary"
              disabled={!direction.trim()}
              onPress={() => {
                onAsk(direction);
                setDirection('');
                onClose();
              }}
              testID="draft-ask"
            />
            <Pill label="Cancelar" variant="quiet" onPress={onClose} />
          </View>
        </Pressable>
      </Pressable>
    </AppModal>
  );
}
