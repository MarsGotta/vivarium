// What a test draws is taken down when the test ends. A tree left mounted goes on rendering after its file is over,
// and the error it throws then falls on whichever file runs next.
const renderer = require('react-test-renderer');

const mounted = new Set();
const create = renderer.create;

renderer.create = (...args) => {
  const tree = create(...args);
  mounted.add(tree);
  return tree;
};

afterEach(() => {
  const trees = [...mounted];
  mounted.clear();
  renderer.act(() => {
    for (const tree of trees) tree.unmount();
  });
});
