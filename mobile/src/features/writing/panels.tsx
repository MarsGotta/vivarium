// The review's place on the writing screen: the comments, Revisar, Publicar and Mencionar, each in the sheet of the iPhone or the column of
// the iPad.
import { useMemo, useState, useRef, type ComponentRef, type ReactNode } from 'react';
import { ScrollView, Pressable, Text, View } from 'react-native';
import type { CopyReceipt, Gender, RootCatalogue, RootSummary } from '@engine/bindings';
import { es, agree, fill } from '@ui/copy/es';
import { copyNotice } from '@ui/rules/phrases';

import { commentsTitle, commentList } from '../review/review';
import { review as words } from '../../copy/copy';
import { usePalette, withAlpha } from '../../theme/palette';
import { IconButton } from '../../ui/kit';
import { openByGroup } from '@ui/rules/review/review';
import { publishModel } from '../review/check-model';
import type { Outcome } from '../../platform/waits';
import { PublishBody, ReviewBody, type ReviewFacts } from '../review/check';
import { Takeaway } from './takeaway';
import type { CoverController } from './use-cover';
import type { OutputsController } from '../publishing/use-outputs';
import { Sheet } from '../../ui/sheet';
import { CommentsBody, type AskTheMac } from '../review/comments';
import { PhoneSheet, SidePanel } from '../../ui/frame';
import type { ChatPlace } from '../team/chat-place';
import { ChatBody } from '../team/chat';
import { InsertBody, InsertCard, type InsertBodyProps } from './insert';
import { MentionBody } from './mention';
import { AppModal } from '../../ui/modal';
import type { ChatController } from '../team/use-chat';
import { outcomeOf, type CommentsController, type NowController } from '../review/use-review';
import { type Quoted } from '../../editor/part-ports';
import type { ReadingController } from '../review/use-reading';
import type { SpellingController } from './use-spelling';
import type { usePublish } from '../review/use-review';
import { useRemade } from '../../platform/use-remade';

export type PanelName = 'comments' | 'review' | 'publish' | 'mention' | 'insert' | 'versions';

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
  /** The iPad's chat at the whole screen (E82), where it can be opened, and her place in the conversation. */
  readonly onWhole?: (() => void) | undefined;
  /** «Buscar en toda la obra», from the list of conversations. */
  readonly onSearch?: ((words?: string) => void) | undefined;
  readonly place?: ChatPlace | undefined;
  readonly panel: PanelName | null;
  readonly wide: boolean;
  readonly onClose: () => void;
  readonly comments: CommentsController;
  readonly now: NowController;
  readonly reading: ReadingController;
  readonly spelling: SpellingController;
  readonly publish: ReturnType<typeof usePublish>;
  /** «Guardar en HTML y PDF…» and the header image, as publishing offers them. */
  readonly outputs: OutputsController;
  readonly cover: CoverController;
  readonly catalogue: RootCatalogue | null;
  /** The roots were asked for and could not be read. */
  readonly rootsUnread: boolean;
  /** «Parte (III)». */
  readonly label: string;
  /** The text's number, when it places it on its own («3.2»). */
  readonly number?: string | null;
  /** «parte», and how its words agree with it. */
  readonly noun: string;
  readonly gender: Gender;
  readonly published: boolean;
  /** Whether the part is one that gets published: the AI reads those. */
  readonly readable: boolean;
  /** She had words selected when she opened «Revisar»: only those are read. */
  readonly selected: boolean;
  /** The chat that the Mac's team answers, and what it was opened about. */
  readonly chat: ChatController;
  readonly tab: CommentsTab;
  readonly onTab: (tab: CommentsTab) => void;
  readonly quoted: Quoted | null;
  readonly onClearQuote: () => void;
  readonly onSent: () => void;
  readonly onDraft: () => void;
  /** What the composer starts with, when she came to answer a comment. */
  readonly prefill: string | null;
  /** The part the review is about (`work/part`): what she types in its fields and has not sent is kept for it. */
  readonly hold: string;
  /** What this part names before it is explained, shown in «Revisar». */
  readonly early?: ReactNode;
  readonly facts?: ReviewFacts;
  /** «Ver versiones» of the part. */
  readonly versions: ReactNode;
  /** The comments' «Responder» and «Mandar a la IA»: they ask through the chat. */
  readonly onAsk: AskTheMac;
  readonly onMention: (text: string, root: RootSummary) => void;
  /** «Insertar»: what the menu knows of the part, the parts to link to, and what was chosen. */
  readonly insert: Omit<InsertBodyProps, 'wide'>;
  readonly onRoot: (rootId: string) => void;
  /** The row of the misspellings: the panel closes and the nth marked word is shown with its menu. */
  readonly onGoToSpelling: (index: number) => void;
  /** «Revisar», from what is still open, and the comments from what a reading left. */
  readonly onOpen: (panel: 'review' | 'comments') => void;
  /** The part was marked published: its close opens. */
  readonly onMarked: () => void;
}

/** «Publicar · Parte (III)»: what is said before marking it, with the text ready to copy. */
function Publish(props: ReviewPanelProps) {
  const { publish, spelling } = props;
  const [notice, setNotice] = useState<string | null>(null);
  const info = publish.info;
  if (!info) return null;
  const model = publishModel({
    info: info.info,
    label: props.label,
    gender: props.gender,
    misspelled: typeof spelling.state.count === 'number' ? spelling.state.count : 0,
    slips: info.slips,
    comments: openByGroup(info.comments, props.comments.readings),
    last: props.reading.last,
  });
  const branch = { label: props.label, level: { gender: props.gender, noun: props.noun } };
  const header = info.info.cover !== null;
  const copy = async (): Promise<Outcome> => {
    const out = await publish.copy();
    if (out.kind !== 'done') return { failed: copyNotice(branch, out.kind === 'stale' ? 'outside' : 'failed') };
    setNotice(copyNotice(branch, out.receipt as CopyReceipt, header));
    return undefined;
  };
  const confirm = async (): Promise<Outcome> => {
    const marked = await publish.mark();
    if (marked === 'done') props.onMarked();
    return outcomeOf(marked);
  };
  const takeaway = <Takeaway branch={branch} outputs={props.outputs} cover={props.cover} />;
  return <PublishBody model={model} notice={notice} takeaway={takeaway} onCopy={copy} onReview={() => props.onOpen('review')} onConfirm={confirm} />;
}

export function ReviewPanel(props: ReviewPanelProps) {
  const { panel, wide, comments, place } = props;
  const p = usePalette();
  const open = useMemo(() => commentList(comments.cards).open, [comments.cards]);
  const scroll = useRef<ComponentRef<typeof ScrollView>>(null);
  const chatting = panel === 'comments' && props.tab === 'chat';
  const chatId = props.chat?.current?.id;
  // Her place in the conversation, shared with the whole screen.
  const list = useRemade(
    () => (chatting && wide ? place?.list((y) => scroll.current?.scrollTo({ y, animated: false }), () => scroll.current?.scrollToEnd({ animated: false })) : undefined),
    [place, chatting, wide],
    [chatId],
  );

  if (panel === null) return null;

  if (panel === 'insert' && wide) {
    return (
      <AppModal visible transparent animationType="fade" onRequestClose={props.onClose}>
        <InsertCard onClose={props.onClose}>
          <InsertBody {...props.insert} wide />
        </InsertCard>
      </AppModal>
    );
  }

  const body =
    panel === 'comments' ? (
      props.tab === 'chat' ? (
        <ChatBody list={list} chat={props.chat} quoted={props.quoted} onClearQuote={props.onClearQuote} onSent={props.onSent} onDraft={props.onDraft} prefill={props.prefill} hold={props.hold} onSearch={props.onSearch} />
      ) : (
        <CommentsBody ctl={comments} catalogue={props.catalogue} onRoot={props.onRoot} onAsk={props.onAsk} hold={props.hold} />
      )
    ) : panel === 'review' ? (
      <ReviewBody
        early={props.early}
        {...(props.facts ? { facts: props.facts } : {})}
        now={props.now}
        spelling={props.spelling.state}
        onGoToSpelling={props.onGoToSpelling}
        onOpenRoot={props.onRoot}
        reading={props.reading}
        gender={props.gender}
        noun={props.noun}
        selected={props.selected}
        onComments={() => props.onOpen('comments')}
        published={props.published}
        readable={props.readable}
      />
    ) : panel === 'publish' ? (
      <Publish {...props} />
    ) : panel === 'insert' ? (
      <InsertBody {...props.insert} wide={false} />
    ) : panel === 'versions' ? (
      props.versions
    ) : (
      <MentionBody catalogue={props.catalogue} unread={props.rootsUnread} onPick={props.onMention} />
    );

  const named = panel === 'review' ? es.review.action : panel === 'publish' ? words.publish.title : panel === 'insert' ? words.insert.title : panel === 'versions' ? es.versions.title : words.mention.title;

  // A text that its number places is named by it, «Revisar el tema 3.2» (LibreRevisar); any other after a dot.
  const placed = panel === 'review' && props.number?.includes('.') ? fill(es.review.title, { article: agree(es.review.article, props.gender), branch: `${props.noun} ${props.number}` }) : null;
  const headed = placed ?? (panel === 'comments' ? words.commentsHead : panel === 'mention' || panel === 'insert' || panel === 'versions' ? named : `${named} · ${props.label}`);

  // Publishing is a sheet in the middle of the iPad's window, over the part.
  if (wide && panel === 'publish') {
    return (
      <Sheet testID="panel-publish" window onClose={props.onClose}>
        <View style={{ flexDirection: 'row', alignItems: 'center', marginBottom: 6 }}>
          <View style={{ width: 44 }} />
          <Text accessibilityRole="header" numberOfLines={1} style={{ flex: 1, textAlign: 'center', fontSize: 17, fontWeight: '600', color: p.ink }}>
            {headed}
          </Text>
          <IconButton name="x" label={words.close} onPress={props.onClose} testID="panel-close" />
        </View>
        {body}
      </Sheet>
    );
  }

  if (wide) {
    const header =
      panel === 'comments' ? (
        <>
          <CommentsSeg count={open} tab={props.tab} onTab={props.onTab} />
          {chatting && props.onWhole ? <IconButton name="maximize-2" label={es.chat.whole.open} onPress={props.onWhole} testID="chat-whole" /> : null}
        </>
      ) : (
        <>
          <Text accessibilityRole="header" style={{ paddingLeft: 4, fontSize: 17, fontWeight: '600', color: p.ink }}>
            {named}
          </Text>
          <View style={{ flex: 1 }} />
          <IconButton name="x" label={words.close} onPress={props.onClose} testID="panel-close" />
        </>
      );
    return (
      <SidePanel
        header={header}
        testID={`panel-${panel}`}
        fromTop
        scroll={list && { ref: scroll, onScroll: ({ nativeEvent: e }) => list.scrolled(e.contentOffset.y, e.layoutMeasurement.height, e.contentSize.height) }}
      >
        {body}
      </SidePanel>
    );
  }

  const top = panel === 'comments' ? (props.tab === 'chat' ? 130 : 250) : panel === 'review' ? 110 : panel === 'publish' ? 150 : panel === 'insert' ? 150 : panel === 'versions' ? 110 : 330;
  return (
    <PhoneSheet visible onClose={props.onClose} top={top} title={headed} center={panel === 'comments' ? <CommentsSeg width={240} count={open} tab={props.tab} onTab={props.onTab} /> : undefined} testID={`panel-${panel}`}>
      {body}
    </PhoneSheet>
  );
}
