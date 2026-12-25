// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): the check is what that panel does at once.
// Round 6, backlog row copy-check-log-notice: a norm check whose decision-log entry cannot be written still shows its slips,
// and the check panel says it was not noted, the way a copy says so (copy-7). A log that can be written says nothing.
// (The look of the line is judged by tests/whole/design/minor-states.test.mjs.)
import assert from 'node:assert/strict';
import { chmodSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { assertSameBytes } from '../support/bytes.mjs';
import { makeNormSpace, openPart2, panelWords, pressReview, waitForSlips } from '../support/norm.mjs';
import { bytes, removeSpace } from '../support/space.mjs';

const LOG = 'tidewater/.vivarium/decisions.jsonl';
const EARLIER = '{"kind":"review","date":"2026-12-08","decision":"accepted"}\n';
const UNRECORDED = 'La revisión se ve aquí, pero no se ha podido anotar en el registro';

async function session({ writable }, body) {
  const space = makeNormSpace();
  mkdirSync(path.join(space, 'tidewater/.vivarium'), { recursive: true });
  const log = path.join(space, LOG);
  writeFileSync(log, EARLIER);
  if (!writable) chmodSync(log, 0o444);
  const app = await launchApp(space, {});
  try {
    await body({ browser: app.browser, space, log });
  } finally {
    await app.close();
    removeSpace(space);
  }
}

test('a check the decision log cannot take shows its slips, says it was not noted and leaves the log as it was', async () => {
  await session({ writable: false }, async ({ browser, space }) => {
    await openPart2(browser);
    await pressReview(browser);
    const words = await waitForSlips(browser, 3);
    assert.ok(words.includes(UNRECORDED), `the panel should say the check was not noted: ${JSON.stringify(words)}`);
    assertSameBytes(bytes(space, LOG), Buffer.from(EARLIER), 'the read-only log is byte-identical');
  });
});

test('a check the decision log takes says nothing about the log', async () => {
  await session({ writable: true }, async ({ browser }) => {
    await openPart2(browser);
    await pressReview(browser);
    await waitForSlips(browser, 3);
    assert.ok(!(await panelWords(browser)).includes(UNRECORDED), 'a recorded check says nothing of the log');
  });
});
