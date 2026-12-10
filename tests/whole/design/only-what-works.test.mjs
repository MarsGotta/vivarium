// gdd:writing-18 — Until a change brings a feature, the controls drawn for it are not shown; each
// region keeps its drawn size, and each branch is labelled with its kit label and number as drawn.
// Corrected in the checks of norm-check: that change shows "Comprobar" in the title bar (norm-9), so it is no
// longer listed among what is not shown, and may follow the crumb.
// Corrected for versions, citing versions-3 ("the panel shows the tab "Versiones""): in a space that keeps
// versions the panel shows that tab beside the chat's, so it is no longer listed among what is not shown. Corrected again for mark-published: that
// change shows "Marcar como publicada" as well, so it too may follow the crumb.
//
// The drawing is design/canvas/SinIA.dc.html, rendered in WebKit at 1440×900 for the regions' sizes and
// the place of the window controls. The copy below is the scenario's, which is the drawing's.
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkOnlyWhatWorks, drawnMeasures, openPart2 } from '../support/design-page.mjs';

const EXPECTED = {
  work: 'Tidewater',
  titleBar: 'Tidewater / Episodio 3 · Capítulo 5 · Parte (II)',
  // Corrected for norm-check, citing its norm-9 ("the title bar's "Comprobar" match the design canvas"): "Comprobar" is
  // shown once that change ships, so it may follow the crumb; norm-9's own check requires it and measures it.
  // Publish-3 and publish-12 add the mark action while the part is a draft.
  titleBarMay: ['Comprobar', 'Marcar como publicada'],
  // Copy-1 opens the publishing menu through the button drawn in BarraTitulo.dc.html.
  titleBarRequired: ['Más acciones del ciclo'],
  navigator: ['Ramas', 'Episodios, capítulos y partes', 'Qué es una rama', 'Añadir rama'],
  rows: ['Episodio 3', 'Capítulo 5', 'Parte (I) + publicada', 'Parte (II) + borrador'],
  title: 'Parte (II)',
  badge: 'Borrador',
  // The chat's tab and its empty state are the scenario's; the tab "Versiones" is shown beside them since
  // versions-3, in the space this check opens, which keeps versions.
  panel: ['Chat', 'Versiones', 'El chat necesita una IA', 'Conecta Claude o Codex para idear, revisar y pedir borradores. Todo lo demás funciona igual.'],
  statusBar: ['Guardado', 'Sin IA conectada'],
  notShown: [
    'Mapa', 'Métricas', 'Revisar', 'Semilla', 'Tono', 'Escaleta', 'Dónde estamos', 'Raíces', 'Tu voz', 'Guía de práctica', 'Ajustes', 'Comentarios', 'Conectar una IA', 'Dictar',
  ],
  // The selection toolbar as drawn in SinIA: it must not come up when the author selects a word.
  select: { block: 2, word: 'quedo' },
  selectionToolbar: 'Acciones sobre la selección',
  selectionControls: ['Negrita', 'Cursiva', 'Comentar', 'Preguntar a la IA', 'Esto es'],
};

test('writing-18 · with part 2 open and no AI, only what works is shown, with the drawn copy and each region at its drawn size', async () => {
  const renderer = await artboardRenderer();
  let drawn;
  try {
    drawn = (await drawnMeasures(renderer, 'SinIA')).measure;
  } finally {
    await renderer.close();
  }
  const opened = await openPart2('Light');
  try {
    await checkOnlyWhatWorks(opened.screen, drawn, EXPECTED, { what: 'part 2 does not show exactly what works, as drawn' });
  } finally {
    await opened.close();
  }
});
