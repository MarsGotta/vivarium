// What each place shows while it waits: the shape of what comes and never a word that is not known yet, such as that there is nothing.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import { es } from '@ui/copy/es';

import { ReadState } from '../src/features/documents/frame';
import { ai as aiWords, review as words } from '../src/copy/copy';
import { SAVING_AFTER, SHOW_AFTER, STUCK_AFTER } from '../src/platform/waits';
import { ChatBody } from '../src/features/team/chat';
import { ReviewBody } from '../src/features/review/check';
import { CommentsBody } from '../src/features/review/comments';
import { DraftBlock } from '../src/features/writing/draft';
import { MentionBody } from '../src/features/writing/mention';
import type { ChatController } from '../src/features/team/use-chat';
import type { DraftController } from '../src/features/writing/use-draft';
import type { CommentsController, NowController } from '../src/features/review/use-review';
import type { ReadingController } from '../src/features/review/use-reading';
import { Library } from '../src/features/library/Library';
import { MetaLine } from '../src/features/writing/write-parts';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import { DocumentGaps } from '../src/ui/skeletons';

type Tree = renderer.ReactTestRenderer;
let mockWidth = 393;
let mockSync: Record<string, unknown> = {};
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() } }));
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ queue: [], client: { discard: jest.fn(), askAgain: jest.fn() }, refresh: jest.fn(), standing: 'ready' }) }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: null, reading: { author: '', works: [], views: {}, resumes: {} }, failure: null, current: null, choose: jest.fn() }) }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: { name: 'Mac de prueba' }, state: { kind: 'connected', route: 'wifi' } }) }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => mockSync }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: mockWidth, height: 852, scale: 3, fontScale: 1 }) }));

const themed = (child: React.ReactElement) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>{child}</KimenThemeProvider>
  </SafeAreaProvider>
);
const drawn: Tree[] = [];
function draw(child: React.ReactElement): Tree {
  let tree!: Tree;
  act(() => void (tree = renderer.create(themed(child))));
  drawn.push(tree);
  return tree;
}
const wait = (time: number) => act(async () => void (await jest.advanceTimersByTimeAsync(time)));
const has = (tree: Tree, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string').length > 0;
const press = (tree: Tree, id: string) => act(async () => void tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0]!.props.onPress());
const texts = (tree: Tree) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));

beforeEach(() => {
  jest.useFakeTimers();
  mockWidth = 393;
  mockSync = { running: false, progress: null, firstCopy: false, state: { conflicts: [] } };
});
afterEach(() => {
  act(() => drawn.splice(0).forEach((tree) => tree.unmount()));
  jest.useRealTimers();
});

describe('a page of the work', () => {
  it('draws its shape while it is read, and offers to try again when it could not be', () => {
    const onRetry = jest.fn();
    expect(has(draw(<ReadState failed={false} onRetry={onRetry} gaps={<DocumentGaps />} />), 'gaps-document')).toBe(true);
    const failed = draw(<ReadState failed onRetry={onRetry} gaps={<DocumentGaps />} />);
    expect(has(failed, 'gaps-document')).toBe(false);
    act(() => failed.root.findAll((node) => node.props.testID === 'doc-retry' && typeof node.props.onPress === 'function')[0]!.props.onPress());
    expect(onRetry).toHaveBeenCalledTimes(1);
  });
});

describe('the library', () => {
  it('draws the shape of the trees and the real count while the first copy comes from the Mac', () => {
    mockSync = { ...mockSync, running: true, firstCopy: true, progress: { stage: 'receiving', done: 12, total: 41 } };
    const tree = draw(<Library />);
    expect(has(tree, 'gaps-library')).toBe(true);
    expect(tree.root.findAll((node) => node.props.max === 41 && node.props.value === 12).length).toBeGreaterThan(0);
  });
  it('says it has no trees only once it knows', () => {
    const tree = draw(<Library />);
    expect(has(tree, 'gaps-library')).toBe(false);
    expect(has(tree, 'library-empty')).toBe(true);
  });
});

describe('the review of a part', () => {
  const comments = (over: object) => ({ cards: null, unread: false, draft: null, active: null, busy: null, trouble: null, load: jest.fn(async () => undefined), ...over }) as unknown as CommentsController;
  const now = (over: object) => ({ report: null, busy: false, trouble: null, names: [], warnings: [], steps: [], at: null, leftWords: 0, run: jest.fn(async () => null), ...over }) as unknown as NowController;
  const reading = { offered: [], chosen: [], news: null, last: null, running: false, again: false, standing: 'ready' } as unknown as ReadingController;
  const reviewBody = (ctl: NowController) => (
    <ReviewBody now={ctl} spelling={{ count: 0, words: [] }} onGoToSpelling={() => undefined} onOpenRoot={() => undefined} reading={reading} gender="feminine" noun="parte" selected={false} onComments={() => undefined} published={false} readable />
  );
  it('does not say its comments cannot be read before it tried, and offers to read them again when it could not', async () => {
    const waiting = draw(<CommentsBody ctl={comments({})} catalogue={null} onRoot={() => undefined} onAsk={async () => false} />);
    expect(has(waiting, 'gaps-cards')).toBe(true);
    expect(texts(waiting)).not.toContain(es.comments.unavailable);
    const ctl = comments({ unread: true });
    const unread = draw(<CommentsBody ctl={ctl} catalogue={null} onRoot={() => undefined} onAsk={async () => false} />);
    expect(texts(unread)).toContain(es.comments.unavailable);
    await press(unread, 'comments-retry');
    expect(ctl.load).toHaveBeenCalledTimes(1);
  });
  it('draws the shape of what «Al momento» will find, and says why when it could not look', async () => {
    expect(has(draw(reviewBody(now({}))), 'gaps-lines')).toBe(true);
    const ctl = now({ trouble: 'failed' });
    const tree = draw(reviewBody(ctl));
    expect(texts(tree)).toContain(words.now.unreadable);
    await press(tree, 'check-again');
    expect(ctl.run).toHaveBeenCalledTimes(1);
  });
  it('draws the rows of the roots she can mention until they are read', () => {
    expect(has(draw(<MentionBody catalogue={null} unread={false} onPick={() => undefined} />), 'gaps-rows')).toBe(true);
    expect(texts(draw(<MentionBody catalogue={null} unread onPick={() => undefined} />))).toEqual([words.mention.unread]);
  });
});

describe('the AI', () => {
  const chat = (over: object) => ({ standing: 'ready', conversations: [], queued: [], current: null, trouble: null, deciding: null, asking: false, lost: false, running: false, conversationId: null, load: jest.fn(async () => undefined), stop: jest.fn(async () => undefined), pick: jest.fn(), ...over }) as unknown as ChatController;
  const body = (ctl: ChatController) => <ChatBody chat={ctl} quoted={null} onClearQuote={() => undefined} />;
  const thinking = {
    id: 'c1', title: 'Mareas', updatedAt: 'x', model: null,
    turns: [{ id: 't1', branch: { id: 'b', label: 'Parte (I)' }, quote: null, question: '¿Qué sabe Iris?', model: null, reading: ['Iris'], answer: '', stage: 'thinking', resetAt: null, proposals: [], branchProposals: [], sent: null }],
  };
  it('does not say there is no conversation until the Mac has said so', async () => {
    const asking = draw(body(chat({ asking: true })));
    await wait(SHOW_AFTER);
    expect(texts(asking)).toContain(es.waits.askingMac);
    expect(texts(asking)).not.toContain(es.chat.empty);
    expect(texts(draw(body(chat({}))))).toContain(es.chat.empty);
  });
  it('says what it is reading, can be stopped, and says at thirty seconds that nobody answers', async () => {
    const ctl = chat({ current: thinking, running: true });
    const tree = draw(body(ctl));
    await wait(SHOW_AFTER);
    expect(texts(tree)).toContain('Leyendo: Iris');
    await wait(STUCK_AFTER - SHOW_AFTER);
    expect(texts(tree)).toContain(es.waits.stuckTitle);
    await press(tree, 'chat-thinking-stop');
    expect(ctl.stop).toHaveBeenCalledTimes(1);
    await press(tree, 'chat-thinking-go-on');
    expect(ctl.pick).toHaveBeenCalledWith(thinking);
  });
  it('writes a draft that can be stopped, from the moment the Mac took it', async () => {
    const draft = { state: null, asked: true, queued: [], trouble: null, busy: false, stop: jest.fn(async () => undefined), resume: jest.fn(async () => undefined) } as unknown as DraftController;
    const tree = draw(<DraftBlock draft={draft} />);
    await wait(SHOW_AFTER);
    expect(texts(tree)).toContain(aiWords.draft.writing);
    await wait(STUCK_AFTER);
    await press(tree, 'draft-writing-stop');
    expect(draft.stop).toHaveBeenCalledTimes(1);
  });
});

describe('saving', () => {
  it('is said only when it takes more than a second', async () => {
    const line = (saving: boolean) => <MetaLine state="Borrador" line="Borrador" save="unsaved" saving={saving} />;
    const tree = draw(line(true));
    await wait(SAVING_AFTER - 1);
    expect(texts(tree)).not.toContain(es.waits.saving);
    await wait(1);
    expect(texts(tree)).toContain(es.waits.saving);
    act(() => tree.update(themed(line(false))));
    expect(texts(tree)).not.toContain(es.waits.saving);
  });
});
