// A result of the search opens a long page at its line, not at its top.
import { type ComponentRef, type Ref, useImperativeHandle } from 'react';
import type { ScrollView, View } from 'react-native';
import renderer, { act } from 'react-test-renderer';

import { Bringer, useBrought } from '../src/ui/bring';

type Seen = ComponentRef<typeof View>;

const inside = {} as Seen;
const scrollTo = jest.fn();
const page = { current: { getInnerViewRef: () => inside, scrollTo } as unknown as ComponentRef<typeof ScrollView> };

/** A line that lies `top` points down the page. */
function Drawn({ ref, top }: { ref: Ref<Seen>; top: number }) {
  useImperativeHandle(ref, () => ({ measureLayout: (over: Seen, then: (left: number, top: number) => void) => over === inside && then(16, top) }) as unknown as Seen, [top]);
  return null;
}
function Line({ top, found }: { top: number; found: boolean }) {
  return <Drawn ref={useBrought(found)} top={top} />;
}
const lines = (found: number) => (
  <Bringer scroll={page}>
    {[40, 900, 2400].map((top) => <Line key={top} top={top} found={top === found} />)}
  </Bringer>
);

it('goes to the line found, and to the next one when she asks for it', () => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(lines(900))));
  expect(scrollTo.mock.calls).toEqual([[{ y: 804, animated: false }]]);
  act(() => tree.update(lines(2400)));
  expect(scrollTo).toHaveBeenLastCalledWith({ y: 2304, animated: false });
  act(() => tree.update(lines(40)));
  expect(scrollTo).toHaveBeenLastCalledWith({ y: 0, animated: false });
  act(() => tree.unmount());
});

it('stays at the top when nothing was looked for', () => {
  scrollTo.mockClear();
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(lines(0))));
  expect(scrollTo).not.toHaveBeenCalled();
  act(() => tree.unmount());
});
