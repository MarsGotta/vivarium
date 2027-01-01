// What another screen asks of the part, once it is in the page (`space/routes.ts`): to be approved, its versions, or a conversation of
// the chat. One the search found is read as this device holds it, which is where the search looked, at what was said.
import type { Show } from '../../space/routes';
import { useRequest } from '../../space/routes';
import { storedIn } from '../../space/stored-talk';
import { useTrip } from '../search/search-context';
import type { PartDesk } from './use-part-actions';

export interface Request {
  readonly asked?: string;
  readonly show?: Show;
  readonly conversation?: string;
}

export function useAsked(request: Request | undefined, arrived: boolean, { screen, panels, review, actions }: PartDesk) {
  const { space, work } = screen;
  const { chat, second } = review;
  const talk = useTrip((result) => result.place.area === 'conversations' && result.place.conversationId === request?.conversation);
  const openTalk = async (id: string) => {
    const stored = talk && space ? storedIn(space, work, id) : null;
    if (talk?.at.kind === 'message') panels.chatPlace.aim(talk.at.turnId);
    if (stored) chat.pick(stored);
    else await chat.openById(id);
    await actions.openChat();
  };
  const ask = () => {
    if (request?.show === 'approve') void second.approve();
    else if (request?.show) void actions.openPanel(request.show);
    else if (request?.conversation) void openTalk(request.conversation);
  };
  useRequest(request?.asked, ask, arrived);
}
