// What she does with a conversation from its ⋯, or by holding it down in the list (iPhoneGuardarNota, iPadGuardarNota): its
// name, keeping it on top, keeping it as a note, and deleting it. The conversations are the Mac's: all but the note are asked of
// it, in the Mac's own words, and nothing is shown as done until it answers.
import { useState } from 'react';
import { Text, View } from 'react-native';
import type { Conversation } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';

import { useLaunchStep } from '../../platform/launch-step';
import { refusalText, standingLine } from './ai';
import { ai as words } from '../../copy/copy';
import { usePalette } from '../../theme/palette';
import type { Action } from '../../ui/action-menu';
import { Btn, prose } from '../../ui/kit';
import { NameDialog } from '../../ui/name-dialog';
import { Dialog } from '../../ui/sheet';
import { useTalkNote } from './talk-note';
import type { ChatController, Managed } from './use-chat';

const copy = es.chat.whole;

type Asked = { readonly kind: 'rename' | 'remove'; readonly talk: Conversation } | null;

function Removal({ title, onKept, onConfirmed }: { title: string; onKept: () => void; onConfirmed: () => void }) {
  const p = usePalette();
  return (
    <Dialog onClose={onKept} testID="talk-question">
      <Text accessibilityRole="header" style={[prose(), { fontSize: 21, lineHeight: 28, color: p.ink }]}>{fill(copy.removal.title, { title })}</Text>
      <Text style={{ marginTop: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{copy.removal.body}</Text>
      <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 16 }}>
        <Btn small variant="secondary" label={copy.removal.cancel} onPress={onKept} testID="talk-keep-it" />
        <Btn small variant="danger" label={copy.removal.confirm} onPress={onConfirmed} testID="talk-delete" />
      </View>
    </Dialog>
  );
}

export function useTalkActions(chat: ChatController) {
  const note = useTalkNote(chat.work);
  const [asked, setAsked] = useState<Asked>(null);
  const open = (kind: 'rename' | 'remove') => () => chat.current && setAsked({ kind, talk: chat.current });
  useLaunchStep('rename-talk', open('rename'), !!chat.current);
  useLaunchStep('delete-talk', open('remove'), !!chat.current);

  /** Why the Mac did not do it: what the chat says of the Mac, or else what the Mac's own list says. */
  const why = (reason: string, otherwise: string): string => {
    if (reason === 'away') return standingLine(chat.standing) ?? words.away;
    if (reason === 'replying') return es.chat.deleteRunning;
    if (reason === 'busy') return words.busy;
    return ['bad', 'invalid', 'notFound', 'stale', 'locked'].includes(reason) ? otherwise : refusalText(reason);
  };
  const send = async (change: Managed, otherwise: string): Promise<string | null> => {
    const reason = await chat.manage(change);
    return reason === null ? null : why(reason, otherwise);
  };
  const tell = (failed: string | null) => failed !== null && note.say({ text: failed });

  const restore = async (talk: Conversation) => tell(await send({ type: 'restoreConversation', conversationId: talk.id }, es.chat.restoreError));
  const remove = async (talk: Conversation) => {
    setAsked(null);
    const failed = await send({ type: 'deleteConversation', conversationId: talk.id }, es.chat.deleteError);
    if (failed !== null) return tell(failed);
    note.say({ text: es.chat.deleted, done: true, action: es.notebook.pages.undo, act: () => void restore(talk) });
  };
  const pin = async (talk: Conversation) => tell(await send({ type: 'changeConversation', conversationId: talk.id, change: { kind: 'pin', pinned: !talk.pinned } }, es.chat.changeError));
  const rename = (talk: Conversation) => (title: string) => send({ type: 'changeConversation', conversationId: talk.id, change: { kind: 'rename', title } }, es.chat.changeError);

  /** One being answered is not deleted, and that is said at once, as on the Mac. */
  const ask = (talk: Conversation) => (talk.turns.at(-1)?.stage === 'thinking' ? tell(es.chat.deleteRunning) : setAsked({ kind: 'remove', talk }));

  const actions = (talk: Conversation): Action[] => [
    { label: copy.rename, icon: 'pencil', onPress: () => setAsked({ kind: 'rename', talk }), testID: 'talk-rename' },
    { label: talk.pinned ? copy.unpin : copy.pin, icon: 'pin', onPress: () => void pin(talk), testID: 'talk-pin' },
    note.action(talk),
    { label: copy.remove, icon: 'trash-2', danger: true, onPress: () => void ask(talk), testID: 'talk-remove' },
  ];

  const dialogs =
    asked?.kind === 'rename' ? (
      <NameDialog title={copy.rename} label={copy.nameOf} from={asked.talk.title} save={rename(asked.talk)} close={() => setAsked(null)} />
    ) : asked ? (
      <Removal title={asked.talk.title} onKept={() => setAsked(null)} onConfirmed={() => void remove(asked.talk)} />
    ) : null;

  return { actions, dialogs, strip: note.strip, notice: note.notice, hush: note.hush, keep: note.action };
}
