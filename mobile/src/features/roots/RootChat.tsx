// «Preguntar sobre esta raíz»: the chat with the Mac's team, opened over a root's page with the words the desktop's chat starts with
// («Sobre «Nora Vance»: »), as the sheet of the iPhone or the column of the iPad. The desktop's chat always speaks from a part, so the
// question hangs on the part she last wrote in that work, and tells the team that a root's page is what she has open. It is the same
// chat and the same `send` as the writing screen's: nothing new is invented on either side.
import { router } from 'expo-router';
import { useEffect, useMemo, useRef } from 'react';
import { Text, View } from 'react-native';

import { useSearchSession } from '../search/search-context';
import { useSpace } from '../../space/space-context';
import { ai as words, review } from '../../copy/copy';
import { ROOT_PANEL, rootQuestion } from '../team/entries';
import { ChatBody } from '../team/chat';
import { PhoneSheet, SidePanel } from '../../ui/frame';
import { useChat } from '../team/use-chat';
import type { ReviewPorts } from '../../editor/part-ports';
import { usePalette } from '../../theme/palette';
import { IconButton } from '../../ui/kit';

export interface RootChatProps {
  readonly work: string;
  /** The part the question hangs on. */
  readonly part: string;
  /** The root's name, as its page shows it. */
  readonly name: string;
  readonly wide: boolean;
  readonly onClose: () => void;
  /** What a launch of the journeys sends after the desktop's words; read only in a build made with `EXPO_PUBLIC_E2E=1`. */
  readonly launchAsk?: string;
}

/** The ports of the chat when no part is open in an editor: nothing to save first, nothing to read again. */
function usePorts(work: string, part: string): ReviewPorts {
  const { space } = useSpace();
  return useMemo(() => ({ space, work, part, editor: { current: null }, saver: { current: null }, reread: () => undefined }), [space, work, part]);
}

export function RootChat({ work, part, name, wide, onClose, launchAsk }: RootChatProps) {
  const p = usePalette();
  const chat = useChat(usePorts(work, part), ROOT_PANEL);
  const prefill = rootQuestion(name);
  const search = useSearchSession();
  const searchAll = (asked?: string) => {
    onClose();
    if (asked) search?.ask(asked);
    router.navigate('/buscar');
  };
  const sent = useRef(false);
  useEffect(() => {
    if (process.env.EXPO_PUBLIC_E2E !== '1' || !launchAsk || sent.current) return;
    sent.current = true;
    void chat.send(`${prefill}${launchAsk}`, null);
  }, [launchAsk, prefill, chat]);
  const body = <ChatBody chat={chat} quoted={null} onClearQuote={() => undefined} prefill={prefill} hold={`root:${work}:${name}`} onSearch={searchAll} />;
  if (wide) {
    const header = (
      <>
        <Text accessibilityRole="header" style={{ paddingLeft: 4, fontSize: 17, fontWeight: '600', color: p.ink }}>
          {words.entries.chat}
        </Text>
        <View style={{ flex: 1 }} />
        <IconButton name="x" label={review.close} onPress={onClose} testID="panel-close" />
      </>
    );
    return (
      <SidePanel header={header} testID="root-chat">
        {body}
      </SidePanel>
    );
  }
  return (
    <PhoneSheet visible onClose={onClose} top={130} title={words.entries.chat} testID="root-chat">
      {body}
    </PhoneSheet>
  );
}
