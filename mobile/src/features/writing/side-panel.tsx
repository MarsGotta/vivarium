// The side column of the iPad and the sheets of the iPhone: the review of the part, or the second reading while it is open.
import { router } from 'expo-router';

import { useNamedEarly, NamedEarly } from '../story/discoveries/named-early';
import { ReadingSheet } from '../review/second-reading';
import { chipWord } from '../review/review';
import { foundRows } from '../review/second-reading-model';
import { useSearchSession } from '../search/search-context';
import { openRoot } from '../../space/routes';
import { VersionsBody } from '../review/versions';
import { ReviewPanel, type PanelName } from './panels';
import type { PartDesk } from './use-part-actions';

/** The search of the whole work, with the words she looked for in the list of conversations, or as she left it. */
export function useSearchAll(): (asked?: string) => void {
  const search = useSearchSession();
  return (asked) => {
    if (asked) search?.ask(asked);
    router.navigate('/buscar');
  };
}

function Reading({ screen, review, wide }: PartDesk & { wide: boolean }) {
  const { second, comments, readings } = review;
  const found = second.run?.ended === 'done'
    ? foundRows(comments.cards ?? [], second.run, (screen.part?.blocks ?? []).map((block) => block.id), readings ?? [], (one) => chipWord(one.comment, readings))
    : [];
  return <ReadingSheet ctl={second} found={found} wide={wide} />;
}

/** What the panel's rows lead to, away from it. */
function useWays({ screen, panels, review, actions }: PartDesk) {
  const searchAll = useSearchAll();
  return {
    onWhole: () => panels.setWhole(true),
    onSearch: (asked?: string) => {
      actions.closePanel();
      searchAll(asked);
    },
    onRoot: (path: string) => {
      actions.closePanel();
      openRoot(screen.work, path);
    },
    onGoToSpelling: (index: number) => {
      actions.closePanel();
      review.spelling.goTo(index);
    },
    onOpen: (name: PanelName) => {
      if (name === 'comments') panels.setTab('comments');
      review.publish.cancel();
      void actions.openPanel(name);
    },
  };
}

function Review({ wide, ...desk }: PartDesk & { wide: boolean }) {
  const { screen, panels, review, actions } = desk;
  const { work, partId, hold, part, node, view, label, gender, published } = screen;
  const named = useNamedEarly(work, partId, screen.reading).length;
  const ways = useWays(desk);
  return (
    <ReviewPanel
      {...ways}
      place={panels.chatPlace}
      panel={panels.whole ? null : panels.panel}
      wide={wide}
      hold={hold}
      early={<NamedEarly work={work} part={partId} />}
      versions={<VersionsBody ctl={actions.versions} verse={part?.verse ?? false} />}
      facts={{ talks: view?.insert?.dash !== false, together: review.together, named }}
      onClose={actions.closePanel}
      comments={review.comments}
      now={review.now}
      reading={review.readingRuns}
      spelling={review.spelling}
      publish={review.publish}
      outputs={review.outputs}
      cover={review.cover}
      catalogue={review.mentions.catalogue}
      rootsUnread={review.mentions.unread}
      label={label}
      number={node?.numberText ?? null}
      gender={gender}
      noun={node?.level?.noun ?? ''}
      published={published}
      readable={node?.publishable ?? true}
      selected={panels.selected}
      chat={review.chat}
      tab={panels.tab}
      onTab={panels.setTab}
      quoted={panels.quoted}
      onClearQuote={() => panels.setQuoted(null)}
      onSent={panels.clearQuoting}
      onDraft={actions.askDraft}
      prefill={panels.prefill}
      onAsk={actions.askTheMac}
      onMention={actions.mention}
      insert={actions.insert}
      onMarked={actions.afterMarking}
    />
  );
}

export function SidePanel(of: PartDesk & { wide: boolean }) {
  return of.review.second.open ? <Reading {...of} /> : <Review {...of} />;
}
