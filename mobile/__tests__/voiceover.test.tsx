// What VoiceOver reads and moves. A view says its label only when it is an element of its own (`accessible`).
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import renderer, { act } from 'react-test-renderer';

import { Donde } from '../src/features/documents/donde';
import { Guia } from '../src/features/documents/guia';
import { Tono } from '../src/features/documents/tono';
import type { DialModel, GuideModel, ToneModel, WhereModel } from '../src/features/documents/docs';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

jest.mock('expo-router', () => ({ router: { push: jest.fn() } }));
jest.mock('../src/ui/insets', () => ({ useInsets: () => ({ top: 0, bottom: 0 }) }));

const draw = (element: React.ReactElement) => {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
        {element}
      </KimenThemeProvider>,
    );
  });
  return tree;
};

/** The views VoiceOver stops at that are named `label`. */
const heard = (tree: renderer.ReactTestRenderer, label: string) =>
  tree.root.findAll((node) => typeof node.type === 'string' && node.props.accessibilityLabel === label && node.props.accessible === true);

const dial = (value: number | null, blockId: string | null = 'b1'): DialModel => ({ name: 'Ritmo', low: 'Lento', high: 'Vivo', blockId, value, percent: 0, text: '' });
const tone = (one: DialModel): ToneModel => ({ title: 'Tono', layers: [], dials: [one], scale: 4, heads: [], yes: null, never: null, updated: '', notes: [] });

describe('a dial of the tone', () => {
  const moved = (one: DialModel, actionName: string) => {
    const onDial = jest.fn();
    const tree = draw(<Tono model={tone(one)} work="Mareas" onDial={onDial} onVoice={() => undefined} />);
    const [node] = heard(tree, 'Ritmo');
    act(() => node!.props.onAccessibilityAction?.({ nativeEvent: { actionName } }));
    return { node: node!, onDial };
  };

  it('is moved a step with VoiceOver, and no further than its ends', () => {
    const { node, onDial } = moved(dial(2), 'increment');
    expect(node.props.accessibilityActions).toEqual([{ name: 'decrement' }, { name: 'increment' }]);
    expect(onDial).toHaveBeenCalledWith('b1', 3);
    expect(moved(dial(2), 'decrement').onDial).toHaveBeenCalledWith('b1', 1);
    expect(moved(dial(4), 'increment').onDial).not.toHaveBeenCalled();
    expect(moved(dial(null), 'increment').onDial).toHaveBeenCalledWith('b1', 1);
  });

  it('is only read when it has nowhere to be written', () => {
    const { node, onDial } = moved(dial(2, null), 'increment');
    expect(node.props.accessibilityRole).toBeUndefined();
    expect(onDial).not.toHaveBeenCalled();
  });
});

it('the squares of a practice say how many of the last parts have it', () => {
  const item = { blockId: 'b1', eyebrow: 'Ahora', since: '', title: 'Menos adverbios', text: '', not: null, so: null, trace: [true, false, true], worked: null, workedShort: null };
  const model: GuideModel = { space: '', main: item, also: [], quote: null, checklist: null, settled: [], current: null, updated: '', notes: [] };
  const tree = draw(<Guia model={model} onSettle={() => undefined} onCheck={() => undefined} />);
  expect(heard(tree, '2 / 3')).not.toHaveLength(0);
});

it('the week and how far the season goes are said', () => {
  const model = {
    together: true,
    lastClose: '',
    heading: 'Martes 15',
    headingShort: 'Martes 15',
    today: null,
    season: { heading: 'La obra', meta: null, progressLabel: '3 de 8 partes', total: 8, value: 3, tally: '' },
    plan: { days: [{ key: 'd1', letter: 'M', day: '15', title: 'Martes 15, publicar', state: 'pub' }], pace: null, buffer: null },
    since: null,
    pending: [],
    notes: [],
  } as unknown as WhereModel;
  const tree = draw(<Donde model={model} onWrite={() => undefined} onOutline={() => undefined} onDecisions={() => undefined} onPractice={() => undefined} />);
  expect(heard(tree, '3 de 8 partes')).not.toHaveLength(0);
  expect(heard(tree, 'Martes 15, publicar')).not.toHaveLength(0);
});
