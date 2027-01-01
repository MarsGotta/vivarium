// gdd:roots-media-1 roots-media-4 roots-media-5 roots-media-9
// The picture, cover and gallery of a root (RaizImagenes) and its picture in the lateral, on the map and on the card of a mention
// (EstadosImagenesRaiz) are drawn as their artboards draw them, in light and dark.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { marks, mentionSpace, useMark } from '../support/mentions.mjs';
import { ROOTS, openRoot, unfoldRootTypes } from '../support/roots.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork, page } from '../support/ui.mjs';

// A 3 by 2 PNG: small, and still a picture a window can load.
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAMAAAACCAYAAACddGYaAAAAFElEQVR4nGO0qYj6zwAFTDAGiAYAL2oCEWYy1KoAAAAASUVORK5CYII=', 'base64');
const NORA = `${ROOTS}/characters/nora-vance.md`;
const FOLDER = `${ROOTS}/characters/nora-vance.assets`;
const HEAD = '---\ntype: Character\ntitle: \'Nora Vance\'\nx-vivarium-picture: nora-vance.assets/retrato.png\nx-vivarium-cover: nora-vance.assets/portada.png\n';
const MEDIA = 'x-vivarium-media:\n  - file: nora-vance.assets/casa.png\n    caption: "La casa de la abuela"\n  - file: nora-vance.assets/voz.wav\n    caption: "Cómo suena cuando miente"\n  - file: nora-vance.assets/paseo.mp4\n    caption: "El paseo de noche"\n  - file: nora-vance.assets/muelle.png\n    caption: ""\n';

/** Gives Nora a picture, a cover and a gallery: their files and the header that names them. */
function withMedia(space) {
  const file = path.join(space, NORA);
  const source = readFileSync(file, 'utf8');
  mkdirSync(path.join(space, FOLDER), { recursive: true });
  for (const name of ['retrato.png', 'portada.png', 'casa.png', 'muelle.png']) writeFileSync(path.join(space, FOLDER, name), PNG);
  writeFileSync(path.join(space, FOLDER, 'voz.wav'), Buffer.alloc(64));
  writeFileSync(path.join(space, FOLDER, 'paseo.mp4'), Buffer.alloc(64));
  writeFileSync(file, source.replace(/^---\ntype: Character\ntitle: 'Nora Vance'\n/, `${HEAD}${MEDIA}`));
}

/** What the page of a root shows of its picture, cover and gallery, in the app and on the artboard alike. */
function measurePage() {
  const board = !document.querySelector('vv-root-pane');
  const find = (app, drawn) => document.querySelector(board ? drawn : app);
  const own = (element) => (element ? getComputedStyle(element) : null);
  const box = (element) => element?.getBoundingClientRect();
  const picture = find('vv-root-picture .pic-image', '[data-part="picture"]');
  const cover = find('vv-root-cover .cover', '[data-part="cover"]');
  const title = find('vv-root-gallery h3', '[data-part="gallery-title"]');
  const thumb = find('vv-root-gallery .tile[data-kind="image"] .thumb', '[data-part="thumb"]');
  const audio = find('vv-root-gallery .vv-audio', '[data-part="audio"]');
  const play = find('vv-root-gallery .vv-audio-play', '[data-part="audio-play"]');
  const time = find('vv-root-gallery .vv-audio-time', '[data-part="audio-time"]');
  const poster = find('vv-root-gallery .tile[data-kind="video"] .thumb', '[data-part="poster"]');
  const caption = find('vv-root-gallery input.caption', '[data-part="caption"]');
  const ratio = (element) => (box(element) ? (box(element).width / box(element).height).toFixed(2) : '');
  // A picture fills the column of its tile.
  const filled = (element) => (box(element) ? (box(element).width / box(element.closest('li')).width).toFixed(2) : '');
  return {
    picture: [box(picture)?.width, box(picture)?.height, own(picture)?.borderRadius].join('|'),
    cover: [box(cover)?.height, own(cover)?.borderRadius].join('|'),
    galleryTitle: [own(title)?.fontSize, own(title)?.fontWeight, own(title)?.letterSpacing, own(title)?.textTransform, own(title)?.color].join('|'),
    thumb: [ratio(thumb), filled(thumb), own(thumb)?.borderRadius].join('|'),
    poster: [ratio(poster), own(poster)?.borderRadius].join('|'),
    audio: [box(audio)?.height, own(audio)?.borderRadius, own(audio)?.backgroundColor, own(audio)?.paddingLeft].join('|'),
    audioPlay: [box(play)?.width, box(play)?.height, own(play)?.borderRadius, own(play)?.color].join('|'),
    audioTime: [own(time)?.fontSize, own(time)?.color].join('|'),
    caption: [own(caption)?.fontSize, own(caption)?.lineHeight, own(caption)?.color].join('|'),
  };
}

/** The picture where the root is listed: the lateral's thumbnail, the node on the map, the card of a mention. */
function measureStates() {
  const board = !document.querySelector('vv-root-pane') && !document.querySelector('vv-mention-overlay');
  const find = (app, drawn) => document.querySelector(board ? drawn : app);
  const own = (element) => (element ? getComputedStyle(element) : null);
  const box = (element) => element?.getBoundingClientRect();
  const thumb = (element) => (element ? [box(element).width, box(element).height, own(element).borderRadius, own(element).boxShadow].join('|') : '');
  const set = (element) => (element ? [own(element).fontSize, own(element).lineHeight, own(element).fontWeight].join(' ') : '');
  return {
    title: set(find('.mention-title', '.im-card-title')),
    row: thumb(find('nav .root-row .row-picture.pictured', '[data-part="row-picture"]')),
    node: thumb(find('.vv-node button.centre .node-picture.pictured', '[data-part="node-picture"]')),
    card: thumb(find('.mention-picture', '[data-part="card-picture"]')),
  };
}

/** The faces of the two people a relationship joins: a picture where there is one, the initials where there is not. */
function measureFaces() {
  const board = !document.querySelector('vv-root-pane');
  const own = (element) => (element ? getComputedStyle(element) : null);
  const box = (element) => element?.getBoundingClientRect();
  const face = document.querySelector(board ? '[data-part="face"]' : 'vv-root-relation-head .face.pictured');
  const initials = document.querySelector(board ? '[data-part="initials"]' : 'vv-root-relation-head .vv-ini');
  return {
    face: [box(face)?.width, box(face)?.height, own(face)?.borderRadius, own(face)?.boxShadow].join('|'),
    initials: [box(initials)?.width, box(initials)?.height, own(initials)?.borderRadius, own(initials)?.fontSize].join('|'),
  };
}

function compare(app, drawing, description, only) {
  const differences = new Differences(description);
  for (const name of only ?? Object.keys(drawing)) {
    // A drawing that measures nothing would agree with an app that shows nothing.
    differences.ok(`${name} is measured on the drawing`, /\d/.test(drawing[name]) && !drawing[name].includes('undefined'), JSON.stringify(drawing[name]));
    differences.equal(name, app[name], drawing[name]);
  }
  differences.assertNone();
}

/** Opens Nora's page in the roots of the prepared space, and runs `run` on the window. */
async function inNoraPage(appearance, run) {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  withMedia(space);
  let app;
  try {
    app = await launchApp(space, { appearance });
    const { browser } = app;
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'roots appearing in the navigator' });
    await unfoldRootTypes(browser);
    await sizeViewport(browser, 1440, 900);
    await openRoot(browser, 'Nora Vance');
    await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-root-gallery .tile .thumb')].filter((thumb) => thumb.getBoundingClientRect().height > 0).length), (loaded) => loaded >= 2, { message: 'the gallery to show' });
    return await run(browser);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`roots-media-1 roots-media-4 roots-media-5 · the page of a root with picture, cover and gallery matches the drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const board = await renderer.render(`${prefix}RaizImagenes`);
      const drawn = await board.page.evaluate(measurePage);
      assert.match(drawn.picture, /^88\|88\|50%$/);
      assert.equal(drawn.cover, '176|14px');
      await inNoraPage(appearance, async (browser) => {
        compare(await browser.execute(measurePage), drawn, 'The root page with its picture, cover and gallery');
      });
    } finally {
      await renderer.close();
    }
  });

  test(`roots-media-9 · the picture in the lateral and on the map match the drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const board = await renderer.render(`${prefix}EstadosImagenesRaiz`);
      const drawn = await board.page.evaluate(measureStates);
      await inNoraPage(appearance, async (browser) => {
        compare(await browser.execute(measureStates), drawn, 'The picture in the lateral', ['row']);
        await openView(browser, 'Mapa');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-node button.centre .node-picture img'))), Boolean, { message: 'the node with the picture' });
        compare(await browser.execute(measureStates), drawn, 'The picture on the map', ['node']);
      });
    } finally {
      await renderer.close();
    }
  });

  test(`roots-media-11 · the faces in the header of a relationship match the drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const board = await renderer.render(`${prefix}RelacionImagenes`);
      const drawn = await board.page.evaluate(measureFaces);
      await inNoraPage(appearance, async (browser) => {
        await openRoot(browser, 'Nora e Iris');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-root-relation-head .face.pictured img'))), Boolean, { message: 'the face of the first person' });
        compare(await browser.execute(measureFaces), drawn, 'The faces of a relationship');
      });
    } finally {
      await renderer.close();
    }
  });

  test(`roots-media-9 · the picture on the card of a mention matches the drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    const space = mentionSpace();
    withMedia(space);
    let app;
    try {
      const board = await renderer.render(`${prefix}EstadosImagenesRaiz`);
      const drawn = await board.page.evaluate(measureStates);
      app = await launchApp(space, { appearance });
      const { browser } = app;
      await openWork(browser);
      await sizeViewport(browser, 1440, 900);
      const { openMentionBranch } = await import('../support/mentions.mjs');
      await openMentionBranch(browser);
      await eventually(() => marks(browser), (items) => items.includes('Nora Vance'));
      await useMark(browser, 'Nora Vance', 'mouseover');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('.mention-picture img'))), Boolean, { message: 'the card with the picture' });
      compare(await browser.execute(measureStates), drawn, 'The card of a mention', ['card', 'title']);
    } finally {
      try {
        await app?.close();
      } finally {
        await renderer.close();
        removeSpace(space);
      }
    }
  });
}
