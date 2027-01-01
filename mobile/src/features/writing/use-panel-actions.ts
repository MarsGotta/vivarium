// What opens over the part and what she asks from there: a panel and what it reads as it opens, the chat, and a draft.
import { useCallback } from 'react';

import { quotedWords, type Quoted } from '../../editor/part-ports';
import { painted } from '../../platform/use-wait';
import type { AskTheMac } from '../review/comments';
import type { PanelName } from './panels';
import type { ToolId } from './toolbar';
import type { PartOnScreen } from './use-part-on-screen';
import type { PartPanels } from './use-part-panels';
import type { PartReview } from './use-part-review';

function usePanels({ handle }: PartOnScreen, { setPanel, setSelected }: PartPanels, { comments, now, mentions }: PartReview) {
  const { load: loadComments } = comments;
  const { run: readNow, clear: clearNow } = now;
  const { loadRoots } = mentions;
  const openPanel = useCallback(
    async (name: PanelName) => {
      setPanel(name);
      // The panel and its gaps are on the screen before the reading holds the app's thread.
      await painted();
      if (name === 'comments') await loadComments();
      else if (name === 'mention') loadRoots();
      else if (name === 'review') {
        loadRoots();
        const passage = await handle.current?.ask({ kind: 'passage' });
        setSelected((passage?.ranges?.length ?? 0) > 0);
        await loadComments();
        await readNow();
      }
    },
    [handle, setPanel, setSelected, loadComments, readNow, loadRoots],
  );
  const closePanel = useCallback(() => {
    setPanel((was) => {
      if (was === 'review') clearNow();
      return null;
    });
  }, [setPanel, clearNow]);
  return { openPanel, closePanel };
}

/** The chat with the Mac's team and the box that asks it for a draft. */
function useAsking({ still }: PartOnScreen, panels: PartPanels, { ports, chat, draft, standing, placement }: PartReview, openPanel: (name: PanelName) => Promise<void>) {
  const { setPanel, setTab, setQuoted, setPrefill, setAskingDraft } = panels;
  const { load: loadDraft, ask: askForDraft } = draft;
  const { send: sendToChat } = chat;
  /** The chat with the Mac's team, over the part: with what she has selected as the words it is about. */
  const openChat = useCallback(async () => {
    const quote = await quotedWords(ports);
    if (!still()) return;
    setQuoted(quote);
    setTab('chat');
    await openPanel('comments');
    if (standing === 'ready') void loadDraft();
  }, [ports, still, setQuoted, setTab, openPanel, standing, loadDraft]);
  /** Comments' «Responder» and «Mandar a la IA» ask through the chat. */
  const askTheMac = useCallback<AskTheMac>(
    async (text: string, mode, quote: Quoted | null) => {
      if (!still()) return false;
      setTab('chat');
      setPanel('comments');
      if (mode === 'send') return sendToChat(text, quote);
      setQuoted(quote);
      setPrefill(text);
      return false;
    },
    [still, setTab, setPanel, sendToChat, setQuoted, setPrefill],
  );
  const draftHere = useCallback(async (direction: string) => askForDraft(direction, await placement()), [askForDraft, placement]);
  const askDraft = useCallback(() => {
    setAskingDraft(true);
    if (standing === 'ready') void loadDraft();
  }, [setAskingDraft, standing, loadDraft]);
  return { openChat, askTheMac, draftHere, askDraft };
}

export function usePanelActions(screen: PartOnScreen, panels: PartPanels, review: PartReview) {
  const { handle } = screen;
  const { setPanel, setTab } = panels;
  const { openPanel, closePanel } = usePanels(screen, panels, review);
  const asking = useAsking(screen, panels, review, openPanel);
  const { openChat } = asking;
  const { begin: beginComment } = review.comments;
  /** A tool of the toolbar, or of the iPad's bar. */
  const press = useCallback(
    async (tool: ToolId) => {
      switch (tool) {
        case 'insert':
          await openPanel('insert');
          break;
        case 'comment':
          await beginComment();
          setTab('comments');
          await openPanel('comments');
          break;
        case 'dictate':
          // iOS gives an app no call to start dictation: the text takes the caret and the keyboard, whose own microphone dictates.
          handle.current?.send({ type: 'focusCaret' });
          break;
        case 'review':
          await openPanel('review');
          break;
        case 'ai':
          await openChat();
          break;
      }
    },
    [handle, setTab, openPanel, beginComment, openChat],
  );
  const mention = useCallback(
    (text: string) => {
      handle.current?.send({ type: 'insert', text });
      // Words that are inserted do not take the focus, and she goes on writing after the name.
      handle.current?.send({ type: 'focusCaret' });
      setPanel(null);
    },
    [handle, setPanel],
  );
  return { ...asking, openPanel, closePanel, press, mention };
}

export type PanelActions = ReturnType<typeof usePanelActions>;
