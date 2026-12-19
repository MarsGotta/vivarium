// Round 8, editor zone: what is typed while the app is writing the open part must never be lost or doubled.
//
// copy-races (editor part): typing in the same moment as "Arreglar los 3" starts. The key reaches the editor while the
// engine is still writing the fix; the author's words are in the file exactly once after the pause that saves, and
// no question about an outside change is asked.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { COPY, blocksOf, makeNormSpace, openPart2, pressComprobar, waitForLine } from '../support/norm.mjs';
import { PART_2 } from '../support/paths.mjs';
import { bytes, removeSpace } from '../support/space.mjs';
import { pageHelpers } from '../support/ui.mjs';

async function session(body) {
  const space = makeNormSpace({});
  const app = await launchApp(space, { env: {} });
  try {
    await body({ space, browser: app.browser });
  } finally {
    await app.close();
    removeSpace(space);
  }
}

const count = (buffer, needle) => buffer.toString('utf8').split(needle).length - 1;

test('copy-races · a key typed while "Arreglar los 3" is being written stays in the text once, and the next save does not ask about an outside change', async () => {
  await session(async ({ space, browser }) => {
    await openPart2(browser);
    await sleep(2500);
    await pressComprobar(browser);
    await waitForLine(browser, COPY.three);
    const typed = ' ZQX';
    // One page turn: press the fix, then type at the end of the last paragraph before the engine has answered.
    await browser.execute(
      `const H = (${pageHelpers.toString()})(); H.click(${JSON.stringify(COPY.fix3)}, null);` +
        " H.caret(-1, 'end'); return H.insert(arguments[0]);",
      typed,
    );
    await sleep(4500); // the pause that saves, and a moment more for a question to appear
    const blocks = await blocksOf(browser);
    assert.equal(blocks.filter((b) => b.text.endsWith(typed)).length, 1, 'the typed words are in the last paragraph once');
    assert.equal(count(bytes(space, PART_2), typed), 1, 'the typed words are in the file once');
    assert.equal(await browser.execute("return document.querySelector('vv-conflict-dialog') !== null"), false, 'a question about an outside change is on screen');
  });
});
