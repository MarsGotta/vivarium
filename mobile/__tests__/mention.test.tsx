// «Mencionar» puts a name where the caret is and leaves her writing there: the page no longer takes the focus for words
// that are inserted, so the screen asks it to.
import renderer, { act } from 'react-test-renderer';

import { usePanelActions } from '../src/features/writing/use-panel-actions';

test('a name chosen in «Mencionar» goes in, and then the text has the caret and the keyboard', () => {
  const sent: object[] = [];
  const screen = { handle: { current: { send: (message: object) => void sent.push(message) } } };
  const panels = { setPanel: jest.fn() };
  const review = { comments: {}, now: {}, mentions: {}, draft: {}, chat: {} };
  let acts!: ReturnType<typeof usePanelActions>;
  function Probe() {
    acts = usePanelActions(screen as never, panels as never, review as never);
    return null;
  }
  act(() => void renderer.create(<Probe />));

  act(() => acts.mention('Nora'));

  expect(sent).toEqual([{ type: 'insert', text: 'Nora' }, { type: 'focusCaret' }]);
  expect(panels.setPanel).toHaveBeenCalledWith(null);
});
