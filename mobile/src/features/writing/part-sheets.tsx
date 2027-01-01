// What opens over the writing screen besides its side panel: the menus of a word, a block and «⋯», the header image, the iPad's chat at
// the whole screen, «Añadir a una raíz», the close of the cycle, the box of a draft and the notices.
import { router } from 'expo-router';

import { approvedWord } from '@ui/rules/phrases';
import { carriesCover } from '@ui/rules/writing/cover';

import { places, write } from '../../copy/copy';
import { toolsFor } from '../../platform/bar-fit';
import { openMap } from '../../space/routes';
import { NoticeBar } from '../../ui/board';
import { GUIDE_ID } from '../documents/docs';
import { PublishWork } from '../publishing/PublishWork';
import { CycleClose } from '../review/close';
import { Addition } from '../roots/addition';
import { WholeChat } from '../team/chat-window';
import { BlockMenu } from './block-menu';
import { CoverPopup } from './cover-popup';
import { DraftAsk } from './draft';
import { PartMenu } from './part-menu';
import { useSearchAll } from './side-panel';
import { SpellingMenu } from './spelling-menu';
import type { PartDesk } from './use-part-actions';
import { VersionsAsked } from './write-cloud';

type Sheets = PartDesk & { readonly wide: boolean; readonly width: number; readonly top: number };

function Whole({ screen, panels, review, actions }: PartDesk) {
  const { space, work, hold, part, label } = screen;
  const searchAll = useSearchAll();
  const leaving = (then: () => void) => () => {
    panels.setWhole(false);
    then();
  };
  return (
    <WholeChat
      chat={review.chat}
      space={space}
      place={panels.chatPlace}
      hold={hold}
      part={part ? label : null}
      quoted={panels.quoted}
      onClearQuote={() => panels.setQuoted(null)}
      onSent={panels.clearQuoting}
      onDraft={leaving(actions.askDraft)}
      prefill={panels.prefill}
      onBack={() => panels.setWhole(false)}
      onSearch={(asked) => leaving(() => searchAll(asked))()}
      pages={[
        { label: places.map, icon: 'waypoints', open: leaving(() => openMap(work)) },
        { label: places.metrics, icon: 'chart-column', open: leaving(() => router.push({ pathname: '/metricas', params: { work } })) },
      ]}
    />
  );
}

/** «Añadir imagen de cabecera», from «⋯»: the three places to take it from, under the bar. */
export function imageAdder({ panels, review }: PartDesk, width: number, top: number): () => void {
  return () => {
    panels.setMenu(false);
    review.cover.show('sources', { x: width, y: top + 46, width: 0, height: 0 });
  };
}

/** What «⋯» lists after its own rows: «Revisar» and «Borrador» while the iPad's bar leaves them out, then the text's entries. */
function moreRows({ panels, actions, wide }: Sheets) {
  const { barRoom, barFit, textMenu } = actions;
  if (!wide) return textMenu.more;
  const barTools = [
    { id: 'review', label: write.bar.review, onPress: () => (panels.setMenu(false), void actions.press('review')) },
    { id: 'draft', label: write.bar.draft, onPress: () => (panels.setMenu(false), actions.askDraft()) },
  ];
  return [...toolsFor(barTools, barRoom.tools === false ? 2 : barFit.dropped), ...textMenu.more];
}

/** A part that carries a header image and has none yet. A published one gets no new one. */
function takesImage({ screen: { node, published }, review }: PartDesk): boolean {
  return node !== undefined && carriesCover(node) && !published && review.cover.held.cover === null;
}

/** «⋯», with what the bar leaves out. */
function More(of: Sheets) {
  const { screen, panels, review, actions, wide } = of;
  const { part, partId, published, gender } = screen;
  const { barRoom, textMenu, markable } = actions;
  return (
    <PartMenu
      visible={panels.menu}
      published={published}
      gender={gender}
      inBar={wide && barRoom.publish && markable}
      onClose={() => panels.setMenu(false)}
      onPick={() => void actions.publishPart()}
      onApprove={part?.status === 'draft' && !(wide && review.together) ? actions.approveText : undefined}
      approveLabel={textMenu.approve}
      onVersions={partId === GUIDE_ID ? undefined : () => (panels.setMenu(false), void actions.openPanel('versions'))}
      together={review.together}
      more={moreRows(of)}
      onAddImage={takesImage(of) ? imageAdder(of, of.width, of.top) : undefined}
    />
  );
}

/** The close of a part's cycle, and the box that asks for a draft. */
function Closing({ screen, panels, review, actions }: PartDesk) {
  const { work, partId, label, gender, published, node, session } = screen;
  return (
    <>
      <CycleClose
        visible={panels.closing}
        work={work}
        part={partId}
        label={label}
        gender={gender}
        published={published}
        approved={approvedWord(node)}
        saver={session.saver}
        onClose={() => panels.setClosing(false)}
      />
      <DraftAsk visible={panels.askingDraft} onClose={() => panels.setAskingDraft(false)} onAsk={actions.draftHere} />
    </>
  );
}

export function PartSheets(of: Sheets) {
  const { screen, panels, review, actions, wide } = of;
  const { handle, work, gender, frozen } = screen;
  const { spelling, cover } = review;
  const { textMenu } = actions;
  return (
    <>
      <SpellingMenu menu={spelling.menu} onUse={(text) => void spelling.use(text)} onKeep={spelling.keep} onIgnore={spelling.ignore} onDismiss={spelling.dismiss} />
      <CoverPopup cover={cover} wide={wide} frozen={frozen} />
      {panels.whole && wide ? <Whole {...of} /> : null}
      <Addition ctl={actions.addition} catalogue={review.mentions.catalogue} wide={wide} gender={gender} />
      <More {...of} />
      <NoticeBar notice={review.second.notice} onDone={review.second.hush} />
      <NoticeBar notice={textMenu.notice} onDone={textMenu.hush} />
      <VersionsAsked versions={review.twoVersions} wide={wide} />
      <BlockMenu
        block={panels.held}
        onClose={() => panels.setHeld(null)}
        onAct={(act, index) => handle.current?.send({ type: 'blockAct', act, index })}
        onAddToRoot={(words) => {
          review.mentions.loadRoots();
          void actions.addition.open(words);
        }}
      />
      {textMenu.publishing ? <PublishWork work={work} onClose={textMenu.donePublishing} /> : null}
      <Closing {...of} />
    </>
  );
}
