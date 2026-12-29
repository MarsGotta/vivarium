// Bringing one thing of a page into sight: the page gives its scroll, and what has to be seen asks for it when it appears.
import { type ComponentRef, createContext, type ReactNode, type RefObject, useContext, useEffect, useMemo, useRef } from 'react';
import type { ScrollView, View } from 'react-native';

type Seen = ComponentRef<typeof View>;
type Scroll = ComponentRef<typeof ScrollView>;
type Bring = (what: Seen) => void;

/** How much of the page stays over what is brought into sight. */
const OVER = 96;

const Bringing = createContext<Bring>(() => undefined);

/** Around what a page draws; `scroll` is the page's own. */
export function Bringer({ scroll, children }: { scroll: RefObject<Scroll | null>; children: ReactNode }) {
  const bring = useMemo<Bring>(
    () => (what) => {
      const inside = scroll.current?.getInnerViewRef();
      if (inside) what.measureLayout(inside, (_left, top) => scroll.current?.scrollTo({ y: Math.max(0, top - OVER), animated: false }));
    },
    [scroll],
  );
  return <Bringing.Provider value={bring}>{children}</Bringing.Provider>;
}

/** For what has to be seen while `wanted` holds: the reference it takes. */
export function useBrought(wanted: boolean): RefObject<Seen | null> {
  const bring = useContext(Bringing);
  const what = useRef<Seen>(null);
  useEffect(() => {
    if (wanted && what.current) bring(what.current);
  }, [wanted, bring]);
  return what;
}
