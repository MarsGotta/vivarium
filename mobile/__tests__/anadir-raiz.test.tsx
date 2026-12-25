// «Añadir a una raíz» (P21): what is asked of the engine, and that nothing is written before she says so or over words the file
// does not hold.
import React from 'react';
import renderer, { act } from 'react-test-renderer';

import { useAddition, type AdditionController } from '../src/review/use-addition';
import type { ReviewPorts } from '../src/review/use-review';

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
});
