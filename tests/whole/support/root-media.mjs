// What the author does with a root's pictures, in the window: files dropped on a place, a file chosen with a picker, and what
// each tile of the gallery shows. A dropped file reaches the window as a File in a DataTransfer; no real file dialog is opened.
import { eventually } from './ui.mjs';

/** A file for the window to receive: its name, its type and its bytes. */
export function fileOf(name, type, bytes) {
  return { name, type, base64: Buffer.from(bytes).toString('base64') };
}

const MAKE = `
  const make = (files) => {
    const transfer = new DataTransfer();
    for (const file of files) {
      const bytes = Uint8Array.from(atob(file.base64), (c) => c.charCodeAt(0));
      transfer.items.add(new File([bytes], file.name, { type: file.type }));
    }
    return transfer;
  };
`;

/** Drops files on the first element the selector finds, as the author drops them from Finder: an over, then the drop. */
export function dropFiles(browser, selector, files, { nth = 0 } = {}) {
  return browser.execute(
    new Function('selector', 'files', 'nth', `${MAKE}
      const target = document.querySelectorAll(selector)[nth];
      if (!target) throw new Error('nothing to drop on: ' + selector);
      const transfer = make(files);
      for (const type of ['dragenter', 'dragover', 'drop']) {
        target.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer }));
      }`),
    selector,
    files,
    nth,
  );
}

/** Chooses files in a hidden file picker, as the author does after pressing its button. */
export function chooseFiles(browser, selector, files, { nth = 0 } = {}) {
  return browser.execute(
    new Function('selector', 'files', 'nth', `${MAKE}
      const input = document.querySelectorAll(selector)[nth];
      if (!input) throw new Error('no picker: ' + selector);
      input.files = make(files).files;
      input.dispatchEvent(new Event('change', { bubbles: true }));`),
    selector,
    files,
    nth,
  );
}

/** Presses the button or menu item with these words, anywhere in the page (shadow roots included). */
export function pressWords(browser, words, { within = 'body' } = {}) {
  return eventually(
    () =>
      browser.execute(
        (words, within) => {
          const roots = [document.querySelector(within)];
          const found = [];
          const walk = (node) => {
            for (const element of node.querySelectorAll('*')) {
              if (element.shadowRoot) walk(element.shadowRoot);
              const label = (element.getAttribute('aria-label') ?? element.textContent ?? '').trim();
              if (label === words && /^(BUTTON|KI-BUTTON|KI-MENU-ITEM|KI-ICON-BUTTON|A)$/.test(element.tagName)) found.push(element);
            }
          };
          roots.forEach(walk);
          const target = found.find((element) => element.getBoundingClientRect().width > 0);
          if (!target) return false;
          target.click();
          return true;
        },
        words,
        within,
      ),
    Boolean,
    { message: `«${words}» to be there to press` },
  );
}

/** What the gallery shows now: each tile's kind, file and caption, in order. */
export function tiles(browser) {
  return browser.execute(() =>
    [...document.querySelectorAll('vv-root-gallery .tile')].map((tile) => ({
      kind: tile.dataset.kind,
      file: tile.dataset.file,
      caption: tile.querySelector('input.caption')?.value ?? '',
      loaded: Boolean(tile.querySelector('img')?.naturalWidth),
    })),
  );
}

/** Drags the gallery tile at `from` onto the left or right half of the tile at `over`, as the author does with the pointer. */
export function dragTile(browser, from, over, { after = false } = {}) {
  return browser.execute(
    (from, over, after) => {
      const all = [...document.querySelectorAll('vv-root-gallery .tile')];
      const transfer = new DataTransfer();
      const box = all[over].getBoundingClientRect();
      const x = after ? box.right - 4 : box.left + 4;
      const fire = (element, type, extra = {}) =>
        element.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: x, clientY: box.top + 10, ...extra }));
      fire(all[from], 'dragstart');
      fire(all[over], 'dragover');
      fire(all[over], 'drop');
      fire(all[from], 'dragend');
    },
    from,
    over,
    after,
  );
}

/** Writes a caption under a tile, as the author does: types it and leaves the field. */
export function captionTile(browser, at, text) {
  return browser.execute(
    (at, text) => {
      const field = document.querySelectorAll('vv-root-gallery .tile')[at].querySelector('input.caption');
      field.focus();
      field.value = text;
      field.dispatchEvent(new Event('input', { bubbles: true }));
      field.blur();
    },
    at,
    text,
  );
}

/** The words of the open dialog, in one line. */
export function dialogWords(browser) {
  return browser.execute(() => {
    const open = [...document.querySelectorAll('ki-dialog[open]')].pop();
    return `${open?.heading ?? open?.getAttribute('heading') ?? ''} ${open?.textContent ?? ''}`.replace(/\s+/g, ' ').trim();
  });
}

/** Like `inRoots`, with something done to the prepared space before the app opens it. */
export async function inRootsPrepared(prepare, run) {
  const { launchApp } = await import('./app.mjs');
  const { ROOTS, unfoldRootTypes } = await import('./roots.mjs');
  const { makeSpace, removeSpace, git } = await import('./space.mjs');
  const { openWork, page } = await import('./ui.mjs');
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  prepare(space);
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Prepare');
  let app;
  try {
    app = await launchApp(space);
    const { browser } = app;
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'roots in the navigator' });
    await unfoldRootTypes(browser);
    return await run(browser, space);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}
