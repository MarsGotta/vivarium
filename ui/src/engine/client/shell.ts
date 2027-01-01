// The windows of the app: their menus, their place on the screen and what one says to another.
import { getCurrentWindow } from '@tauri-apps/api/window';
import { call, emit, listen, noteTrouble } from '../call';
import type { PlaceKind, SystemPane } from '../bindings';

/** A form half filled in, as one window of the app hands it to another. */
export interface HandedForm {
  readonly key: string;
  readonly name: string;
  readonly value: unknown;
  readonly begun: unknown;
}

export const shell = {
  noteTrouble,
  // What the app is told when it asks whether it may close: the text is saved, or there was none; or something keeps it open.
  confirmClose: () => call<void>('confirm_close'),
  keepOpen: () => call<void>('keep_open'),
  // The app's clock, in seconds since 1970: the system's, or the one a debug build was told to read.
  clockNow: () => call<number>('clock_now'),
  /** Asks the main window to open a place of a work, from the Settings window. */
  showPlaceInMain: (workId: string, kind: PlaceKind, id: string) => call<void>('show_place_in_main', { workId, kind, id }),
  onOpenPlaceRequest: (handler: (request: { workId: string; kind: PlaceKind; id: string }) => void): Promise<() => void> =>
    listen<{ workId: string; kind: PlaceKind; id: string }>('open-place', (event) => handler(event.payload)),
  // Without a parent the branch goes at the top of the work.
  setFocusChrome: (focused: boolean) => call<void>('set_focus_chrome', { focused }),
  /** Tells the macOS menu which of its actions the screen can do now. */
  setMenuState: (enabled: string[], words: Record<string, string>) => call<void>('set_menu_state', { enabled, words }),
  /** Calls `handler` with the action the author chose in the macOS menu. Returns how to stop. */
  onAppMenu: (handler: (action: string) => void): Promise<() => void> =>
    listen<string>('app-menu', (event) => handler(event.payload)),
  /** Brings the main window to the front. */
  showMainWindow: () => call<void>('show_main_window'),
  /** The pixels of the screen this window is on to each of its points. */
  screenScale: () => getCurrentWindow().scaleFactor(),
  /** Calls `handler` when the window moves to a screen with another scale. Returns how to stop. */
  onScreenScale: (handler: (scale: number) => void): Promise<() => void> =>
    getCurrentWindow().onScaleChanged(({ payload }) => handler(payload.scaleFactor)),
  /** Keeps this window's zoom while the author holds the slider of the size in it, or lets it follow her size again. */
  holdWindowZoom: (held: boolean) => call<void>('hold_window_zoom', { held }),
  /** Calls `handler` with whether this window is in full screen now, and again after each change of its size. Returns how to stop. */
  onFullScreen: (handler: (full: boolean) => void): Promise<() => void> => {
    const window = getCurrentWindow();
    const tell = (): void => void window.isFullscreen().then(handler, () => undefined);
    tell();
    return window.onResized(tell);
  },
  /** Opens the Settings window beside this one, or brings it to the front when it is open. */
  openSettings: () => call<void>('open_settings'),
  /** Takes the author to a page of System Settings. */
  openSystemSettings: (pane: SystemPane) => call<void>('open_system_settings', { pane }),
  /** What is half filled in the window of Ajustes goes to the main one, which stays when that one closes. */
  settingsForms: (forms: readonly HandedForm[]) => emit('settings-forms', forms),
  onSettingsForms: (handler: (forms: readonly HandedForm[]) => void): Promise<() => void> =>
    listen<readonly HandedForm[]>('settings-forms', (event) => handler(event.payload)),
  /** The window of Ajustes has opened and asks for what was left half filled in it; the main one answers with it. */
  askSettingsForms: () => emit('settings-forms-wanted'),
  onSettingsFormsAsked: (handler: () => void): Promise<() => void> => listen('settings-forms-wanted', () => handler()),
  returnSettingsForms: (forms: readonly HandedForm[]) => emit('settings-forms-kept', forms),
  onSettingsFormsReturned: (handler: (forms: readonly HandedForm[]) => void): Promise<() => void> =>
    listen<readonly HandedForm[]>('settings-forms-kept', (event) => handler(event.payload)),
  /** Calls `handler` each time the window or the app is asked to close. Returns how to stop. */
  onCloseRequested: (handler: () => void): Promise<() => void> => listen('close-requested', () => handler()),
};
