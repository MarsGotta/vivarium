import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import renderer, { act } from 'react-test-renderer';
import type { ChangeCard, ChangeItem } from '@engine/bindings';

import { cardCall, undoCall } from '../src/features/team/ai';
import { Changes, type CardDoing } from '../src/features/team/changes';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const rename = (status: ChangeItem['status'] = 'open'): ChangeItem => ({
  change: { kind: 'root', root: 'roots/characters/nora.md', edit: { kind: 'rename', to: 'Lena' } },
  status,
  names: { root: 'Nora' },
  undoable: false,
});
const scene = (status: ChangeItem['status'] = 'open'): ChangeItem => ({
  change: { kind: 'scene', part: 'branches/part-1.md', edit: { kind: 'set', scene: 1, when: 'al alba', place: 'el muelle' } },
  status,
  names: { part: 'La marea', number: '1' },
  undoable: false,
});
const card = (...items: ChangeItem[]): ChangeCard => ({ id: 'c1', rationale: '', items });

function doing(over: Partial<CardDoing> = {}): CardDoing {
  const done = jest.fn(async () => undefined);
  return { busy: false, undoable: new Set(), apply: done, reject: done, undo: done, ...over };
}
function draw(shown: ChangeCard, does: CardDoing): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
      <Changes card={shown} doing={does} />
    </KimenThemeProvider>,
  )));
  return tree;
}
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const press = (tree: renderer.ReactTestRenderer, id: string) => act(async () => tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0]!.props.onPress());
const texts = (tree: renderer.ReactTestRenderer) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join('')).join('\n');

describe('a card of changes on the phone', () => {
  it('accepts several at once with what she saw, and her words where she edited', async () => {
    const does = doing();
    const shown = card(rename(), scene());
    const tree = draw(shown, does);
    expect(texts(tree)).toContain('Aceptar todo');
    await press(tree, 'change-accept-c1');
    expect(does.apply).toHaveBeenLastCalledWith(shown, [null, null]);
    await press(tree, 'change-edit-c1');
    act(() => byId(tree, 'change-text-0')[0]!.props.onChangeText('Iris'));
    // What she cannot edit is still on the card while she edits.
    expect(texts(tree)).toContain('el muelle');
    await press(tree, 'change-accept-c1');
    expect(does.apply).toHaveBeenLastCalledWith(shown, ['Iris', 'al alba']);
  });

  it('rejects, and says nothing more than that once decided', async () => {
    const does = doing();
    const tree = draw(card(rename()), does);
    await press(tree, 'change-reject-c1');
    expect(does.reject).toHaveBeenCalled();
    const after = draw(card(rename('rejected')), doing());
    expect(texts(after)).toContain('Rechazada');
    expect(byId(after, 'change-accept-c1')).toHaveLength(0);
  });

  it('says a root changed only for roots, and takes back only what can be', async () => {
    const roots = draw(card(rename('accepted')), doing());
    expect(texts(roots)).toContain('la raíz cambió');
    expect(byId(roots, 'change-undo-c1')).toHaveLength(0);
    const does = doing({ undoable: new Set(['c1']) });
    const tree = draw(card(scene('accepted')), does);
    expect(texts(tree)).not.toContain('la raíz cambió');
    await press(tree, 'change-undo-c1');
    expect(does.undo).toHaveBeenCalled();
  });

  it('says a change to a template or to the tree in the words of their screens', () => {
    const item = (change: ChangeItem['change'], names: ChangeItem['names']): ChangeItem => ({ change, status: 'open', names, undoable: false });
    const tree = draw(card(
      item({ kind: 'template', template: 'Character', change: { kind: 'holds', name: 'Voz', holds: 'list' } }, { template: 'Personaje' }),
      item({ kind: 'tree', setting: { kind: 'set', outlineName: 'Temario', dash: 'list' } }, {}),
      item({ kind: 'tree', setting: { kind: 'addLevel', singular: 'Tomo', plural: 'Tomos', gender: 'masculine', numbered: true } }, {}),
    ), doing());
    expect(texts(tree)).toContain('Personaje · «Voz» pasa a guardar: Lista');
    expect(texts(tree)).toContain('El orden se llama: Temario\nUn guion al empezar: Hace una lista');
    expect(texts(tree)).toContain('Nivel nuevo encima: Tomo · en plural: Tomos · se dice: el · con números');
  });

  it('says that roots change too, and how many', () => {
    const item = (change: ChangeItem['change']): ChangeItem => ({ change, status: 'open', names: { template: 'Personaje', group: 'Personajes', roots: '2' }, undoable: false });
    const renamed = item({ kind: 'template', template: 'Character', change: { kind: 'changeProperty', name: 'Voz', to: 'Timbre' } });
    const holds = item({ kind: 'template', template: 'Character', change: { kind: 'holds', name: 'Voz', holds: 'list' } });
    const said = texts(draw(card(renamed, holds), doing()));
    expect(said).toContain('Cambia en las 2 raíces que la usan. Lo escrito no se toca.');
    expect(said).toContain('2 personajes ya la tienen escrita.');
  });

  it('asks the Mac with the card and takes it back by its id', () => {
    const shown = card(rename());
    expect(JSON.parse(cardCall('w', 't', shown, { words: ['Iris'] }))).toEqual({ type: 'decide', workId: 'w', conversationId: 't', proposalId: 'c1', action: { kind: 'apply', shown, words: ['Iris'] } });
    expect(JSON.parse(cardCall('w', 't', shown, 'reject')).action).toEqual({ kind: 'reject', reason: null });
    expect(JSON.parse(undoCall('w', 't', shown))).toEqual({ type: 'undo', workId: 'w', conversationId: 't', proposalId: 'c1' });
  });
});
