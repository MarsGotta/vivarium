// «Guardar como nota en el Cuaderno» (iPhoneGuardarNota, iPadGuardarNota): she stays in the chat, and reads that it was kept,
// with «Deshacer», or that it could not be, with «Volver a intentarlo». The conversation stays as it was.
import { View } from 'react-native';
import type { Conversation, MarkedEntry } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { notes as copy } from '@ui/copy/notes';

import { ask } from '../lib/board';
import { useSpace } from '../lib/space-context';
import { NoticeBar, useNotice } from '../ui/board';
import type { Action } from '../ui/action-menu';

const NAMED = es.chat.whole.note;

/** Whether there is an answer to keep: a reply still being written is left out. */
export function canKeep(talk: Conversation | null): boolean {
  return talk?.turns.some((turn) => turn.answer.trim() !== '' && turn.stage !== 'thinking') ?? false;
}

export function useTalkNote(work: string) {
  const { space, reload } = useSpace();
  const { notice, say, hush } = useNotice();

  const undo = (token: string) => {
    if (space && !ask(() => space.takeBack(work, token)).ok) say({ text: es.notebook.pages.changedSince });
    reload();
  };

  const keep = (talk: Conversation) => {
    const failed = () => say({ text: copy.talkNotSaved, action: copy.retry, act: () => keep(talk) });
    if (!space) return failed();
    try {
      const made = JSON.parse(space.saveTalkAsNote(work, JSON.stringify(talk))) as MarkedEntry;
      const token = made.undo.undo;
      space.recordVersion();
      reload();
      say({ text: es.notebook.pages.savedConversation, done: true, ...(token ? { action: es.notebook.pages.undo, act: () => undo(token) } : {}) });
    } catch {
      failed();
    }
  };

  const action = (talk: Conversation | null): Action => ({ label: NAMED, icon: 'file-text', disabled: !canKeep(talk), onPress: () => talk && keep(talk), testID: 'talk-keep' });

  /** The notice, in a strip of its own so that it covers neither the conversation nor the place she writes in. */
  const strip = notice ? (
    <View style={{ height: 68 }}>
      <NoticeBar notice={notice} onDone={hush} />
    </View>
  ) : null;

  return { action, strip, notice, say, hush };
}
