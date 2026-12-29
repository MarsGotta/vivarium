// P5 Escribir una parte: the desktop's editor in a WebView on paper, with the engine saving what the author writes. The iPhone draws
// the navigation bar, the part's name, its meta line, the folded Preparar line, the text and the toolbar on the keyboard; the iPad
// draws the sidebar beside it (the shell), a bar over the text and a column of text 620 points wide. The author's words are saved
// as the desktop saves them (two seconds after the last edit) through the engine's store, and never over a file that changed.
import { router, useFocusEffect } from 'expo-router';
import { useCallback, useEffect, useMemo, useReducer, useRef, useState, type RefObject } from 'react';
import { Animated, AppState, Pressable, StyleSheet, Text, View, useWindowDimensions } from 'react-native';
import { es, agree, fill } from '@ui/copy/es';
import { approvedWord, outsideBody, outsideTitle } from '@ui/rules/phrases';
import { firstSentences, namesList, planExcerpt, castOf, practiceLine, shortName } from '@ui/rules/preparation';
import type { TypeInfo } from '@engine/bindings';
import { WINDOW_TIMERS } from '@ui/rules/autosave';

import { EditorView, type EditorHandle } from '../editor/EditorView';
import { savedFrom } from '../lib/part-bridge';
import { useSpace } from '../lib/space-context';
import { notifySaved } from '../lib/sync-events';
import { useSync } from '../lib/use-sync';
import { noteTyping } from '../lib/typing';
import { holdPart, takeQuote, useWaitingQuote } from '../lib/quote';
import { useTwoVersions } from './use-two-versions';
import { VersionsAsked, WriteCloud } from './write-cloud';
import { phoneCloud } from '../model/cloud-copy';
import { painted } from '../lib/use-wait';
import { shellFor } from '../model/layout';
import { places, write } from '../model/copy';
import { useSearchSession, useTrip } from '../lib/search-context';
import { storedIn, type Stored } from '../lib/stored-talk';
import { markFor, partOf } from '../search/open';
import { SearchStrip } from '../search/strip';
import { useTravel } from '../search/use-travel';
import { metaParts, parsePart, prepareLine, type Part } from '../model/part';
import { PartSaver } from '../model/saver';
import { toolStates, type ToolId } from '../model/toolbar';
import { conflictOf } from '../model/sync';
import { asName } from '../../../ui/src/rules/add-to-root';
import { relativeLink } from '../../../ui/src/rules/roots';
import type { InsertId, InsertRow } from '../../../ui/src/rules/insert';
import { sync as syncWords } from '../model/copy';
import { NavBar } from '../shell/phone';
import { toolsFor, useBarFit } from '../lib/bar-fit';
import { usePartBar } from '../shell/side';
import { usePalette, useScheme } from '../theme/palette';
import { Btn, Card, IconButton } from '../ui/kit';
import { TextGaps } from '../ui/skeletons';
import { CycleClose } from '../review/close';
import { ReviewPanel, type CommentsTab, type PanelName } from '../review/panels';
import { useWordsOf } from '../lib/use-words-of';
import { useLaunchStep } from '../lib/launch-step';
import { BlockMenu } from '../review/block-menu';
import type { HeldBlock } from '../../editor-web/protocol';
import { useTextMenu } from '../review/use-text-menu';
import { PublishWork } from './publish/PublishWork';
import { PartMenu } from '../review/part-menu';
import { useReading } from '../review/use-reading';
import { ReadingLine, ReadingSheet } from '../review/second-reading';
import { WholeChat, type FoldSpace } from '../review/chat-window';
import { ChatPlace } from '../review/chat-place';
import { attempt as called } from '../lib/review-bridge';
import { today } from '../model/clock';
import { useSecondReading } from '../review/use-second-reading';
import { foundRows } from '../model/second-reading';
import { chipWord } from '../model/review';
import { NoticeBar } from '../ui/board';
import { carriesCover } from '@ui/rules/cover';
import { useCover } from '../review/use-cover';
import { useOutputs } from '../review/use-outputs';
import { HeaderImage } from './cover';
import { CoverPopup } from './cover-popup';
import { SpellingMenu } from '../review/spelling-menu';
import { useSpelling } from '../review/use-spelling';
import { DraftAsk, DraftBlock } from '../review/draft';
import { useChat, type Quoted } from '../review/use-chat';
import { useDraft } from '../review/use-draft';
import { useAi } from '../lib/ai-context';
import { useAddition } from '../review/use-addition';
import { Addition, AdditionLine } from '../review/addition';
import { useNow, useComments, useMentions, usePublish, type ReviewPorts } from '../review/use-review';
import { openRoot } from './Roots';
import { NamedEarly, useNamedEarly } from '../discoveries/named-early';
import { PrepareScene } from '../discoveries/prepare-scene';
import { opensCycle } from '../model/close';
import { GUIDE_ID } from '../model/docs';
import { useVersions } from '../review/use-versions';
import { VersionsBody } from '../review/versions';
import { LockLine, MetaLine, PartTitle, PrepareLine, Toolbar, WriteBar, useKeyboard, type PrepareCard } from './write-parts';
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
        cover: (require('../e2e/cover') as typeof import('../e2e/cover')).useCoverLaunch,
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
  readonly panel?: PanelName | 'close' | 'chat' | 'draft' | 'approve';
  /** Opens with the menu of this marked word in front, as pressing it does: a launch of the screenshots and the journeys. */
  readonly spell?: string;
  /** What a launch of the screenshots asks of the chat; read only in a build made with `EXPO_PUBLIC_E2E=1`. */
  /** `talk` is a conversation to open the chat on, as a note kept from it asks, and `talkAt` which time she asked. */
  readonly asks?: { readonly ask?: string; readonly apply?: boolean; readonly draft?: string; readonly talk?: string; readonly talkAt?: string };
  /** What a screenshot's launch opens besides a panel: «Añadir a una raíz» on these words, at this step, or «Uno a uno». */
  readonly opens?: { keep?: string; keepAs?: string; step?: boolean; cover?: string; outputs?: string };
}

/** How often the engine is told the author is still typing: a few times a minute at most. */
const TYPING_TELL_MS = 10_000;

export function Write({ work, part: partId, title, proof, focus, panel: firstPanel, spell, asks, opens }: WriteProps) {
  const p = usePalette();
  const scheme = useScheme();
  const insets = useInsets();
  const { width } = useWindowDimensions();
  const { space, reading } = useSpace();
  useWordsOf(work);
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
  /** The iPad's chat at the whole screen, and her place in the conversation on the way there and back. */
  const [whole, setWhole] = useState(false);
  const [chatPlace] = useState(() => new ChatPlace());
  const [closing, setClosing] = useState(false);
  const review = useRef<unknown>(null);
  const [menu, setMenu] = useState(false);
  const [held, setHeld] = useState<HeldBlock | null>(null);
  /** She had words selected when she opened «Revisar». */
  const [selected, setSelected] = useState(false);
  const [tab, setTab] = useState<CommentsTab>('comments');
  const [quoted, setQuoted] = useState<Quoted | null>(null);
  const [prefill, setPrefill] = useState<string | null>(null);
  const [askingDraft, setAskingDraft] = useState(false);
  /** The page has drawn a text: until the first one, its shape stands in its place. */
  const [shown, setShown] = useState(false);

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
      void saver.current?.flush().then(() => {
        space?.recordVersion();
        // With a copy, the version goes now, while the system still gives the seconds.
        space?.catchUpCloud?.();
      });
    });
    return () => subscription.remove();
  }, [space]);

  const part = opened && 'part' in opened ? opened.part : null;
  const tools = toolStates({ locked: part?.locked ?? false, open: part !== null });
  const nodes = reading?.views[work]?.nodes ?? [];
  const node = nodes.find(({ id }) => id === partId);
  const current = saver.current;
  const minutes = current?.reading?.readingMinutes ?? part?.readingMinutes ?? 1;
  const card = useMemo<PrepareCard | null>(() => (part ? prepareCard(part, nodes, work) : null), [part, nodes, work]);

  /** The result of the search she was taken to this text by, while the search is on. */
  const hit = useTrip((result) => partOf(result) === partId);
  const toSearch = useTravel().back;
  const back = useCallback(async () => {
    // A file that changed on disk keeps her text on the screen until she chooses: nothing is dropped behind her.
    if (saver.current?.changedOutside) return;
    await saver.current?.flush();
    if (hit) toSearch();
    else router.back();
  }, [hit, toSearch]);

  /** Shows the file as it is now in place of the editor's text: her choice, or a page that no longer holds any. */
  const seeTheirs = useCallback(() => {
    const next = open(opening.current);
    if (!next) return;
    setOpened({ part: next });
    saver.current?.reread(next.revision);
    setTheirsAt(null);
  }, [open]);

  const { reread, lookAgain } = useOutsideWrites(space, saver, opening, seeTheirs);
  const twoVersions = useTwoVersions({ work, part: partId, saver, reread });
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
  const readings = reading?.views[work]?.readings;
  const ports = useMemo<ReviewPorts>(() => ({ space, work, part: partId, editor: handle, saver, reread, flagged: () => marked.current, readings }), [space, work, partId, reread, readings]);
  const comments = useComments(ports);
  const now = useNow(ports);
  const readingRuns = useReading(ports, panel === 'review' || panel === 'publish', comments.load);
  const publish = usePublish(ports);
  const mentions = useMentions(ports);
  const cover = useCover(ports, part, reading, wide ? 'iPad' : 'iPhone');
  /** A published part keeps its image as it is. */
  const frozen = part?.status === 'published' && part.locked;
  const takesImage = node !== undefined && carriesCover(node);
  const outputs = useOutputs(ports);
  /** «Añadir imagen de cabecera», from «⋯»: the three places to take it from, under the bar. */
  const addImage = () => {
    setMenu(false);
    cover.show('sources', { x: width, y: insets.top + 46, width: 0, height: 0 });
  };
  e2e?.cover(opens?.cover, cover, part !== null, { menu: () => setMenu(true), add: addImage, save: () => void outputs.save() });
  const opensImage = opens?.cover?.includes('actions') ? 'actions' : opens?.cover?.includes('describe') ? 'describe' : undefined;
  const chat = useChat(ports);
  const search = useSearchSession();
  /** The search of the whole work, with the words she looked for in the list of conversations, or as she left it. */
  const searchAll = (asked?: string) => {
    if (asked) search?.ask(asked);
    router.navigate('/buscar');
  };
  const drafting = useDraft(ports);
  const secondPart = part && {
    named: { label: part.label, level: node?.level ?? { noun: '', gender: part.gender } },
    draft: part.status === 'draft',
    reopened: part.reopened,
  };
  // A text of a work that comes out together closes its cycle when it is approved (E154).
  const together = reading?.views[work]?.installments === false;
  const { standing } = useAi();
  const second = useSecondReading(ports, secondPart, comments.load, opensCycle(together, standing) ? () => setClosing(true) : undefined);
  // A draft she accepts is read by the other model, when the setting asks for it.
  const draft = {
    ...drafting,
    accept: async (id: string) => {
      const out = await drafting.accept(id);
      if (!out) void second.afterDraft();
      return out;
    },
  };
  /** Where a draft goes: the caret, or, with none, the top of the part, as the Mac needs a place for it. */
  const placement = useCallback(async () => {
    const where = await handle.current?.ask({ kind: 'draftCursor' });
    const first = part?.blocks[0];
    return (where?.kind === 'draftCursor' ? where.cursor : null) ?? (first ? { blockId: first.id, offset: 0 } : null);
  }, [part]);
  e2e?.asks(asks ?? {}, part !== null, chat, draft, placement);

  const onEdit = useCallback(() => {
    noteTyping();
    saver.current?.edited();
    now.typed();
    mentions.later();
    const at = Date.now();
    if (at - toldTyping.current > TYPING_TELL_MS) {
      toldTyping.current = at;
      space?.stillTyping();
    }
  }, [space, now.typed, mentions.later]); // eslint-disable-line react-hooks/exhaustive-deps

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
  /** A work that comes out together approves each text and is published whole. */
  const textMenu = useTextMenu({
    work,
    together,
    label: part?.label ?? '',
    status: part?.status ?? null,
    level: node?.level ?? null,
    gender: part?.gender ?? 'feminine',
    copy: publish.copy,
    close: () => setMenu(false),
    closeCycle: () => setClosing(true),
  });
  const barRoom = usePartBar(panel !== null, textMenu.approve);
  const barFit = useBarFit(`${partId}|${width}|${panel !== null}|${barRoom.words}`);
  /** «Revisar» and «Borrador», for «⋯» while the bar leaves them out. */
  const barTools = [
    { id: 'review', label: write.bar.review, onPress: () => (setMenu(false), void press('review')) },
    { id: 'draft', label: write.bar.draft, onPress: () => (setMenu(false), askDraft()) },
  ];
  const named = useNamedEarly(work, partId, reading).length;
  useLaunchStep('menu', () => setMenu(true), part !== null);
  useLaunchStep('held', () => setHeld({ index: 0, words: part?.label ?? '', release: 'onlyMe' }), part !== null);
  const approveText = () => {
    setMenu(false);
    closePanel();
    void second.approve();
  };
  useLaunchStep('approve', approveText, part?.status === 'draft');
  /** The part may be marked published from here: a part of the publishable level that is not yet. */
  const markable = part !== null && !published && !together && (node?.publishable ?? false);

  const openPanel = useCallback(
    async (name: PanelName) => {
      setPanel(name);
      // The panel and its gaps are on the screen before the reading holds the app's thread.
      await painted();
      if (name === 'comments') await comments.load();
      else if (name === 'mention') mentions.loadRoots();
      else if (name === 'review') {
        mentions.loadRoots();
        const passage = await handle.current?.ask({ kind: 'passage' });
        setSelected((passage?.ranges?.length ?? 0) > 0);
        await comments.load();
        await now.run();
      }
    },
    [comments.load, now.run, mentions.loadRoots], // eslint-disable-line react-hooks/exhaustive-deps
  );
  const closePanel = useCallback(() => {
    setPanel((was) => {
      if (was === 'review') now.clear();
      return null;
    });
  }, [now.clear]); // eslint-disable-line react-hooks/exhaustive-deps
  const versions = useVersions(ports, panel === 'versions', closePanel);

  /** «Editar igualmente»: the engine writes it down, and the text is read again, open to her. */
  const unlock = async () => {
    const done = space !== null && called(() => space.unlockPart(work, partId, today())).kind === 'done';
    if (done) await reread();
    return done;
  };

  // The text was saved while «Revisar» is open: it is read again by itself, as the desktop's panel does.
  useEffect(() => {
    if (panel === 'review' && now.report && current?.revision && now.report.revision !== current.revision && current.state === 'saved') void now.run();
  }, [panel, current?.revision, current?.state]); // eslint-disable-line react-hooks/exhaustive-deps

  /** «Marcar como publicada» from «⋯»: what is said first; a published part opens the close of its cycle. */
  const publishPart = useCallback(async () => {
    setMenu(false);
    if (published) {
      setClosing(true);
      return;
    }
    if ((await publish.read()) === 'done') setPanel('publish');
  }, [published, publish.read]); // eslint-disable-line react-hooks/exhaustive-deps

  /** The chat with the Mac's team, over the part: with what she has selected as the words it is about. */
  const openChat = useCallback(async () => {
    const selected = await handle.current?.ask({ kind: 'selection' });
    setQuoted(selected?.selection ? { quote: selected.selection.quote, ranges: selected.selection.ranges } : null);
    setTab('chat');
    await openPanel('comments');
    if (standing === 'ready') void draft.load();
  }, [openPanel, standing, draft.load]); // eslint-disable-line react-hooks/exhaustive-deps

  /** Comments' «Responder» and «Mandar a la IA» and the close's «Preparar con la IA» all ask through the chat. */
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
        case 'insert':
          await openPanel('insert');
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
        case 'review':
          await openPanel('review');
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

  const [selectedWords, setSelectedWords] = useState(false);
  const addition = useAddition(ports, (rootId) => openRoot(work, rootId), () => void mentions.refresh(), () => void press('comment'));
  // For a screenshot launch only: the card reads the work's templates before it is asked for.
  useLaunchStep('load-roots', () => mentions.loadRoots(), part !== null);
  /** «Añadir a una raíz» over the words she has selected. */
  const addSelection = async () => {
    mentions.loadRoots();
    const answer = await handle.current?.ask({ kind: 'selection' });
    if (answer?.selection) await addition.open(answer.selection.quote);
  };

  /** A block chosen in «Insertar»: the ones that are the screen's open their own place, the others go into the text. */
  const insertBlock = (id: InsertRow['id'], name: string) => {
    if (id === 'mention') return void openPanel('mention');
    if (id === 'ask') return void openChat();
    setPanel(null);
    if (id === 'comment') return void press('comment');
    if (id === 'draft') return askDraft();
    if (id === 'dictate') return void press('dictate');
    if (id === 'root' || id === 'createRoot') {
      mentions.loadRoots();
      return void addition.open('', id === 'createRoot' ? name : '');
    }
    if (id !== 'leave' && id !== 'part' && !id.startsWith('pick:')) handle.current?.send({ type: 'block', id: id as InsertId });
  };
  const insert = {
    at: { group: reading?.views[work]?.insert?.group ?? null, leaf: node?.level ?? null, scenes: node?.level.hasScenes === true, draft: node?.publishable ?? true, connected: standing !== 'none' },
    parts: nodes.filter((other) => !other.container && other.id !== partId).map(({ id, label }) => ({ id, label })),
    onBlock: insertBlock,
    onPart: (id: string, label: string) => {
      setPanel(null);
      handle.current?.send({ type: 'link', label, href: relativeLink(partId, id) });
    },
  };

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
    else if (firstPanel === 'publish') void publishPart();
    else if (firstPanel === 'approve') void second.approve();
    else void openPanel(firstPanel);
  }, [firstPanel, part, openPanel, openChat, draft.load]); // eslint-disable-line react-hooks/exhaustive-deps

  // The words of the search's result are drawn over the text while the search is on; nothing of the text changes.
  useEffect(() => {
    if (shown) handle.current?.send({ type: 'found', mark: hit ? markFor(hit) : null });
  }, [shown, hit, part]);

  // A result that is something said in a conversation opens the chat there, over the part it was about.
  const talk = useTrip((result) => result.place.area === 'conversations');
  const talked = useRef<{ readonly trip: typeof talk; readonly part: string } | null>(null);
  useEffect(() => {
    if (!talk || talk.place.area !== 'conversations' || !space || !part || opening.current?.part !== partId) return;
    if (talked.current?.trip === talk && talked.current.part === partId) return;
    talked.current = { trip: talk, part: partId };
    const stored = storedIn(space as unknown as Stored, work, talk.place.conversationId);
    if (!stored) return;
    if (talk.at.kind === 'message') chatPlace.aim(talk.at.turnId);
    chat.pick(stored);
    void openChat();
  }, [talk, part, partId, space, work, chat.pick, openChat, chatPlace]);

  useLaunchStep('whole', () => setWhole(true), part !== null);
  const talkAsked = useRef('');
  useEffect(() => {
    if (!asks?.talk || !part || opening.current?.part !== partId) return;
    const key = `${asks.talk}:${asks.talkAt ?? ''}`;
    if (talkAsked.current === key) return;
    talkAsked.current = key;
    void chat.openById(asks.talk).then(openChat);
  }, [asks?.talk, asks?.talkAt, part, partId, chat.openById, openChat]); // eslint-disable-line react-hooks/exhaustive-deps

  usePartForQuotes({ work, part: partId, held: part, editor: handle, shown });

  const keptAtLaunch = useRef(false);
  useEffect(() => {
    if (!opens?.keep || keptAtLaunch.current || !part || !shown) return;
    keptAtLaunch.current = true;
    mentions.loadRoots();
    void addition.open(opens.keep, opens.keepAs === 'new' ? asName(opens.keep) : null);
  }, [opens?.keep, part, shown]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    const root = addition.asked?.step.name === 'choose' ? addition.asked.options.roots.find((one) => one.id === opens?.keepAs) : undefined;
    if (root) addition.choose(root);
  }, [addition.asked?.step.name]); // eslint-disable-line react-hooks/exhaustive-deps
  const stepped = useRef(false);
  useEffect(() => {
    if (!opens?.step || stepped.current || !now.report || now.steps.length === 0) return;
    stepped.current = true;
    now.oneByOne();
  }, [opens?.step, now.report, now.steps.length]); // eslint-disable-line react-hooks/exhaustive-deps

  /** The part was marked published: its panel closes and the close of its cycle opens. */
  const afterMarking = useCallback(() => {
    publish.cancel();
    setPanel(null);
    setClosing(true);
  }, [publish.cancel]); // eslint-disable-line react-hooks/exhaustive-deps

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
      {/* While she types, the keyboard leaves the text the little room there is. */}
      {keyboard.shown && !cover.open ? null : <HeaderImage key={`${work}/${partId}`} cover={cover} frozen={frozen} opens={opensImage} />}
      <PartTitle>{label}</PartTitle>
      <MetaLine {...metaParts({ part, minutes, planned: node?.planned ?? null, number: node?.numberText ?? null })} save={save} saving={current?.saving ?? false} />
      {conflictOf(sync.state, work, partId) ? (
        <Pressable testID="sync-mark" accessibilityRole="button" onPress={sync.openSheet} style={{ alignSelf: 'flex-start', paddingVertical: 4, flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          {/* The warning colour is for a dot: as text it does not reach 4.5:1 on the light paper. */}
          <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p.warn }} />
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink2 }}>{syncWords.mark}</Text>
        </Pressable>
      ) : null}
      {current?.changedOutside ? (
        <OutsideNotice part={part} at={theirsAt} onFollow={seeTheirs} onKeep={keepMine} />
      ) : null}
      <WriteCloud versions={twoVersions} part={`${work}/${partId}`} noun={node?.level?.noun ?? ''} gender={part.gender} />
      {part.locked ? <LockLine key={partId} status={part.status} unlock={unlock} /> : null}
      <ReadingLine ctl={second} />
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
        doc={part?.id}
        verse={node?.level.verse ?? false}
        part={node ? { textOnly: reading?.views[work]?.textOnly ?? true, dash: reading?.views[work]?.insert?.dash ?? false } : undefined}
        onBlockMenu={setHeld}
        editable={!(part?.locked ?? false)}
        scheme={scheme}
        backgroundColor={p.paper}
        onEdit={onEdit}
        onLoaded={() => {
          setShown(true);
          sayFilmsElsewhere(space, handle.current, opening.current, part?.blocks ?? []);
          // Once, as the screen opens: a text that changed outside leaves her caret where it is.
          if (focus && !shown) handle.current?.send({ type: 'focus' });
          void comments.load();
          void mentions.refresh();
        }}
        onLeaf={(id) => {
          comments.select(id, false);
          void openPanel('comments');
        }}
        onSpellEdited={spelling.edited}
        onSpellMenu={spelling.open}
        onSelected={setSelectedWords}
        versions={twoVersions.versions}
        onVersion={twoVersions.choose}
        // iOS took the page away with whatever was typed and not yet saved: it is loaded again from the file.
        onLost={seeTheirs}
      />
    );

  const found = second.run?.ended === 'done'
    ? foundRows(comments.cards ?? [], second.run, (part?.blocks ?? []).map((block) => block.id), readings ?? [], (one) => chipWord(one.comment, readings))
    : [];
  const panels = second.open ? (
    <ReadingSheet ctl={second} found={found} wide={wide} />
  ) : (
    <ReviewPanel
      onWhole={() => setWhole(true)}
      onSearch={(asked) => {
        closePanel();
        searchAll(asked);
      }}
      place={chatPlace}
      panel={whole ? null : panel}
      wide={wide}
      hold={`${work}/${partId}`}
      early={<NamedEarly work={work} part={partId} />}
      versions={<VersionsBody ctl={versions} />}
      facts={{ talks: reading?.views[work]?.insert?.dash !== false, together, named }}
      onClose={closePanel}
      comments={comments}
      now={now}
      reading={readingRuns}
      spelling={spelling}
      publish={publish}
      outputs={outputs}
      cover={cover}
      catalogue={catalogue}
      rootsUnread={mentions.unread}
      label={label}
      number={node?.numberText ?? null}
      gender={part?.gender ?? 'feminine'}
      noun={node?.level?.noun ?? ''}
      published={published}
      readable={node?.publishable ?? true}
      selected={selected}
      chat={chat}
      tab={tab}
      onTab={setTab}
      quoted={quoted}
      onClearQuote={() => setQuoted(null)}
      onDraft={askDraft}
      prefill={prefill}
      onAsk={askTheMac}
      onMention={mention}
      insert={insert}
      onRoot={(path) => {
        closePanel();
        openRoot(work, path);
      }}
      onGoToSpelling={(index) => {
        closePanel();
        spelling.goTo(index);
      }}
      onOpen={(name) => {
        if (name === 'comments') setTab('comments');
        publish.cancel();
        void openPanel(name);
      }}
      onMarked={afterMarking}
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
      approved={approvedWord(node)}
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
          <WriteBar
            crumb={part?.parent ?? null}
            title={label}
            reviewReady={tools.review === 'ready'}
            room={barRoom}
            panelOpen={panel === 'comments'}
            onReview={() => void press('review')}
            onMore={() => setMenu(true)}
            onPanel={() => (panel === 'comments' ? closePanel() : void openChat())}
            onDraft={askDraft}
            onPublish={markable ? () => void publishPart() : undefined}
            approve={textMenu.approve ? { label: textMenu.approve, press: approveText } : undefined}
            dropped={barFit.dropped}
            onTight={barFit.drop}
          />
        ) : (
          <NavBar
            back={{ label: hit ? es.search.strip.backShort : (part?.parent ?? write.back), onPress: () => void back() }}
            actions={
              <>
                <IconButton name="message-square-text" label={write.chat} onPress={() => void openChat()} disabled={part === null} testID="nav-comments" />
                <IconButton name="ellipsis" label={write.more} onPress={() => setMenu(true)} disabled={part === null} testID="nav-more" />
              </>
            }
          />
        )}
        <SearchStrip here={(result) => partOf(result) === partId} />
        <Animated.View style={{ flex: 1, paddingBottom: keyboard.height }}>
          <View style={wide ? { flex: 1, width: '100%', maxWidth: 620 + 56, alignSelf: 'center', paddingHorizontal: 28 } : { flex: 1 }}>
            {header}
            {/* The page keeps 16 points each side for the iPhone's edges; on the iPad the column's own 28 hold the text under the title. */}
            <View style={{ flex: 1, marginHorizontal: wide ? -16 : 0 }}>
              {editor}
              {shown || (opened && 'failure' in opened) ? null : (
                <View pointerEvents="none" style={[StyleSheet.absoluteFill, { paddingHorizontal: 16, backgroundColor: p.paper }]}>
                  <TextGaps titled={part === null} />
                </View>
              )}
            </View>
            <NoticeBar notice={cover.notice} onDone={cover.hush} />
          </View>
          {part === null ? null : <AdditionLine ctl={addition} selected={selectedWords && panel === null} onAdd={() => void addSelection()} />}
          {wide ? null : <Toolbar keyboard={keyboard.shown} states={tools} onTool={(tool) => void press(tool)} />}
        </Animated.View>
      </View>
      {panels}
      {spellMenu}
      <CoverPopup cover={cover} wide={wide} frozen={frozen} />
      {whole && wide ? (
        <WholeChat
          chat={chat}
          space={space as unknown as FoldSpace | null}
          place={chatPlace}
          hold={`${work}/${partId}`}
          part={part ? label : null}
          quoted={quoted}
          onClearQuote={() => setQuoted(null)}
          onDraft={() => {
            setWhole(false);
            askDraft();
          }}
          prefill={prefill}
          onBack={() => setWhole(false)}
          onSearch={(asked) => {
            setWhole(false);
            searchAll(asked);
          }}
          pages={[
            { label: places.map, icon: 'waypoints', open: () => { setWhole(false); router.push({ pathname: '/mapa', params: { work } }); } },
            { label: places.metrics, icon: 'chart-column', open: () => { setWhole(false); router.push({ pathname: '/metricas', params: { work } }); } },
          ]}
        />
      ) : null}
      <Addition ctl={addition} catalogue={catalogue} wide={wide} gender={part?.gender ?? 'feminine'} />
      <PartMenu
        visible={menu}
        published={published}
        inBar={wide && barRoom.publish && markable}
        onClose={() => setMenu(false)}
        onPick={() => void publishPart()}
        onApprove={part?.status === 'draft' && !(wide && together) ? approveText : undefined}
        approveLabel={textMenu.approve}
        onVersions={partId === GUIDE_ID ? undefined : () => (setMenu(false), void openPanel('versions'))}
        together={together}
        more={wide ? [...toolsFor(barTools, barRoom.tools === false ? 2 : barFit.dropped), ...textMenu.more] : textMenu.more}
        onAddImage={takesImage && !published && cover.held.cover === null ? addImage : undefined}
      />
      <NoticeBar notice={second.notice} onDone={second.hush} />
      <NoticeBar notice={textMenu.notice} onDone={textMenu.hush} />
      <VersionsAsked versions={twoVersions} wide={wide} />
      <BlockMenu
        block={held}
        onClose={() => setHeld(null)}
        onAct={(act, index) => handle.current?.send({ type: 'blockAct', act, index })}
        onAddToRoot={(words) => {
          mentions.loadRoots();
          void addition.open(words);
        }}
      />
      {textMenu.publishing ? <PublishWork work={work} onClose={textMenu.donePublishing} /> : null}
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

/** A film too big for the copy stays on the Mac: its place in the text says so, and it is no broken link. */
function sayFilmsElsewhere(space: ReturnType<typeof useSpace>['space'], editor: EditorHandle | null, held: { work: string; part: string } | null, blocks: Part['blocks']): void {
  const links = blocks.flatMap((block) => (block.kind === 'media' && block.fileKind === 'video' ? [block.path] : []));
  if (!space || !editor || !held || links.length === 0) return;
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
  useEffect(() => {
    if (!held) return;
    holdPart(held.locked ? null : { work, id: part, name: held.label.split(' · ')[0] ?? held.label, label: held.label });
  }, [work, part, held?.label, held?.locked]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (!shown || !held || held.locked || waiting !== part) return;
    const quote = takeQuote(part);
    if (quote) editor.current?.send({ type: 'quote', ...quote });
  }, [shown, held, waiting, part, editor]);
}

/** The folded Preparar line of the desktop's rules, and the three lines it unfolds to. */
function prepareCard(part: Part, nodes: Parameters<typeof prepareLine>[1], work: string): PrepareCard | null {
  const folded = prepareLine(part, nodes);
  const context = part.preparation;
  if (folded === null || !context) return null;
  const catalogue = part.catalogue ?? undefined;
  const plan = firstSentences(planExcerpt(context.plan, [], context.part_item), 2);
  const after = [
    (() => {
      const cast = castOf(context.roots, catalogue).map((root) => shortName(root.name, catalogue));
      return cast.length ? fill(es.prepare.cast, { names: namesList(cast) }) : '';
    })(),
    (() => {
      const practice = practiceLine(context.practice_now, context.practice);
      return practice ? fill(es.prepare.practiceLine, { practice }) : '';
    })(),
  ].filter(Boolean);
  return { folded, lines: plan ? [plan] : [], after, more: <PrepareScene work={work} part={part.id} names={context.roots} catalogue={catalogue} /> };
}

/** The desktop's question when a file changed outside Vivarium: she picks with which text to go on, and nothing else decides. */
function OutsideNotice({ part, at, onFollow, onKeep }: { part: Part; at: number | null; onFollow: () => void; onKeep: () => void }) {
  const p = usePalette();
  const level = { gender: part.gender } as TypeInfo;
  return (
    <Card wash testID="write-outside" style={{ marginBottom: 14 }}>
      <Text accessibilityRole="header" style={{ fontSize: 16, lineHeight: 21, fontWeight: '600', color: p.ink }}>
        {outsideTitle(part.label)}
      </Text>
      <Text style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{outsideBody(level, at ?? Math.floor(Date.now() / 1000))}</Text>
      <View style={{ flexDirection: 'row', gap: 8, marginTop: 12 }}>
        <Btn small label={es.outside.keepMine} onPress={onKeep} testID="keep-mine" />
        <Btn small variant="secondary" label={es.outside.followOutside} onPress={onFollow} testID="follow-outside" />
      </View>
    </Card>
  );
}
