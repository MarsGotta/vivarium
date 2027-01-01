// «Añadir a una raíz» (P21): what is asked of the engine, and that nothing is written before she says so or over words the file
// does not hold.
import renderer, { act } from 'react-test-renderer';

import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';

import { AdditionBody } from '../src/features/roots/addition';
import { useAddition, type AdditionController } from '../src/features/roots/use-addition';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import type { ReviewPorts } from '../src/editor/part-ports';

jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { push: jest.fn(), back: jest.fn() }, useGlobalSearchParams: () => ({}) }));

jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: null, reading: null, current: null }) }));

jest.mock('../src/features/roots/Roots', () => ({ SearchField: () => null }));

const root = { id: 'nora.md', name: 'Nora Vance', typeId: 'Character', aliases: [] };
const options = { roots: [root], near: ['nora.md'], recent: [], source: '8 (III)', draft: true, saved: null, occurrences: 1 };

function held(state = 'saved') {
  const space = {
    additionOptions: jest.fn(() => JSON.stringify(options)),
    additionTarget: jest.fn(() => JSON.stringify({ fields: [], learns: null, knowers: [], together: null })),
    addToRoot: jest.fn(() => JSON.stringify({ kind: 'added', id: 'a1', rootId: 'nora.md', name: 'Nora' })),
    createAdditionRoot: jest.fn(),
    undoAddition: jest.fn(),
  };
  const saver = { current: { state, flush: jest.fn(async () => undefined) } };
  const ports = { space, work: 'mareas', part: 'ch-08/part-3.md', saver, editor: { current: null }, reread: jest.fn() } as unknown as ReviewPorts;
  let ctl!: AdditionController;
  function Probe() {
    ctl = useAddition(ports, jest.fn(), jest.fn(), jest.fn());
    return null;
  }
  act(() => void renderer.create(<Probe />));
  return { ctl: () => ctl, space };
}

/** The card as it is drawn over what the controller asks now. */
function drawn(ctl: AdditionController) {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <AdditionBody ctl={ctl} asked={ctl.asked!} types={[]} gender="feminine" />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  return tree;
}
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function');

describe('«Añadir a una raíz»', () => {
  it('saves what she typed, asks with the part as the source and writes nothing yet', async () => {
    const { ctl, space } = held();
    await act(async () => void (await ctl().open('  el farol del porche ')));
    expect(space.additionOptions).toHaveBeenCalledWith('mareas', JSON.stringify({ document: 'ch-08/part-3.md', words: 'el farol del porche', blockId: null, fromAi: false, title: null }));
    expect(ctl().asked?.step).toEqual({ name: 'choose' });
    expect(space.addToRoot).not.toHaveBeenCalled();
  });

  it('does not open over words the file does not hold', async () => {
    const { ctl, space } = held('unsaved');
    await act(async () => void (await ctl().open('el farol')));
    expect(space.additionOptions).not.toHaveBeenCalled();
    expect(ctl().asked).toBeNull();
  });

  it('E68 · keeps the words as a property of the root she chooses, with the part as its source', async () => {
    const { ctl, space } = held();
    await act(async () => void (await ctl().open('huele a sal')));
    act(() => ctl().choose(root));
    act(() => ctl().add({ kind: 'field', key: 'Cómo se siente estar ahí' }, 'huele a sal', false));
    expect(JSON.parse((space.addToRoot.mock.calls[0] as unknown as string[])[1]!)).toMatchObject({
      rootId: 'nora.md',
      keep: { kind: 'field', key: 'Cómo se siente estar ahí' },
      source: { document: 'ch-08/part-3.md' },
    });
  });

  it('E70 · a property that says something else offers to change it from this part on, and writes nothing until she chooses', async () => {
    const { ctl, space } = held();
    space.additionTarget.mockReturnValue(JSON.stringify({ fields: [{ key: 'Coche', label: 'Coche', value: 'azul' }], learns: null, knowers: [], together: null }));
    space.addToRoot.mockReturnValue(JSON.stringify({ kind: 'conflict', field: 'Coche', existing: 'azul', existingFrom: null, since: '8 (III)' }));
    await act(async () => void (await ctl().open('gris')));
    act(() => ctl().choose(root));
    act(() => ctl().add({ kind: 'field', key: 'Coche' }, 'gris', false));
    const tree = drawn(ctl());
    const written = JSON.stringify(tree.toJSON());
    expect(written).toContain('Cambia desde 8 (III)');
    expect(written).toContain('Era un error: cambiarlo del todo');
    expect(written).not.toContain('Guardar las dos');
    expect(space.addToRoot).toHaveBeenCalledTimes(1);
    act(() => byId(tree, 'add-answer-since')[0]!.props.onPress());
    act(() => byId(tree, 'add-next')[0]!.props.onPress());
    expect(JSON.parse((space.addToRoot.mock.calls[1] as unknown as string[])[1]!)).toMatchObject({ resolution: 'since' });
  });

  it('keeps the words once she chooses, says where, and can take it back', async () => {
    const { ctl, space } = held();
    await act(async () => void (await ctl().open('el farol')));
    act(() => ctl().choose(root));
    act(() => ctl().add({ kind: 'quote' }, 'el farol', false));
    expect(space.addToRoot).toHaveBeenCalledTimes(1);
    expect(ctl().toast?.text).toBe('Añadido a Nora');
    act(() => ctl().undo());
    expect(space.undoAddition).toHaveBeenCalledWith('mareas', 'a1');
    expect(ctl().toast).toBeNull();
  });

  it('says since when a secret is learnt only when the words are in a place with a name, as on the Mac', async () => {
    const { ctl, space } = held();
    space.additionOptions.mockReturnValue(JSON.stringify({ ...options, source: null }));
    space.additionTarget.mockReturnValue(JSON.stringify({ fields: [], learns: 'Alguien lo descubre', knowers: [{ id: 'iris.md', name: 'Iris', typeId: 'Character', aliases: [] }], together: null }));
    Object.assign(space, { discoveries: () => JSON.stringify({ parts: [], secrets: [] }) });
    await act(async () => void (await ctl().open('se lo cuenta')));
    act(() => ctl().choose(root));
    const written = JSON.stringify(drawn(ctl()).toJSON());
    expect(written).toContain('Alguien lo descubre');
    expect(written).not.toContain('Desde');
  });

  const iris = { id: 'iris.md', name: 'Iris', typeId: 'Character', aliases: [] };
  const read = { parts: [{ id: 'ch-10/part-1.md', label: '10 (I)' }, { id: 'ch-08/part-3.md', label: '8 (III)' }], secrets: [{ id: 'nora.md', claims: [{ who: 'iris.md', planned: { at: 0 } }] }] };

  async function learning() {
    const { ctl, space } = held();
    space.additionTarget.mockReturnValue(JSON.stringify({ fields: [], learns: 'Alguien se entera aquí', knowers: [iris], together: null }));
    Object.assign(space, { discoveries: jest.fn(() => JSON.stringify(read)), changeDiscovery: jest.fn(() => JSON.stringify({ undo: 'u7' })) });
    await act(async () => void (await ctl().open('Iris lo vio desde el muelle')));
    act(() => ctl().choose(root));
    return { ctl, space: space as typeof space & { changeDiscovery: jest.Mock } };
  }

  it('E172 · someone finds it out here: the sentence is its source, the planned moment moves and it can be taken back', async () => {
    const { ctl, space } = await learning();
    const tree = drawn(ctl());
    expect(JSON.stringify(tree.toJSON())).toContain('Lo tenías previsto en 10 (I). Pasa a 8 (III).');
    act(() => byId(tree, 'add-do')[0]!.props.onPress());
    expect(JSON.parse((space.changeDiscovery.mock.calls[0] as unknown as string[])[2]!)).toMatchObject({ kind: 'reached', who: 'iris.md', know: 'knows', part: 'ch-08/part-3.md', quote: 'Iris lo vio desde el muelle' });
    expect(space.addToRoot).not.toHaveBeenCalled();
    act(() => ctl().undo());
    expect(space.undoAddition).toHaveBeenCalledWith('mareas', 'u7');
  });

  it('E172 · with «Lo sospecha» the planned moment stays where it was', async () => {
    const { ctl, space } = await learning();
    const tree = drawn(ctl());
    act(() => byId(tree, 'add-certainty')[0]!.props.onPress());
    act(() => byId(tree, 'add-certainty-suspects')[0]!.props.onPress());
    expect(JSON.stringify(tree.toJSON())).not.toContain('Lo tenías previsto');
    act(() => byId(tree, 'add-do')[0]!.props.onPress());
    expect(JSON.parse((space.changeDiscovery.mock.calls[0] as unknown as string[])[2]!)).toMatchObject({ know: 'suspects' });
  });
});
