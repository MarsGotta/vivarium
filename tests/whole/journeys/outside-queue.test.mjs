// resume-minors (editor part): what the watcher reports while the editor is busy opening a branch is kept for the branch that
// is about to be shown, so an outside edit between the engine's read and the editor's load is looked at, not missed.
// The queue is plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { OutsideQueue } from '../../../ui/src/rules/writing/outside-queue.ts';

test('resume-minors · a change to a branch that is not the open one is kept while the editor is busy, and given back once', () => {
  const queue = new OutsideQueue();
  queue.hold({ workId: 'w', branchId: 'part-2', modifiedAt: 10 });
  assert.deepEqual(queue.take(), [{ workId: 'w', branchId: 'part-2', modifiedAt: 10 }]);
  assert.deepEqual(queue.take(), []);
});

test('resume-minors · the latest change of a branch replaces its earlier one, and two branches keep one each', () => {
  const queue = new OutsideQueue();
  queue.hold({ workId: 'w', branchId: 'a', modifiedAt: 1 });
  queue.hold({ workId: 'w', branchId: 'b', modifiedAt: 2 });
  queue.hold({ workId: 'w', branchId: 'a', modifiedAt: 3 });
  queue.hold({ workId: 'other', branchId: 'a', modifiedAt: 4 });
  assert.deepEqual(
    queue.take().map((change) => [change.workId, change.branchId, change.modifiedAt]),
    [['w', 'a', 3], ['w', 'b', 2], ['other', 'a', 4]],
  );
});
