// The bar over the text: the iPad's, with its tools, and the iPhone's way back, chat and «⋯».
import { router } from 'expo-router';
import { useCallback } from 'react';
import { es } from '@ui/copy/es';

import { write } from '../../copy/copy';
import { IconButton } from '../../ui/kit';
import { NavBar } from '../../ui/phone';
import { partOf } from '../search/open';
import { useTrip } from '../search/search-context';
import { useTravel } from '../search/use-travel';
import { toolStates } from './toolbar';
import type { PartDesk } from './use-part-actions';
import { WriteBar } from './write-parts';

function PadBar({ screen, panels, actions }: PartDesk) {
  const { part, label } = screen;
  const { barRoom, barFit, textMenu } = actions;
  return (
    <WriteBar
      crumb={part?.parent ?? null}
      title={label}
      reviewReady={toolStates({ locked: part?.locked ?? false, open: part !== null }).review === 'ready'}
      room={barRoom}
      panelOpen={panels.panel === 'comments'}
      onReview={() => void actions.press('review')}
      onMore={() => panels.setMenu(true)}
      onPanel={() => (panels.panel === 'comments' ? actions.closePanel() : void actions.openChat())}
      onDraft={actions.askDraft}
      onPublish={actions.markable ? () => void actions.publishPart() : undefined}
      gender={screen.gender}
      approve={textMenu.approve ? { label: textMenu.approve, press: actions.approveText } : undefined}
      dropped={barFit.dropped}
      onTight={barFit.drop}
    />
  );
}

function PhoneBar({ screen, panels, actions }: PartDesk) {
  const { part, partId, session } = screen;
  /** The result of the search she was taken to this text by, while the search is on. */
  const hit = useTrip((result) => partOf(result) === partId);
  const toSearch = useTravel().back;
  const back = useCallback(async () => {
    if (!(await session.leave())) return;
    if (hit) toSearch();
    else router.back();
  }, [hit, toSearch, session]);
  return (
    <NavBar
      back={{ label: hit ? es.search.strip.backShort : (part?.parent ?? write.back), onPress: () => void back() }}
      actions={
        <>
          <IconButton name="message-square-text" label={write.chat} onPress={() => void actions.openChat()} disabled={part === null} testID="nav-comments" />
          <IconButton name="ellipsis" label={write.more} onPress={() => panels.setMenu(true)} disabled={part === null} testID="nav-more" />
        </>
      }
    />
  );
}

export function PartTopBar({ wide, ...desk }: PartDesk & { wide: boolean }) {
  return wide ? <PadBar {...desk} /> : <PhoneBar {...desk} />;
}
