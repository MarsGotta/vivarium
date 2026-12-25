// gdd:publish-12 — The publish dialog looks as Publicar.dc.html (and its Oscuro twin) draws it over the editor, with this part's own
// reading time and open comments, and close-24's line about the cycle close.
import { launchApp } from '../support/app.mjs';
import { commentsOf, makePublishSpace, openDialogFromTitleBar, openPart2, publishEnv } from '../support/publish.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';

const inPart = async (appearance, work) => {
  const space = makePublishSpace({ comments: commentsOf(2) });
  const app = await launchApp(space, { appearance, env: publishEnv() });
  try {
    await openPart2(app.browser);
    await work({ app, browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
};

boards('publish-12 · the publish dialog', inPart, [
  {
    go: ({ browser }) => openDialogFromTitleBar(browser), board: 'Publicar', within: 'ki-dialog', drawnWithin: '[role="dialog"]', least: 7,
    must: ['¿Marcar la parte (II) como publicada?', 'Unos 2 minutos de lectura', 'Cancelar', 'Marcar como publicada'],
  },
]);
