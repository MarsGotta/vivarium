// How the app and her text look on this device, as every screen and the editor's page read it. What keeps it and brings in the
// Mac's part of it is in `features/settings/look-provider.tsx`.
import { createContext, useContext } from 'react';
import type { Appearance, TextSettings } from '@engine/bindings';

import { DEFAULT_TEXT } from './default-text';

export interface Look {
  readonly appearance: Appearance;
  readonly text: TextSettings;
  readonly chooseAppearance: (next: Appearance) => void;
  readonly chooseText: (next: TextSettings) => void;
  /** The last change could not be kept. */
  readonly failed: boolean;
}

export const LookContext = createContext<Look>({ appearance: 'system', text: DEFAULT_TEXT, chooseAppearance: () => undefined, chooseText: () => undefined, failed: false });

export const useLook = (): Look => useContext(LookContext);
