// P5 Escribir una parte: the desktop's editor in a WebView on paper, with the engine saving what the author writes. The iPhone draws
// the navigation bar, the part's name, its meta line, the folded Preparar line, the text and the toolbar on the keyboard; the iPad
// draws the sidebar beside it (the shell), a bar over the text and a column of text 620 points wide. The author's words are saved
// as the desktop saves them (two seconds after the last edit) through the engine's store, and never over a file that changed.
//
// This puts its pieces together: the part its session holds (`use-part-on-screen`, `part-session`), what is open over it
// (`use-part-panels`), its review (`use-part-review`), what she does with them (`use-panel-actions`, `use-part-actions`), and the views.
import { Animated, View, useWindowDimensions } from 'react-native';

import { shellFor } from '../../platform/layout';
import { useKeyboard } from '../../platform/use-keyboard';
import { usePalette } from '../../theme/palette';
import { NoticeBar } from '../../ui/board';
import { useInsets } from '../../ui/insets';
import type { PanelName } from './panels';
import { useWordsOf } from '../../space/use-words-of';
import { SearchStrip } from '../search/strip';
import { partOf } from '../search/open';
import { PartHeader } from './part-header';
import { PartSheets, imageAdder } from './part-sheets';
import { PartText, UnderText } from './part-text';
import { PartTopBar } from './part-top-bar';
import { SidePanel } from './side-panel';
import { useAsked, type Request } from './use-asked';
import { usePanelActions } from './use-panel-actions';
import { usePartActions, type PartDesk } from './use-part-actions';
import { usePartOnScreen } from './use-part-on-screen';
import { usePartPanels } from './use-part-panels';
import { usePartReview } from './use-part-review';

// A launch of the screenshots and the journeys is carried out only in a build made with EXPO_PUBLIC_E2E=1; a normal build holds none of it.
const useWriteLaunch: (launch: WriteLaunch, desk: PartDesk, header: { readonly add: () => void; readonly save: () => void }) => 'actions' | 'describe' | undefined =
  process.env.EXPO_PUBLIC_E2E === '1' ? (require('../../e2e/write-launch') as typeof import('../../e2e/write-launch')).useWriteLaunch : () => undefined;

/** What a launch of the screenshots and the journeys asks of this screen (`e2e/write-launch.ts`). */
export interface WriteLaunch {
  /** A proof run of the launch hook. */
  readonly proof?: 'editor' | 'save' | 'spelling' | 'rotate';
  /** Opens with a review in front, as the author would by pressing its tool. */
  readonly panel?: PanelName | 'close' | 'chat' | 'draft' | 'approve';
  /** Opens with the menu of this marked word in front, as pressing it does. */
  readonly spell?: string;
  /** What the launch asks of the chat. */
  readonly asks?: { readonly ask?: string; readonly apply?: boolean; readonly draft?: string };
  /** What the launch opens besides a panel: «Añadir a una raíz» on these words, at this step, or «Uno a uno». */
  readonly opens?: { keep?: string; keepAs?: string; step?: boolean; cover?: string; outputs?: string };
}

export interface WriteProps extends WriteLaunch {
  readonly work: string;
  /** The document id the engine resolves, such as `branches/ep1-first-tide/ch-01-nora/part-1.md`. */
  readonly part: string;
  /** What a document of the work is called, when the file is one (the engine names it by its file). */
  readonly title?: string;
  /** Opens with the caret in the text and the keyboard up, as a part the author is going to write in. */
  readonly focus?: boolean;
  /** What another screen asks of the part (`space/routes.ts`). */
  readonly request?: Request;
}

/** Everything the views are drawn from, about one work and part. */
function usePartDesk({ work, part, title }: WriteProps, wide: boolean): PartDesk {
  const screen = usePartOnScreen({ work, part, title });
  const panels = usePartPanels(screen.hold);
  const review = usePartReview(screen, panels, wide);
  const acts = usePanelActions(screen, panels, review);
  const actions = usePartActions(screen, panels, review, acts);
  return { screen, panels, review, actions };
}

export function Write(props: WriteProps) {
  const p = usePalette();
  const insets = useInsets();
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const keyboard = useKeyboard();
  useWordsOf(props.work);
  const desk = usePartDesk(props, wide);
  const { screen, panels, review } = desk;
  const { part, partId, work } = screen;
  /** The part she pressed is in the page by now, and what was of the last one is gone. */
  const arrived = part !== null && work === props.work && partId === props.part && panels.cleared === screen.hold;
  useAsked(props.request, arrived, desk);
  const opensImage = useWriteLaunch(props, desk, { add: imageAdder(desk, width, insets.top), save: () => void review.outputs.save() });

  // One tree for both layouts: the editor and its page keep their place when the window crosses the breakpoint (Split View, Slide Over,
  // Stage Manager, an iPhone turned), so what she typed and has not saved yet, her selection and her undo history stay where they are.
  // Only the styles and the bars around the text change.
  return (
    <View testID="write" style={{ flex: 1, flexDirection: wide ? 'row' : 'column', backgroundColor: p.paper }}>
      <View style={{ flex: 1, minWidth: 0, paddingTop: insets.top }}>
        <PartTopBar {...desk} wide={wide} />
        <SearchStrip here={(result) => partOf(result) === partId} />
        <Animated.View style={{ flex: 1, paddingBottom: keyboard.height }}>
          <View style={wide ? { flex: 1, width: '100%', maxWidth: 620 + 56, alignSelf: 'center', paddingHorizontal: 28 } : { flex: 1 }}>
            <PartHeader {...desk} wide={wide} typing={keyboard.shown} opensImage={opensImage} />
            {/* The page keeps 16 points each side for the iPhone's edges; on the iPad the column's own 28 hold the text under the title. */}
            <View style={{ flex: 1, marginHorizontal: wide ? -16 : 0 }}>
              <PartText {...desk} focus={props.focus} />
            </View>
            <NoticeBar notice={review.cover.notice} onDone={review.cover.hush} />
          </View>
          <UnderText {...desk} wide={wide} typing={keyboard.shown} />
        </Animated.View>
      </View>
      <SidePanel {...desk} wide={wide} />
      <PartSheets {...desk} wide={wide} width={width} top={insets.top} />
    </View>
  );
}
