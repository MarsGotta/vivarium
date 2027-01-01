import { launchApp } from './app.mjs';
import { makeChatSpace } from './chat.mjs';
import { fakeClaude, waitForText } from './claude-review.mjs';
import { openComments } from './review-comments.mjs';
import { removeSpace } from './space.mjs';
import { eventually, page } from './ui.mjs';

export const DRAFT = 'Iris dejó el farol.';
export const SECOND = 'El farol seguía encendido.';

export async function withDrafts(run, { appearance, review = 'draft-first', prepare, env } = {}) {
  const space = makeChatSpace();
  const fake = fakeClaude({ review });
  let app;
  try {
    prepare?.(space);
    app = await launchApp(space, { appearance, env: { ...fake.env, ...env } });
    await openComments(app.browser);
    await run(app.browser, space, fake);
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

export async function openDraftRequest(browser) {
  await eventually(async () => {
    const state = await browser.execute(() => {
      if (document.querySelector('ki-dialog[open][heading="Borrador"]')) return 'open';
      const button = [...document.querySelectorAll('vv-cycle-actions ki-button')]
        .find((button) => button.textContent.trim() === 'Borrador');
      return button?.shadowRoot?.querySelector('button')?.disabled === false ? 'ready' : 'waiting';
    });
    if (state === 'ready') await page(browser, 'click', 'Borrador', 'titleBar');
    return state;
  }, (state) => state === 'open', { message: 'the draft request dialog opens from the toolbar' });
}

export async function requestDraft(browser) {
  await openDraftRequest(browser);
  await page(browser, 'click', 'Pedir borrador', 'dialog');
  await waitForText(browser, DRAFT, 'editor');
}
