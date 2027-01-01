// The part the writing screen holds (`features/writing/part-session.ts`), told when things happen: another part is asked for, the works are read
// again, she leaves the screen or the app, or comes back.
import { useFocusEffect, useNavigation } from 'expo-router';
import { useCallback, useEffect, useMemo, useReducer, useRef, type RefObject } from 'react';

import type { EditorHandle } from '../../editor/EditorView';
import { useSaveOnLeaving } from '../../space/leaving';
import { useSpace } from '../../space/space-context';
import { PartSession, type Asked } from './part-session';

export function useOpenPart(asked: Asked, handle: RefObject<EditorHandle | null>) {
  const { work, part } = asked;
  const { space, reading } = useSpace();
  const [, redraw] = useReducer((n: number) => n + 1, 0);
  // This screen's own route and the part it asks for: the router's calls are for the screen in front, which may be another.
  const own = { asked, navigation: useNavigation<{ replaceParams(to: Asked): void }>() };
  const route = useRef(own);
  route.current = own;
  // Without a space nothing is opened, so nothing is asked of it.
  const session = useMemo(
    () => new PartSession(space!, { page: () => handle.current, asked: () => route.current.asked, go: (to) => route.current.navigation.replaceParams(to), changed: redraw }),
    [space, handle],
  );

  // The iPad's sidebar stays on screen, and another part may be chosen in it.
  useEffect(() => void (space && session.open()), [space, session, work, part]);
  useEffect(() => () => session.close(), [session]);

  useSaveOnLeaving(() => session.putAway());

  // Leaving the screen saves what waits; coming back, or a sync that read the space again, looks at the file.
  useFocusEffect(
    useCallback(() => {
      void session.look();
      return () => void session.leave();
    }, [session]),
  );
  useEffect(() => void session.look(), [session, reading]);
  const saver = session.saver.current;
  useEffect(() => session.ask(), [session, saver, saver?.changedOutside, reading]);

  return session;
}
