// The shared pieces of waiting, with the clock in the test's hands: the button that turns off, spins and tells how it ended, the gaps that
// breathe or keep still, and what stands in the place of an answer by how long it has been waited for.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { AccessibilityInfo, Animated, Text } from 'react-native';
import renderer, { act } from 'react-test-renderer';
import { es } from '@ui/copy/es';

import { LONG_AFTER, SHOW_AFTER, STUCK_AFTER, type Outcome } from '../src/platform/waits';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import { AfterPaint, DocumentGaps } from '../src/ui/skeletons';
import { AnswerWait, Gap, Skeleton, WaitButton, WaitIcon } from '../src/ui/waits';

const words = es.waits;
type Tree = renderer.ReactTestRenderer;

const themed = (child: React.ReactElement) => (
  <KimenThemeProvider theme={selectVivariumTheme} groups={[icon, progress].map(vivariumGroup)}>
    {child}
  </KimenThemeProvider>
);
function draw(child: React.ReactElement): Tree {
  let tree!: Tree;
  act(() => void (tree = renderer.create(themed(child))));
  return tree;
}
const wait = (time: number) => act(async () => void (await jest.advanceTimersByTimeAsync(time)));
const host = (tree: Tree, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string')[0];
const button = (tree: Tree, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0]!;
const press = (tree: Tree, id: string) => act(async () => void button(tree, id).props.onPress());
const texts = (tree: Tree) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));
const spins = (tree: Tree, label: string) => tree.root.findAll((node) => node.props.label === label && node.props.size === 'sm').length > 0;

/** Work that ends when the test says so. */
function held() {
  let end!: (outcome: Outcome) => void;
  let fail!: () => void;
  const work = jest.fn(() => new Promise<Outcome>((resolve, reject) => {
    end = resolve;
    fail = () => reject(new Error('gone'));
  }));
  return { work, end: (outcome: Outcome) => act(async () => end(outcome)), fail: () => act(async () => fail()) };
}

beforeEach(() => {
  jest.useFakeTimers();
  jest.spyOn(AccessibilityInfo, 'announceForAccessibility').mockImplementation(() => undefined);
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

describe('a button that waits', () => {
  it('turns off at once and spins only after 200 milliseconds', async () => {
    const { work, end } = held();
    const tree = draw(<WaitButton label="Crear" doing="Creando" work={work} testID="b" />);
    await press(tree, 'b');
    expect(button(tree, 'b').props.accessibilityState).toEqual({ disabled: true, busy: true });
    await wait(SHOW_AFTER - 1);
    expect(spins(tree, 'Creando')).toBe(false);
    await wait(1);
    expect(spins(tree, 'Creando')).toBe(true);
    await end(undefined);
    expect(spins(tree, 'Creando')).toBe(false);
    expect(button(tree, 'b').props.disabled).toBe(false);
  });
  it('keeps its width while it waits', async () => {
    const { work } = held();
    const tree = draw(<WaitButton label="Crear" doing="Creando" work={work} testID="b" />);
    act(() => button(tree, 'b').props.onLayout({ nativeEvent: { layout: { width: 143 } } }));
    await press(tree, 'b');
    await wait(SHOW_AFTER);
    expect(JSON.stringify(button(tree, 'b').props.style)).toContain('"minWidth":143');
    // The word is still there, under the ring, so nothing around it moves.
    expect(texts(tree)).toContain('Crear');
  });
  it('cannot be pressed twice', async () => {
    const { work } = held();
    const tree = draw(<WaitButton label="Crear" doing="Creando" work={work} testID="b" />);
    const twice = button(tree, 'b').props.onPress as () => void;
    await act(async () => {
      twice();
      twice();
    });
    expect(work).toHaveBeenCalledTimes(1);
  });
  it('says what it did for two seconds, and is itself again', async () => {
    const { work, end } = held();
    const tree = draw(<WaitButton label="Copiar" doing="Copiando" work={work} testID="b" />);
    await press(tree, 'b');
    await end({ done: words.copied });
    expect(texts(tree)).toEqual([words.copied]);
    await wait(1_999);
    expect(texts(tree)).toEqual([words.copied]);
    await wait(1);
    expect(texts(tree)).toEqual(['Copiar']);
  });
  it('says why it failed beside it, offers to try again and takes the reason away when it does', async () => {
    const { work, end } = held();
    const tree = draw(<WaitButton label="Crear" doing="Creando" work={work} testID="b" />);
    await press(tree, 'b');
    await end({ failed: 'Tu Mac no responde.' });
    expect(texts(tree)).toEqual([words.retry, 'Tu Mac no responde.']);
    expect(AccessibilityInfo.announceForAccessibility).toHaveBeenCalledWith('Tu Mac no responde.');
    await press(tree, 'b');
    expect(work).toHaveBeenCalledTimes(2);
    expect(host(tree, 'b-reason')).toBeUndefined();
  });
  it('does not spin for ever when its work breaks', async () => {
    const { work, fail } = held();
    const tree = draw(<WaitButton label="Crear" doing="Creando" work={work} testID="b" />);
    await press(tree, 'b');
    await fail();
    expect(texts(tree)).toEqual([words.retry, words.failed]);
  });
  it('never waits for work that ends inside the press', async () => {
    const tree = draw(<WaitButton label="Abrir" doing="Abriendo" work={() => undefined} testID="b" />);
    await press(tree, 'b');
    expect(button(tree, 'b').props.disabled).toBe(false);
  });
  it('waits for work that someone else began', async () => {
    const tree = draw(<WaitButton label="Traer" doing="Copiando" busy work={() => undefined} testID="b" />);
    await wait(SHOW_AFTER);
    expect(button(tree, 'b').props.disabled).toBe(true);
    expect(spins(tree, 'Copiando')).toBe(true);
  });
  it('spins in its place when it is only an icon', async () => {
    const { work, end } = held();
    const tree = draw(<WaitIcon name="check" label="Aceptar" color="#000" work={work} testID="i" />);
    await press(tree, 'i');
    await wait(SHOW_AFTER);
    expect(button(tree, 'i').props.accessibilityState).toEqual({ disabled: true, busy: true });
    expect(spins(tree, 'Aceptar')).toBe(true);
    await end(undefined);
    expect(button(tree, 'i').props.disabled).toBe(false);
  });
});

describe('the gaps', () => {
  it('are one busy place with a name, whatever they draw', () => {
    const tree = draw(<DocumentGaps />);
    const gaps = host(tree, 'gaps-document')!;
    expect(gaps.props.accessibilityRole).toBe('progressbar');
    expect(gaps.props.accessibilityLabel).toBe(words.opening);
    expect(gaps.props.accessibilityState).toEqual({ busy: true });
  });
  it('are counted by the screen’s thread, come all at once at 200 milliseconds and breathe every 2.4 seconds', () => {
    const timing = jest.spyOn(Animated, 'timing');
    draw(<Skeleton><Gap /></Skeleton>);
    const asked = timing.mock.calls.map(([, config]) => ({ duration: config.duration, native: config.useNativeDriver }));
    expect(asked).toContainEqual({ duration: SHOW_AFTER, native: true });
    expect(asked).toContainEqual({ duration: 2_400, native: true });
  });
  it('keep still when she asked for less motion', async () => {
    jest.spyOn(AccessibilityInfo, 'isReduceMotionEnabled').mockResolvedValue(true);
    const tree = draw(<Text>todavía nada</Text>);
    await wait(0);
    const timing = jest.spyOn(Animated, 'timing');
    act(() => tree.update(themed(<Skeleton><Gap /></Skeleton>)));
    expect(timing.mock.calls.map(([, config]) => config.duration)).toEqual([SHOW_AFTER]);
  });
  it('are on the screen before a page that reads while it draws', async () => {
    const read = jest.fn(() => <Text>leído</Text>);
    const Page = () => read();
    const tree = draw(<AfterPaint gaps={<Text>huecos</Text>}><Page /></AfterPaint>);
    expect(texts(tree)).toEqual(['huecos']);
    expect(read).not.toHaveBeenCalled();
    await wait(0);
    expect(texts(tree)).toEqual(['leído']);
  });
});

describe('an answer that comes from somewhere else', () => {
  const answer = (over: Partial<React.ComponentProps<typeof AnswerWait>> = {}) => <AnswerWait who="Claude" title="Leyendo la parte" detail="12 de 41 partes" testID="w" {...over} />;
  it('is silent, then says what it reads, then how to stop it, and at thirty seconds that nobody answers', async () => {
    const onStop = jest.fn();
    const tree = draw(answer({ onStop }));
    expect(texts(tree)).toEqual([]);
    await wait(SHOW_AFTER);
    expect(texts(tree)).toEqual(['Leyendo la parte']);
    await wait(LONG_AFTER - SHOW_AFTER);
    expect(texts(tree)).toEqual(['Leyendo la parte', '12 de 41 partes', words.stop]);
    await wait(STUCK_AFTER - LONG_AFTER);
    expect(texts(tree)).toEqual([words.stuckTitle, 'Claude no contesta desde hace 30 segundos. Lo que escribiste sigue aquí.', words.goOn, words.stop]);
    await press(tree, 'w-stop');
    expect(onStop).toHaveBeenCalledTimes(1);
  });
  it('goes on waiting when she says so, and asks again thirty seconds later', async () => {
    const onGoOn = jest.fn();
    const tree = draw(answer({ onGoOn }));
    await wait(STUCK_AFTER);
    await press(tree, 'w-go-on');
    expect(onGoOn).toHaveBeenCalledTimes(1);
    expect(texts(tree)[0]).toBe('Leyendo la parte');
    await wait(STUCK_AFTER);
    expect(texts(tree)[0]).toBe(words.stuckTitle);
  });
  it('is not stuck while there are signs of life', async () => {
    const tree = draw(answer({ beat: 1 }));
    await wait(STUCK_AFTER - 1);
    act(() => tree.update(themed(answer({ beat: 2 }))));
    await wait(STUCK_AFTER - 1);
    expect(texts(tree)[0]).toBe('Leyendo la parte');
    await wait(1);
    expect(texts(tree)[0]).toBe(words.stuckTitle);
  });
  it('counts only what was counted, and offers no stop where nothing can be stopped', async () => {
    const tree = draw(answer({ count: { value: 12, max: 41, label: '12 de 41 partes' } }));
    await wait(LONG_AFTER);
    const bar = tree.root.findAll((node) => node.props.max === 41 && node.props.value === 12);
    expect(bar.length).toBeGreaterThan(0);
    expect(host(tree, 'w-stop')).toBeUndefined();
  });
});
