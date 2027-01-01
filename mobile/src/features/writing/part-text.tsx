// The text itself: the editor and its page, its shape until the page has drawn it, and what is drawn over it or put into it from
// elsewhere (the words of a search, a quote of the material, a film that stayed on the Mac).
import { useCallback, useEffect, useRef, type RefObject } from 'react';
import { StyleSheet, Text, View } from 'react-native';

import { EditorView, type EditorHandle } from '../../editor/EditorView';
import { phoneCloud } from '../../copy/cloud-copy';
import { write } from '../../copy/copy';
import { noteTyping } from '../../platform/typing';
import { type Part } from '../../space/part';
import { holdPart, takeQuote, useWaitingQuote } from '../../space/quote';
import { usePalette, useScheme } from '../../theme/palette';
import { TextGaps } from '../../ui/skeletons';
import { AdditionLine } from '../roots/addition';
import { markFor, partOf } from '../search/open';
import { useTrip } from '../search/search-context';
import { toolStates } from './toolbar';
import type { PartDesk } from './use-part-actions';
import { Toolbar } from './write-parts';

/** How often the engine is told the author is still typing: a few times a minute at most. */
const TYPING_TELL_MS = 10_000;

/** She typed: the part is to be saved, what was read of it is old, and now and then the engine is told she is still at it. */
function useOnEdit({ screen, review }: PartDesk): () => void {
  const { space, session } = screen;
  const { saver } = session;
  const { typed } = review.now;
  const { later } = review.mentions;
  const told = useRef(0);
  return useCallback(() => {
    noteTyping();
    saver.current?.edited();
    typed();
    later();
    const at = Date.now();
    if (at - told.current > TYPING_TELL_MS) {
      told.current = at;
      space?.stillTyping();
    }
  }, [space, saver, typed, later]);
}

/** The page drew a text: what was waiting for it happens. */
function loading({ screen, review }: PartDesk, focus: boolean | undefined): () => void {
  const { handle, space, work, partId, part, shown } = screen;
  return () => {
    screen.setShown(true);
    sayFilmsElsewhere(space, handle.current, { work, part: partId }, part?.blocks ?? []);
    // Once, as the screen opens: a text that changed outside leaves her caret where it is.
    if (focus && !shown) handle.current?.send({ type: 'focus' });
    void review.comments.load();
    void review.mentions.refresh();
  };
}

export function PartText({ focus, ...desk }: PartDesk & { focus: boolean | undefined }) {
  const { screen, panels, review, actions } = desk;
  const { handle, session, node, part, view } = screen;
  const p = usePalette();
  const scheme = useScheme();
  const onEdit = useOnEdit(desk);
  const onLoaded = loading(desk, focus);
  useOverText(desk);

  return (
    <>
      {session.opened && 'missing' in session.opened ? (
        <Text testID="write-missing" style={{ padding: 20, color: p.ink2 }}>
          {write.missing}
        </Text>
      ) : (
        <EditorView
          ref={handle}
          testID="write-editor"
          shown={session.opened?.shown ?? null}
          part={node ? { textOnly: view?.textOnly ?? true, dash: view?.insert?.dash ?? false } : undefined}
          onBlockMenu={panels.setHeld}
          editable={!(part?.locked ?? false)}
          scheme={scheme}
          backgroundColor={p.paper}
          onEdit={onEdit}
          onEdits={session.typed}
          onLoaded={onLoaded}
          onLeaf={(id) => {
            review.comments.select(id, false);
            void actions.openPanel('comments');
          }}
          onSpellEdited={review.spelling.edited}
          onSpellMenu={review.spelling.open}
          onSelected={panels.setSelectedWords}
          versions={review.twoVersions.versions}
          onVersion={review.twoVersions.choose}
          onLost={session.lost}
        />
      )}
      <Waiting {...desk} />
    </>
  );
}

/** The shape of the text, until the page has drawn one or says there is none. */
function Waiting({ screen }: PartDesk) {
  const { shown, part, session } = screen;
  const p = usePalette();
  if (shown || (session.opened && 'missing' in session.opened)) return null;
  return (
    <View pointerEvents="none" style={[StyleSheet.absoluteFill, { paddingHorizontal: 16, backgroundColor: p.paper }]}>
      <TextGaps titled={part === null} />
    </View>
  );
}

/** Under the text: «Añadir a una raíz» over selected words, and the iPhone's toolbar on the keyboard. */
export function UnderText({ screen, panels, actions, wide, typing }: PartDesk & { wide: boolean; typing: boolean }) {
  const { part } = screen;
  return (
    <>
      {part === null ? null : <AdditionLine ctl={actions.addition} selected={panels.selectedWords && panels.panel === null} onAdd={() => void actions.addSelection()} />}
      {wide ? null : <Toolbar keyboard={typing} states={toolStates({ locked: part?.locked ?? false, open: part !== null })} onTool={(tool) => void actions.press(tool)} />}
    </>
  );
}

/** The words of the search's result are drawn over the text while the search is on, with nothing of the text changed, and a quote left
 * for this part goes in. */
function useOverText({ screen }: PartDesk) {
  const { handle, work, partId, part, shown } = screen;
  const hit = useTrip((result) => partOf(result) === partId);
  useEffect(() => {
    if (shown) handle.current?.send({ type: 'found', mark: hit ? markFor(hit) : null });
  }, [handle, shown, hit, part]);
  usePartForQuotes({ work, part: partId, held: part, editor: handle, shown });
}

/** A film too big for the copy stays on the Mac: its place in the text says so, and it is no broken link. */
function sayFilmsElsewhere(space: PartDesk['screen']['space'], editor: EditorHandle | null, held: { work: string; part: string }, blocks: Part['blocks']): void {
  const links = blocks.flatMap((block) => (block.kind === 'media' && block.fileKind === 'video' ? [block.path] : []));
  if (!space || !editor || links.length === 0) return;
  const missing = space.missingBeside(held.work, held.part, links.map((link) => fileNameDecoded(link).path));
  const names = links.filter((link) => missing.includes(fileNameDecoded(link).path)).map((link) => fileNameDecoded(link).name);
  if (names.length) editor.send({ type: 'elsewhere', names, words: phoneCloud.videoElsewhere });
}

/** A link of a text as the disk names it, and the name of its file. */
function fileNameDecoded(link: string): { path: string; name: string } {
  let path = link;
  try {
    path = decodeURIComponent(link);
  } catch {
    // A «%» of the name itself.
  }
  return { path, name: path.slice(path.lastIndexOf('/') + 1) };
}

/** «Citar en …» from the material: it learns which part takes a quote, and the quote left there goes in where the caret was. */
function usePartForQuotes({ work, part, held, editor, shown }: { work: string; part: string; held: Part | null; editor: RefObject<EditorHandle | null>; shown: boolean }) {
  const waiting = useWaitingQuote();
  const label = held?.label;
  const locked = held?.locked;
  useEffect(() => {
    if (label === undefined) return;
    holdPart(locked ? null : { work, id: part, name: label.split(' · ')[0] ?? label, label });
  }, [work, part, label, locked]);
  useEffect(() => {
    if (!shown || !held || held.locked || waiting !== part) return;
    const quote = takeQuote(part);
    if (quote) editor.current?.send({ type: 'quote', ...quote });
  }, [shown, held, waiting, part, editor]);
}
