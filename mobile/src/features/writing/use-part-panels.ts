// What is open over the part: its panel, its menus and its sheets, and what she had in hand for them.
import { useCallback, useEffect, useState } from 'react';

import type { HeldBlock } from '../../../editor-web/protocol';
import type { Quoted } from '../../editor/part-ports';
import { ChatPlace } from '../team/chat-place';
import type { CommentsTab, PanelName } from './panels';

/** What she had in hand for the chat: the words it is about, and what its composer starts with. */
function useQuoting() {
  const [quoted, setQuoted] = useState<Quoted | null>(null);
  const [prefill, setPrefill] = useState<string | null>(null);
  /** Her question went, or the part did: the next one starts with nothing. */
  const clearQuoting = useCallback(() => {
    setQuoted(null);
    setPrefill(null);
  }, []);
  return { quoted, setQuoted, prefill, setPrefill, clearQuoting };
}

export function usePartPanels(hold: string) {
  const [panel, setPanel] = useState<PanelName | null>(null);
  /** The iPad's chat at the whole screen, and her place in the conversation on the way there and back. */
  const [whole, setWhole] = useState(false);
  const [chatPlace] = useState(() => new ChatPlace());
  const [closing, setClosing] = useState(false);
  const [menu, setMenu] = useState(false);
  const [held, setHeld] = useState<HeldBlock | null>(null);
  /** She had words selected when she opened «Revisar». */
  const [selected, setSelected] = useState(false);
  /** She has words selected in the text. */
  const [selectedWords, setSelectedWords] = useState(false);
  const [tab, setTab] = useState<CommentsTab>('comments');
  const quoting = useQuoting();
  const [askingDraft, setAskingDraft] = useState(false);
  /** The part whose screen holds nothing of the one before. */
  const [cleared, setCleared] = useState('');
  const { clearQuoting } = quoting;
  /** The author moved to another part: nothing she had opened over the last one stays, nor what it was about. The chat, the comments
   * and the versions go on with the next one, as the Mac's panel does. */
  useEffect(() => {
    setPanel((was) => (was === 'comments' || was === 'versions' ? was : null));
    setClosing(false);
    setMenu(false);
    setHeld(null);
    setSelected(false);
    clearQuoting();
    setAskingDraft(false);
    setCleared(hold);
  }, [hold, clearQuoting]);
  return { ...quoting, panel, setPanel, whole, setWhole, chatPlace, closing, setClosing, menu, setMenu, held, setHeld, selected, setSelected, selectedWords, setSelectedWords, tab, setTab, askingDraft, setAskingDraft, cleared };
}

export type PartPanels = ReturnType<typeof usePartPanels>;
