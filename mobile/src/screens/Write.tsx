// P5 Escribir una parte: the desktop's editor in a WebView on paper, with the engine saving what the author writes. The iPhone draws
// the navigation bar, the part's name, its meta line, the folded Preparar line, the text and the toolbar on the keyboard; the iPad
// draws the sidebar beside it (the shell), a bar over the text and a column of text 620 points wide. The author's words are saved
// as the desktop saves them (two seconds after the last edit) through the engine's store, and never over a file that changed.
import { router, useFocusEffect } from 'expo-router';
import { useCallback, useEffect, useMemo, useReducer, useRef, useState, type RefObject } from 'react';
import { Animated, AppState, Pressable, Text, View, useWindowDimensions } from 'react-native';
import { es, agree, fill } from '@ui/copy/es';
import { outsideBody, outsideTitle } from '@ui/rules/phrases';
import { firstSentences, namesList, planExcerpt, castOf, practiceLine, shortName } from '@ui/rules/preparation';
import type { TypeInfo } from '@engine/bindings';
import { WINDOW_TIMERS } from '@ui/rules/autosave';

import { EditorView, type EditorHandle } from '../editor/EditorView';
import { savedFrom } from '../lib/part-bridge';
import { useSpace } from '../lib/space-context';
import { notifySaved } from '../lib/sync-events';
import { useSync } from '../lib/use-sync';
import { shellFor } from '../model/layout';
import { write } from '../model/copy';
import { metaLine, parsePart, prepareLine, type Part } from '../model/part';
import { PartSaver } from '../model/saver';
import { toolStates, type ToolId } from '../model/toolbar';
import { conflictOf } from '../model/sync';
import { sync as syncWords } from '../model/copy';
import { NavBar } from '../shell/phone';
import { usePalette, useScheme } from '../theme/palette';
import { Btn, Card, IconButton } from '../ui/kit';
import { CycleClose } from '../review/close';
import { ReviewPanel, type CommentsTab, type PanelName } from '../review/panels';
import { SpellingMenu } from '../review/spelling-menu';
import { useSpelling } from '../review/use-spelling';
import { DraftAsk, DraftBlock } from '../review/draft';
import { useChat, type Quoted } from '../review/use-chat';
import { useDraft } from '../review/use-draft';
import { useAi } from '../lib/ai-context';
import { useCheck, useComments, useMentions, usePublish, type ReviewPorts } from '../review/use-review';
import { openRoot } from './Roots';
import { MetaLine, PartTitle, PrepareLine, Toolbar, WideBar, useKeyboard, type PrepareCard } from './write-parts';
import { useInsets } from '../ui/insets';

// The proof runs exist only in a build made with EXPO_PUBLIC_E2E=1; a normal build holds none of them.
const e2e =
  process.env.EXPO_PUBLIC_E2E === '1'
    ? {
        editor: (require('../e2e/editor-proof') as typeof import('../e2e/editor-proof')).runProof,
        save: (require('../e2e/save-proof') as typeof import('../e2e/save-proof')).runSaveProof,
        spelling: (require('../e2e/spelling-proof') as typeof import('../e2e/spelling-proof')).runSpellingProof,
        rotate: (require('../e2e/rotate-proof') as typeof import('../e2e/rotate-proof')).runRotateProof,
        asks: (require('../e2e/ask') as typeof import('../e2e/ask')).useLaunchAsks,
      }
    : null;

export interface WriteProps {
  readonly work: string;
  /** The document id the engine resolves, such as `branches/ep1-first-tide/ch-01-nora/part-1.md`. */
  readonly part: string;
  /** What a document of the work is called, when the file is one (the engine names it by its file). */
  readonly title?: string;
  /** A proof run of the launch hook: set only in a build made with `EXPO_PUBLIC_E2E=1`. */
  readonly proof?: 'editor' | 'save' | 'spelling' | 'rotate';
  /** Opens with the caret in the text and the keyboard up, as a part the author is going to write in. */
  readonly focus?: boolean;
  /** Opens with a review in front, as the author would by pressing its tool: a launch of the screenshots and the journeys. */
  readonly panel?: PanelName | 'close' | 'chat' | 'draft';
  /** Opens with the menu of this marked word in front, as pressing it does: a launch of the screenshots and the journeys. */
  readonly spell?: string;
  /** What a launch of the screenshots asks of the chat; read only in a build made with `EXPO_PUBLIC_E2E=1`. */
  readonly asks?: { readonly ask?: string; readonly apply?: boolean; readonly draft?: string };
}

/** How often the engine is told the author is still typing: a few times a minute at most. */
const TYPING_TELL_MS = 10_000;

export function Write({ work, part: partId, title, proof, focus, panel: firstPanel, spell, asks }: WriteProps) {
  const p = usePalette();
  const scheme = useScheme();
  const insets = useInsets();
  const { width } = useWindowDimensions();
  const { space, reading } = useSpace();
  const sync = useSync();
  const wide = shellFor(width) === 'sidebar';
  const handle = useRef<EditorHandle>(null);
  const keyboard = useKeyboard();
  const [, redraw] = useReducer((n: number) => n + 1, 0);
  const [opened, setOpened] = useState<{ part: Part } | { failure: string } | null>(null);
  const [theirsAt, setTheirsAt] = useState<number | null>(null);
  const saver = useRef<PartSaver | null>(null);
  /** The part the editor holds, which is not the one in the route while the last one is being saved. */
  const opening = useRef<{ work: string; part: string } | null>(null);
  const toldTyping = useRef(0);
  const [panel, setPanel] = useState<PanelName | null>(null);
  const [closing, setClosing] = useState(false);
  const review = useRef<unknown>(null);
  const [tab, setTab] = useState<CommentsTab>('comments');
  const [quoted, setQuoted] = useState<Quoted | null>(null);
  const [prefill, setPrefill] = useState<string | null>(null);
  const [askingDraft, setAskingDraft] = useState(false);

  /** Opens the part of the route, or `held`, the one the editor holds while the route has moved on. */
  const open = useCallback((held?: { work: string; part: string } | null) => {
    if (!space) return null;
    try {
      // The part's blocks come from the engine, which also holds the bytes: the screen never turns the file into a string.
      return parsePart(space.openPart(held?.work ?? work, held?.part ?? partId));
    } catch (error) {
      setOpened({ failure: String(error) });
      return null;
    }
  }, [space, work, partId]);

  // Another part was chosen (the iPad's sidebar stays on screen), or a sync took this one to another place: what she typed is saved first, while the editor still
  // holds it, and only then is the other loaded. If it cannot be saved, she stays where her text is.
  useEffect(() => {
    if (!space) return undefined;
    let live = true;
    void (async () => {
      const old = saver.current;
      if (old && opening.current) {
        await old.flush();
        if (!live) return;
        if (old.state === 'unsaved') {
          router.setParams({ work: opening.current.work, part: opening.current.part });
          return;
        }
      }
      if (!live) return;
      const first = open();
      if (!first) return;
      opening.current = { work, part: partId };
      setOpened({ part: first });
      setTheirsAt(null);
      saver.current = new PartSaver(
        {
          edits: async () => {
            const held = await (handle.current as EditorHandle).edits();
            // Where the comments sit in the text she edited goes with the save, so that they follow her words.
            review.current = held.review;
            return held.edits;
          },
          save: (edits, revision, keepMine) => {
            // A sync may have taken the part to another place while she writes in it: her words go with it.
            const at = opening.current ?? { work, part: partId };
            const saved = savedFrom(space.savePart(at.work, at.part, JSON.stringify(edits), revision, keepMine, review.current ? JSON.stringify(review.current) : undefined));
            if (saved.result === 'saved') notifySaved();
            return saved;
          },
          acknowledge: (edits) => handle.current?.send({ type: 'acknowledge', edits }),
          changed: redraw,
        },
        first.revision,
        WINDOW_TIMERS,
      );
      redraw();
    })();
    return () => {
      live = false;
    };
  }, [open, space, work, partId]);

  // What was written and is in no version yet goes into one when the app leaves the screen: the Mac records the same at its close.
  useEffect(() => {
    const subscription = AppState.addEventListener('change', (state) => {
      if (state === 'active') return;
      void saver.current?.flush().then(() => space?.recordVersion());
    });
    return () => subscription.remove();
  }, [space]);

  const part = opened && 'part' in opened ? opened.part : null;
  const tools = toolStates({ locked: part?.locked ?? false, open: part !== null });
  const nodes = reading?.views[work]?.nodes ?? [];
  const current = saver.current;
  const words = current?.reading?.words ?? part?.words ?? 0;
  const minutes = current?.reading?.readingMinutes ?? part?.readingMinutes ?? 1;
  const card = useMemo<PrepareCard | null>(() => (part ? prepareCard(part, nodes) : null), [part, nodes]);

  const back = useCallback(async () => {
    // A file that changed on disk keeps her text on the screen until she chooses: nothing is dropped behind her.
    if (saver.current?.changedOutside) return;
    await saver.current?.flush();
    router.back();
  }, []);

  /** Shows the file as it is now in place of the editor's text: her choice, or a page that no longer holds any. */
  const seeTheirs = useCallback(() => {
    const next = open(opening.current);
    if (!next) return;
    setOpened({ part: next });
    saver.current?.reread(next.revision);
    setTheirsAt(null);
  }, [open]);

  const { reread, lookAgain } = useOutsideWrites(space, saver, opening, seeTheirs);
  // Leaving the screen saves what waits; coming back, or a sync that read the space again, looks at the file.
  const look = useRef(lookAgain);
  look.current = lookAgain;
  useFocusEffect(
    useCallback(() => {
      void look.current();
      return () => void saver.current?.flush();
    }, []),
  );
  useEffect(() => void look.current(), [reading]);

  // The review of the part: comments, the checks without a model, the names of the roots and publishing. Each reads and changes the part
  // through the engine over the revision she saved.
  const spelling = useSpelling({ space, work, part: partId, editor: handle });
  const marked = useRef<readonly string[]>([]);
  marked.current = spelling.words;
  const ports = useMemo<ReviewPorts>(() => ({ space, work, part: partId, editor: handle, saver, reread, flagged: () => marked.current }), [space, work, partId, reread]);
  const comments = useComments(ports);
  const check = useCheck(ports);
  const publish = usePublish(ports);
  const mentions = useMentions(ports);
  const chat = useChat(ports);
  const draft = useDraft(ports);
  const { standing } = useAi();
  /** Where a draft goes: the caret, or, with none, the top of the part, as the Mac needs a place for it. */
  const placement = useCallback(async () => {
    const where = await handle.current?.ask({ kind: 'draftCursor' });
    const first = part?.blocks[0];
    return (where?.kind === 'draftCursor' ? where.cursor : null) ?? (first ? { blockId: first.id, offset: 0 } : null);
  }, [part]);
  e2e?.asks(asks ?? {}, part !== null, chat, draft, placement);

  const onEdit = useCallback(() => {
    saver.current?.edited();
    check.markStale();
    mentions.later();
    const now = Date.now();
    if (now - toldTyping.current > TYPING_TELL_MS) {
      toldTyping.current = now;
      space?.stillTyping();
    }
  }, [space, check.markStale, mentions.later]); // eslint-disable-line react-hooks/exhaustive-deps

  const keepMine = useCallback(() => {
    if (!space) return;
    const held = opening.current ?? { work, part: partId };
    const stamp = space.partStamp(held.work, held.part);
    saver.current?.keepMine(stamp.revision);
    setTheirsAt(null);
  }, [space, work, partId]);

  useEffect(() => {
    const at = opening.current ?? { work, part: partId };
    if (current?.changedOutside && space) setTheirsAt(space.partStamp(at.work, at.part).modifiedAt);
  }, [current?.changedOutside, space, work, partId, current?.state]);

  const catalogue = mentions.catalogue;
  const published = part?.status === 'published';

  const openPanel = useCallback(
    async (name: PanelName) => {
      setPanel(name);
      if (name === 'comments') await comments.load();
      else if (name === 'mention') mentions.loadRoots();
      else {
        mentions.loadRoots();
        await check.run();
        await comments.load();
      }
    },
    [comments.load, check.run, mentions.loadRoots], // eslint-disable-line react-hooks/exhaustive-deps
  );
  const closePanel = useCallback(() => {
    setPanel((was) => {
      if (was === 'check') check.clear();
      return null;
    });
  }, [check.clear]); // eslint-disable-line react-hooks/exhaustive-deps

  /** The chat with the Mac's team, over the part: with what she has selected as the words it is about. */
  const openChat = useCallback(async () => {
    const selected = await handle.current?.ask({ kind: 'selection' });
    setQuoted(selected?.selection ? { quote: selected.selection.quote, ranges: selected.selection.ranges } : null);
    setTab('chat');
    await openPanel('comments');
    if (standing === 'ready') void draft.load();
  }, [openPanel, standing, draft.load]); // eslint-disable-line react-hooks/exhaustive-deps

  /** Comments' «Responder» and «Mandar a la IA», Comprobar's model parts and the close's «Preparar con la IA» all ask through the chat. */
  const askTheMac = useCallback(
    (text: string, mode: 'send' | 'edit', quote?: Quoted | null) => {
      setTab('chat');
      setPanel('comments');
      setQuoted(quote ?? null);
      if (mode === 'send') void chat.send(text, quote ?? null);
      else setPrefill(text);
    },
    [chat.send], // eslint-disable-line react-hooks/exhaustive-deps
  );

  const draftHere = useCallback(async (direction: string) => draft.ask(direction, await placement()), [draft.ask, placement]); // eslint-disable-line react-hooks/exhaustive-deps

  const askDraft = useCallback(() => {
    setAskingDraft(true);
    if (standing === 'ready') void draft.load();
  }, [standing, draft.load]); // eslint-disable-line react-hooks/exhaustive-deps

  const press = useCallback(
    async (tool: ToolId) => {
      switch (tool) {
        case 'mention':
          await openPanel('mention');
          break;
        case 'comment':
          await comments.begin();
          setTab('comments');
          await openPanel('comments');
          break;
        case 'dictate':
          // iOS gives an app no call to start dictation: the text takes the caret and the keyboard, whose own microphone dictates.
          handle.current?.send({ type: 'focusCaret' });
          break;
        case 'check':
          await openPanel('check');
          break;
        case 'ai':
          await openChat();
          break;
      }
    },
    [openPanel, comments.begin, openChat], // eslint-disable-line react-hooks/exhaustive-deps
  );

  const mention = useCallback(
    (text: string) => {
      handle.current?.send({ type: 'insert', text });
      setPanel(null);
    },
    [],
  );

  const spellOpened = useRef(false);
  useEffect(() => {
    if (!spell || spellOpened.current) return;
    const index = spelling.words.indexOf(spell);
    if (index < 0) return;
    spellOpened.current = true;
    spelling.goTo(index);
  }, [spell, spelling.words, spelling.goTo]); // eslint-disable-line react-hooks/exhaustive-deps

  const launched = useRef(false);
  useEffect(() => {
    if (!firstPanel || launched.current || !part) return;
    launched.current = true;
    if (firstPanel === 'close') setClosing(true);
    else if (firstPanel === 'chat') void openChat();
    else if (firstPanel === 'draft') void draft.load();
    else void openPanel(firstPanel);
  }, [firstPanel, part, openPanel, openChat, draft.load]);

  /** The part was marked published: its panel closes and the close of its cycle opens. */
  const afterMarking = useCallback(() => {
    check.clear();
    setPanel(null);
    setClosing(true);
  }, [check.clear]); // eslint-disable-line react-hooks/exhaustive-deps
  const closeCycle = useCallback(() => {
    check.clear();
    setPanel(null);
    setClosing(true);
  }, [check.clear]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (!proof || !e2e || !space || !part) return;
    if (proof === 'save') void e2e.save({ handle, space, work, part: partId, saver });
    else if (proof === 'rotate') void e2e.rotate({ handle, space, work, part: partId, saver });
    else if (proof === 'spelling') void e2e.spelling({ handle, space, work });
    else void e2e.editor({ handle, source: space.documentBytes(work, partId) });
  }, [proof, space, part?.id]); // eslint-disable-line react-hooks/exhaustive-deps

  // A document of the work is named by its file in the engine: the page that opened it says what it is called.
  const label = part && title && part.label === partId ? title : (part?.label ?? '');
  const save = current?.state ?? 'saved';
  const header = part ? (
    <View style={{ paddingHorizontal: wide ? 0 : 16 }}>
      <PartTitle>{label}</PartTitle>
      <MetaLine status={part.status} line={metaLine(part.status, words, minutes)} save={save} />
      {conflictOf(sync.state, work, partId) ? (
        <Pressable testID="sync-mark" accessibilityRole="button" onPress={sync.openSheet} style={{ alignSelf: 'flex-start', paddingVertical: 4 }}>
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.warn }}>{syncWords.mark}</Text>
        </Pressable>
      ) : null}
      {current?.changedOutside ? (
        <OutsideNotice part={part} at={theirsAt} onFollow={seeTheirs} onKeep={keepMine} />
      ) : null}
      {card && !keyboard.shown ? <PrepareLine card={card} /> : null}
      <DraftBlock draft={draft} />
    </View>
  ) : null;

  const editor =
    opened && 'failure' in opened ? (
      <Text testID="write-missing" style={{ padding: 20, color: p.ink2 }}>
        {write.missing}
      </Text>
    ) : (
      <EditorView
        ref={handle}
        testID="write-editor"
        blocks={part ? part.blocks : null}
        editable={!(part?.locked ?? false)}
        scheme={scheme}
        backgroundColor={p.paper}
        onEdit={onEdit}
        onLoaded={() => {
          if (focus) handle.current?.send({ type: 'focus' });
          void comments.load();
          void mentions.refresh();
        }}
        onLeaf={(id) => {
          comments.select(id, false);
          void openPanel('comments');
        }}
        onSpellEdited={spelling.edited}
        onSpellMenu={spelling.open}
        // iOS took the page away with whatever was typed and not yet saved: it is loaded again from the file.
        onLost={seeTheirs}
      />
    );

  const panels = (
    <ReviewPanel
      panel={panel}
      wide={wide}
      hold={`${work}/${partId}`}
      onClose={closePanel}
      comments={comments}
      check={check}
      spelling={spelling}
      publish={publish}
      catalogue={catalogue}
      label={label}
      gender={part?.gender ?? 'feminine'}
      published={published}
      chat={chat}
      tab={tab}
      onTab={setTab}
      quoted={quoted}
      onClearQuote={() => setQuoted(null)}
      onDraft={askDraft}
      prefill={prefill}
      onAsk={askTheMac}
      onMention={mention}
      onRoot={(path) => {
        closePanel();
        openRoot(work, path);
      }}
      onGoToSpelling={(index) => {
        closePanel();
        spelling.goTo(index);
      }}
      onMarked={afterMarking}
      onCloseCycle={closeCycle}
    />
  );
  const spellMenu = (
    <SpellingMenu menu={spelling.menu} onUse={(text) => void spelling.use(text)} onKeep={spelling.keep} onIgnore={spelling.ignore} onDismiss={spelling.dismiss} />
  );
  const asking = <DraftAsk visible={askingDraft} onClose={() => setAskingDraft(false)} onAsk={(direction) => void draftHere(direction)} />;
  const cycle = (
    <CycleClose
      visible={closing}
      work={work}
      part={partId}
      label={label}
      gender={part?.gender ?? 'feminine'}
      published={published}
      saver={saver}
      onClose={() => setClosing(false)}
    />
  );

  // One tree for both layouts: the editor and its page keep their place when the window crosses the breakpoint (Split View, Slide Over,
  // Stage Manager, an iPhone turned), so what she typed and has not saved yet, her selection and her undo history stay where they are.
  // Only the styles and the bars around the text change.
  return (
    <View testID="write" style={{ flex: 1, flexDirection: wide ? 'row' : 'column', backgroundColor: p.paper }}>
      <View style={{ flex: 1, minWidth: 0, paddingTop: insets.top }}>
        {wide ? (
          <WideBar
            crumb={part?.parent ?? null}
            title={label}
            checkReady={tools.check === 'ready'}
            panelOpen={panel === 'comments'}
            onCheck={() => void press('check')}
            onPanel={() => (panel === 'comments' ? closePanel() : void openChat())}
            onDraft={askDraft}
          />
        ) : (
          <NavBar
            back={{ label: part?.parent ?? write.back, onPress: () => void back() }}
            actions={
              <>
                <IconButton name="message-square-text" label={write.chat} onPress={() => void openChat()} disabled={part === null} testID="nav-comments" />
                <IconButton name="ellipsis" label={write.more} disabled />
              </>
            }
          />
        )}
        <Animated.View style={{ flex: 1, paddingBottom: keyboard.height }}>
          <View style={wide ? { flex: 1, width: '100%', maxWidth: 620 + 56, alignSelf: 'center', paddingHorizontal: 28 } : { flex: 1 }}>
            {header}
            {/* The page keeps 16 points each side for the iPhone's edges; on the iPad the column's own 28 hold the text under the title. */}
            <View style={{ flex: 1, marginHorizontal: wide ? -16 : 0 }}>{editor}</View>
          </View>
          {wide ? null : <Toolbar keyboard={keyboard.shown} states={tools} onTool={(tool) => void press(tool)} />}
        </Animated.View>
      </View>
      {panels}
      {spellMenu}
      {cycle}
      {asking}
    </View>
  );
}

/**
 * The file of the part can be written behind the editor: a sync, a view of the work, the Mac accepting what she asked, the part
 * marked published. `reread` saves what she typed first and loads the file only when nothing of hers waits; a save that finds
 * another file leaves her text on screen with the usual question. `lookAgain` does it only when the file is not the one she has.
 */
function useOutsideWrites(
  space: ReturnType<typeof useSpace>['space'],
  saver: RefObject<PartSaver | null>,
  opening: RefObject<{ work: string; part: string } | null>,
  follow: () => void,
) {
  const reread = useCallback(async () => {
    const current = saver.current;
    if (!current) return;
    await current.flush();
    // Another part by now, or words of hers the file does not hold: the editor keeps what it has.
    if (saver.current !== current || current.state === 'unsaved' || current.changedOutside) return;
    follow();
  }, [saver, follow]);
  const lookAgain = useCallback(async () => {
    const held = opening.current;
    const current = saver.current;
    if (!space || !held || !current || current.changedOutside) return;
    try {
      if (space.partStamp(held.work, held.part).revision === current.revision) return;
    } catch {
      const now = placeOf(space);
      // The file is not there to be read: her text stays, and a save will say so.
      if (!now || (now.work === held.work && now.part === held.part)) return;
      // A sync took it to another place: what she typed is saved there, and only then does the screen go to it.
      opening.current = now;
      await current.flush();
      if (saver.current === current && current.state === 'saved') router.setParams(now);
      return;
    }
    await reread();
  }, [space, saver, opening, reread]);
  return { reread, lookAgain };
}

/** Where the part the engine holds open for the editor is now. */
function placeOf(space: NonNullable<ReturnType<typeof useSpace>['space']>): { work: string; part: string } | null {
  try {
    return JSON.parse(space.openPlace() ?? 'null') as { work: string; part: string } | null;
  } catch {
    return null;
  }
}

/** The folded Preparar line of the desktop's rules, and the three lines it unfolds to. */
function prepareCard(part: Part, nodes: Parameters<typeof prepareLine>[1]): PrepareCard | null {
  const folded = prepareLine(part, nodes);
  const context = part.preparation;
  if (folded === null || !context) return null;
  const catalogue = part.catalogue ?? undefined;
  const lines = [
    firstSentences(planExcerpt(context.plan, [], context.part_item), 2),
    (() => {
      const cast = castOf(context.roots, catalogue).map((root) => shortName(root.name, catalogue));
      return cast.length ? fill(es.prepare.cast, { names: namesList(cast) }) : '';
    })(),
    (() => {
      const practice = practiceLine(context.practice_now, context.practice);
      return practice ? fill(es.prepare.practiceLine, { practice }) : '';
    })(),
  ].filter(Boolean);
  return { folded, lines };
}

/** The desktop's question when a file changed outside Vivarium: she picks with which text to go on, and nothing else decides. */
function OutsideNotice({ part, at, onFollow, onKeep }: { part: Part; at: number | null; onFollow: () => void; onKeep: () => void }) {
  const p = usePalette();
  const level = { gender: part.gender } as TypeInfo;
  return (
    <Card wash testID="write-outside" style={{ marginBottom: 14 }}>
      <Text accessibilityRole="header" style={{ fontSize: 16, lineHeight: 21, fontWeight: '600', color: p.ink }}>
        {outsideTitle(part.label, level)}
      </Text>
      <Text style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{outsideBody(level, at ?? Math.floor(Date.now() / 1000))}</Text>
      <View style={{ flexDirection: 'row', gap: 8, marginTop: 12 }}>
        <Btn small label={agree(es.outside.keepMine, part.gender)} onPress={onKeep} testID="keep-mine" />
        <Btn small variant="secondary" label={agree(es.outside.followOutside, part.gender)} onPress={onFollow} testID="follow-outside" />
      </View>
    </Card>
  );
}
