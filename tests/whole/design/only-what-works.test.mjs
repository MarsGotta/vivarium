// gdd:writing-18 — Until a change brings a feature, the controls drawn for it are not shown; each
// region keeps its drawn size, and each branch is labelled with its kit label and number as drawn.
// Corrected in the checks of norm-check: that change shows "Comprobar" in the title bar (norm-9), so it is no
// longer listed among what is not shown, and may follow the crumb.
// Corrected for versions, citing versions-3 ("the panel shows the tab "Versiones""): in a space that keeps
// versions the panel shows that tab beside the chat's, so it is no longer listed among what is not shown. Corrected again for mark-published: that
// change shows "Marcar como publicada" as well, so it too may follow the crumb.
// Review-8 and drafts-6 add the disabled Review and Draft actions to the title bar.
// Corrected for dictation (dictate-2, dictate-6: "the dictation button" and "the bottom bar's button ... match the artboards"):
// the status bar shows "Dictar" with its shortcut, so it is no longer listed among what is not shown.
// Comments-4 and comments-8 add the Comments tab and the selection toolbar's Comment action.
// Metrics-6 adds the working Metrics action and project health status.
// Corrected for the owner's decision of 2026-12-11 (a «Cronología» view beside Mapa and Métricas), citing timeline-2: the title bar shows
// the working «Cronología» action, so it may follow the crumb.
// Corrected for canon-8 (the owner's decision of 2026-12-12: a queryable canon): the title bar shows the working «Canon» action beside Mapa and Cronología.
// Corrected for the owner's decision of 2026-12-11 (every feature the canvas draws belongs to the first version): the navigator's
// foot shows "Guía de práctica" (practice-guide-1), so it is no longer listed among what is not shown.
// Corrected for author-voice, citing voice-1 ("the author selects a paragraph and chooses Mark as \"this is it\""): the
// selection toolbar now offers "Esto es", so it is no longer listed among the controls that are not shown.
//
// Corrected for calendar-1 (the plan of 2026-12-12 brings a «Calendario» view beside Cronología): the title bar shows the working «Calendario»
// action, so it may follow the crumb.
//
// Corrected for the board of 24 December (PropBarra, PropEstados): Revisar replaces Comprobar in the bar and in the panel's words.
//
// The drawing is design/canvas/SinIA.dc.html, rendered in WebKit at 1440×900 for the regions' sizes and
// the place of the window controls. The copy below is the scenario's, which is the drawing's.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkOnlyWhatWorks, drawnMeasures, openPart2 } from '../support/design-page.mjs';

const EXPECTED = {
  work: 'Tidewater',
  titleBar: 'Tidewater / Episodio 3 / Capítulo 5 / Parte (II)',
  // Corrected for norm-check, citing its norm-9 ("the title bar's "Comprobar" match the design canvas"): "Comprobar" is
  // shown once that change ships, so it may follow the crumb; norm-9's own check requires it and measures it.
  // Publish-3 and publish-12 add the mark action while the part is a draft.
  // Maps-6 and metrics-6 bring both work views from BarraTitulo.dc.html.
  // PropBarra (24 December): the views of the tree, then one «Revisar» where the bar had «Revisar» and «Comprobar».
  titleBarMay: ['Mapa', 'Métricas', 'Revisar', 'Borrador', 'Marcar como publicada'],
  // Copy-1 opens the publishing menu through the button drawn in BarraTitulo.dc.html.
  // Corrected for docs-6: the title bar draws the buttons that hide and show the navigator and the panel, and they work.
  titleBarRequired: ['Revisar', 'Borrador', 'Más acciones del ciclo', 'Mostrar u ocultar el lateral (⌃⌘S)', 'Ocultar el panel (⌥⌘0)'],
  // roots-1 makes the Roots tab an available navigator control.
  navigator: ['Ramas', 'Raíces', 'Cuaderno', 'Episodios y partes', 'Qué es una rama', 'Añadir rama'],
  rows: ['Episodio 3', 'Capítulo 5', 'Parte (I) + publicada', 'Parte (II) + borrador'],
  title: 'Parte (II)',
  badge: 'Borrador',
  // The workspace audit (item 8) brings SinIA's "Conectar una IA" under the text, as the drawing has it.
  panel: ['Chat', 'Comentarios', 'Escribes sin IA', 'El editor, las raíces, el mapa y el repaso sin IA de Revisar funcionan igual. Para idear y revisar, conecta Claude o Codex.', 'Conectar'],
  // Corrected for the 13 December Salud (REVISION2 S14; writing-18 says the screen shows no project health): Tidewater never had
  // documents, so nothing asks to be put right and the status bar shows no «Salud: revisar».
  statusBar: ['Guardado', 'Sin IA'],
  notShown: [
    // Corrected for docs-1 and docs-5: the navigator lists the work's documents that exist (this work has none), and its foot
    // offers "Tu voz" and "Ajustes", so those two are shown; "Guía de práctica" has no screen yet.
    'Semilla', 'Tono', 'Escaleta', 'Dónde estamos',
  ],
  // Comments-4 brings the selection toolbar with one working action.
  select: { block: 2, word: 'quedo' },
  selectionToolbar: 'Acciones sobre la selección',
  selectionAction: 'Comentar',
  // Items 6 and 7 of the workspace audit: the bar draws bold and italic, and keeps the question to the AI, unavailable, with its hint.
  selectionRequired: ['Negrita', 'Cursiva', 'Preguntar a la IA'],
  selectionHint: 'Preguntar a la IA necesita una IA conectada · Ajustes › Conexiones',
  selectionDisabled: 'Preguntar a la IA',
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
    assert.deepEqual(await opened.screen.ui('find', 'Salud: revisar', 'statusBar'), [], 'a clean tree shows no project health');
  } finally {
    await opened.close();
  }
});
