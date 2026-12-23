// How the app and her text look on this device: the desktop's own settings of the space (`appearance` and `text_settings`), read and
// kept through the bridge, and applied here. The theme is the app's colour scheme (`Appearance.setColorScheme`, which the system's bars,
// the keyboard and every screen follow); the font and the size reach the editor's page. When the Mac answers, her dictionary and the
// norm rules it keeps are brought in, so the phone's spelling marks what hers does.
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { Appearance as Scheme } from 'react-native';
import type { Appearance, TextSettings } from '@engine/bindings';

import { DEFAULT_TEXT, colorSchemeOf, parseAppearance, parseText, spellingReadCall } from '../model/settings';
import { useAi } from './ai-context';
import { useHub } from './hub-context';
import { useSpace } from './space-context';

export interface Look {
  readonly appearance: Appearance;
  readonly text: TextSettings;
  readonly chooseAppearance: (next: Appearance) => void;
  readonly chooseText: (next: TextSettings) => void;
  /** The last change could not be kept. */
  readonly failed: boolean;
}

const Context = createContext<Look>({ appearance: 'system', text: DEFAULT_TEXT, chooseAppearance: () => undefined, chooseText: () => undefined, failed: false });

export const useLook = (): Look => useContext(Context);

/** What the bridge's `Space` offers for this (`crates/mobile/src/settings.rs`). */
interface LookSpace {
  appearance(next: string | undefined): string;
  textSettings(nextJson: string | undefined): string;
}

function read<T>(call: () => T, otherwise: T): T {
  try {
    return call();
  } catch {
    return otherwise;
  }
}

export function LookProvider({ children }: { children: ReactNode }) {
  const { space, reading } = useSpace();
  const { state: link } = useHub();
  const { client } = useAi();
  const port = space as unknown as LookSpace | null;
  // The space is open from the first frame: what it keeps is read once, before anything is drawn with it.
  const [appearance, setAppearance] = useState<Appearance>(() => (port ? read(() => parseAppearance(port.appearance(undefined)), 'system' as Appearance) : 'system'));
  const [text, setText] = useState<TextSettings>(() => (port ? read(() => parseText(port.textSettings(undefined)), DEFAULT_TEXT) : DEFAULT_TEXT));
  const [failed, setFailed] = useState(false);
  const kept = useRef(appearance);

  useEffect(() => {
    // «Como el sistema» is how the app starts: only a choice of hers is applied, so a screenshot's own scheme is left as it is.
    if (kept.current !== 'system') Scheme.setColorScheme(colorSchemeOf(kept.current));
  }, []);

  // Her dictionary and the norm rules are the Mac's: each time the Mac answers, the phone keeps what it says (with what she changed
  // here and the Mac has not taken laid over it). A phone that holds no space yet has its first copy to make before.
  const holds = (reading?.works.length ?? 0) > 0;
  useEffect(() => {
    if (link.kind === 'connected' && client && holds) void client.ask(spellingReadCall(), false);
  }, [link.kind, client, holds]);

  const chooseAppearance = useCallback(
    (next: Appearance) => {
      if (!port) return;
      try {
        setAppearance(parseAppearance(port.appearance(next)));
        Scheme.setColorScheme(colorSchemeOf(next));
        setFailed(false);
      } catch {
        setFailed(true);
      }
    },
    [port],
  );

  const chooseText = useCallback(
    (next: TextSettings) => {
      if (!port) return;
      try {
        setText(parseText(port.textSettings(JSON.stringify(next))));
        setFailed(false);
      } catch {
        setFailed(true);
      }
    },
    [port],
  );

  const value = useMemo<Look>(() => ({ appearance, text, chooseAppearance, chooseText, failed }), [appearance, text, chooseAppearance, chooseText, failed]);
  return <Context.Provider value={value}>{children}</Context.Provider>;
}
