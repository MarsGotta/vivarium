// What the shell tells the screens inside it about the iPad's sidebar: whether it is in sight and how to bring it back, so that each
// bar draws «Mostrar lateral» only while it is folded and each column at the right knows the room it has.
import { createContext, useContext } from 'react';
import { useWindowDimensions } from 'react-native';

import { barWords, panelPlacement, partBar, type PartBar } from '../platform/layout';

export interface Side {
  /** The route of the shell that is open. */
  readonly here: string;
  readonly shown: boolean;
  readonly show: () => void;
}

/** Outside the shell (a screen drawn alone) the sidebar counts as in sight, which is how it opens. */
const Context = createContext<Side>({ here: '', shown: true, show: () => undefined });

export const SideProvider = Context.Provider;

export function useSide(): Side {
  return useContext(Context);
}

/** Where the column at the right goes in this window, with the sidebar as it is now. */
export function usePanelPlacement(): 'beside' | 'over' {
  const { width } = useWindowDimensions();
  return panelPlacement(width, useSide().shown);
}

/** Whether the bar over the detail says its actions in words; `panel` is whether the column at the right is open. */
export function useBarWords(panel = false): boolean {
  const { width } = useWindowDimensions();
  return barWords(width, useSide().shown, panel);
}

/** What the bar over a part has room for; `column` is whether anything is open at the right. */
export function usePartBar(column: boolean, approve?: string): PartBar {
  const { width } = useWindowDimensions();
  return partBar(width, useSide().shown, column, approve);
}
