// The review's place on the writing screen: the comments, Comprobar and Mencionar, each in the sheet of the iPhone or the column of the
// iPad. The chat that shares the comments' segmented control waits for the AI through the Mac: it is drawn and does nothing yet.
import { useEffect, useMemo, useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import type { RootCatalogue, RootSummary } from '@engine/bindings';

import { commentsTitle, commentList } from '../model/review';
import { review as words } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { IconButton } from '../ui/kit';
import { publishModel } from '../model/check';
import { CheckBody, PublishBody } from './check';
import { CommentsBody } from './comments';
import { PhoneSheet, SidePanel } from './frame';
import { ChatBody } from './chat';
import { MentionBody } from './mention';
import type { ChatController, Quoted } from './use-chat';
import type { CheckController, CommentsController } from './use-review';
import type { SpellingController } from './use-spelling';
import type { usePublish } from './use-review';

export type PanelName = 'comments' | 'check' | 'mention';

export type CommentsTab = 'chat' | 'comments';

/** `.vm-seg`: the segmented control of the header, «Chat» and «Comentarios · n». */
function CommentsSeg({ width, count, tab, onTab }: { width?: number; count: number; tab: CommentsTab; onTab: (tab: CommentsTab) => void }) {
  const p = usePalette();
  const segment = (id: CommentsTab, label: string, testID: string) => {
    const on = tab === id;
    return (
      <Pressable
        key={id}
        testID={testID}
        accessibilityRole="tab"
        accessibilityLabel={label}
        accessibilityState={{ selected: on }}
        onPress={() => onTab(id)}
        style={{ flex: 1, minHeight: 32, borderRadius: 7, alignItems: 'center', justifyContent: 'center', backgroundColor: on ? p.raised : 'transparent', boxShadow: on ? `0 1px 3px ${withAlpha(p.shadowRgb, 0.14)}` : undefined }}
      >
        <Text numberOfLines={1} style={{ fontSize: 13, fontWeight: on ? '600' : '500', color: p.ink }}>{label}</Text>
      </Pressable>
    );
  };
  return (
    <View accessibilityRole="tablist" testID="comments-seg" style={{ flexDirection: 'row', padding: 2, borderRadius: 9, backgroundColor: p.sunk, width, flex: width ? undefined : 1 }}>
      {segment('chat', words.chat, 'seg-chat')}
      {segment('comments', commentsTitle(count), 'seg-comentarios')}
    </View>
  );
}

export interface ReviewPanelProps {
  readonly panel: PanelName | null;
  readonly wide: boolean;
  readonly onClose: () => void;
  readonly comments: CommentsController;
  readonly check: CheckController;
  readonly spelling: SpellingController;
  readonly publish: ReturnType<typeof usePublish>;
  readonly catalogue: RootCatalogue | null;
  /** «Parte (III)». */
  readonly label: string;
  readonly gender: 'masculine' | 'feminine';
  readonly published: boolean;
  /** The chat that the Mac's team answers, and what it was opened about. */
  readonly chat: ChatController;
  readonly tab: CommentsTab;
  readonly onTab: (tab: CommentsTab) => void;
  readonly quoted: Quoted | null;
  readonly onClearQuote: () => void;
  readonly onDraft: () => void;
  /** What the composer starts with, when she came to answer a comment. */
  readonly prefill: string | null;
  /** The part the review is about (`work/part`): what she types in its fields and has not sent is kept for it. */
  readonly hold: string;
  /** The comments' «Responder» and «Mandar a la IA», and Comprobar's model parts: they ask through the chat. */
  readonly onAsk: (text: string, mode: 'send' | 'edit', quote?: Quoted | null) => void;
  readonly onMention: (text: string, root: RootSummary) => void;
  readonly onRoot: (rootId: string) => void;
  /** «Ir a la falta»: the panel closes and the nth marked word is shown with its menu. */
  readonly onGoToSpelling: (index: number) => void;
  /** The part was marked published: its close opens. */
  readonly onMarked: () => void;
  /** She pressed «Cerrar el ciclo» on a part that was already published. */
  readonly onCloseCycle: () => void;
}

export function ReviewPanel(props: ReviewPanelProps) {
  const { panel, wide, comments, check, publish } = props;
  const p = usePalette();
  const [confirming, setConfirming] = useState(false);
  useEffect(() => {
    if (panel !== 'check') setConfirming(false);
  }, [panel]);
  const open = useMemo(() => commentList(comments.cards).open, [comments.cards]);
  const model = useMemo(() => (publish.info ? publishModel(publish.info, props.label, props.gender) : null), [publish.info, props.label, props.gender]);

  const mark = async () => {
    if (props.published) {
      props.onCloseCycle();
      return;
    }
    if (await publish.read()) setConfirming(true);
  };
  const confirm = async () => {
    if (await publish.mark()) {
      setConfirming(false);
      props.onMarked();
    }
  };

  const body =
    panel === 'comments' ? (
      props.tab === 'chat' ? (
        <ChatBody chat={props.chat} quoted={props.quoted} onClearQuote={props.onClearQuote} onDraft={props.onDraft} prefill={props.prefill} hold={props.hold} />
      ) : (
        <CommentsBody ctl={comments} catalogue={props.catalogue} onRoot={props.onRoot} onAsk={props.onAsk} hold={props.hold} />
      )
    ) : panel === 'check' ? (
      confirming && model ? (
        <PublishBody
          model={model}
          busy={publish.busy}
          trouble={publish.trouble ? words.troubles[publish.trouble] : null}
          onConfirm={() => void confirm()}
          onCancel={() => {
            setConfirming(false);
            publish.cancel();
          }}
        />
      ) : (
        <CheckBody ctl={check} spelling={props.spelling.state} onGoToSpelling={props.onGoToSpelling} published={props.published} onMark={() => void mark()} onOpenRoot={props.onRoot} onAsk={props.onAsk} />
      )
    ) : panel === 'mention' ? (
      <MentionBody catalogue={props.catalogue} onPick={props.onMention} />
    ) : null;

  if (panel === null) return null;

  if (wide) {
    const header =
      panel === 'comments' ? (
        <CommentsSeg count={open} tab={props.tab} onTab={props.onTab} />
      ) : (
        <>
          <Text accessibilityRole="header" style={{ paddingLeft: 4, fontSize: 17, fontWeight: '600', color: p.ink }}>
            {panel === 'check' ? words.check.title : words.mention.title}
          </Text>
          <View style={{ flex: 1 }} />
          <IconButton name="x" label={words.close} onPress={props.onClose} testID="panel-close" />
        </>
      );
    return (
      <SidePanel header={header} testID={`panel-${panel}`} fromTop>
        {body}
      </SidePanel>
    );
  }

  const top = panel === 'comments' ? (props.tab === 'chat' ? 130 : 250) : panel === 'check' ? 110 : 330;
  const title = panel === 'check' ? `${words.check.title} · ${props.label}` : panel === 'mention' ? words.mention.title : words.commentsHead;
  return (
    <PhoneSheet visible onClose={props.onClose} top={top} title={title} center={panel === 'comments' ? <CommentsSeg width={240} count={open} tab={props.tab} onTab={props.onTab} /> : undefined} testID={`panel-${panel}`}>
      {body}
    </PhoneSheet>
  );
}
