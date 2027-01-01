// Waits of a chosen length, without replacing the engine: the call goes out as always, and only its answer is held back
// in the page. Tauri's calls travel through `fetch` to ipc://localhost/<command>.
import { eventually } from './ui.mjs';

export async function slow(browser, command, ms) {
  await browser.execute((command, ms) => {
    window.gddSlow ??= new Map();
    window.gddSlow.set(command, ms);
    if (window.gddFetch) return;
    window.gddFetch = window.fetch;
    window.fetch = async (input, init) => {
      const url = String(input?.url ?? input);
      const wait = url.startsWith('ipc:') || url.includes('ipc.localhost') ? window.gddSlow.get(decodeURIComponent(url.split('/').pop())) : undefined;
      const answer = await window.gddFetch.call(window, input, init);
      if (!wait) return answer;
      window.gddHeld = (window.gddHeld ?? 0) + 1;
      await new Promise((resolve) => { (window.gddAnswers ??= []).push(resolve); setTimeout(resolve, wait); });
      window.gddHeld -= 1;
      return answer;
    };
  }, command, ms);
}

/** How many answers `slow` is holding back now. */
export const answersHeld = (browser) => browser.execute(() => window.gddHeld ?? 0);

/** Gives the page at once the answers `slow` is holding back. */
export const answerNow = (browser) => browser.execute(() => window.gddAnswers?.splice(0).forEach((resolve) => resolve()));

/**
 * Writes down every change of what `read` tells, from now on: a wait is over long before the test could ask for it.
 * `read` runs in the page, once per frame.
 */
export async function watch(browser, read) {
  await browser.execute(`
    const read = ${read.toString()};
    window.gddSeen = [];
    const began = performance.now();
    let last = null;
    const look = () => {
      const now = JSON.stringify(read());
      if (now !== last) window.gddSeen.push({ at: Math.round(performance.now() - began), saw: JSON.parse(now) });
      last = now;
      window.gddLook = requestAnimationFrame(look);
    };
    cancelAnimationFrame(window.gddLook);
    look();
  `);
}

export const seen = (browser) => browser.execute(() => window.gddSeen);

/**
 * How long what `read` tells was on screen, in ms of the page's own clock, from the change that brought it to the one that
 * took it (`watch` it first): a limit asked of that holds however busy the Mac is, where a wait only gives up on a hang.
 */
export async function stayed(browser) {
  const span = (steps) => {
    const from = steps.findIndex(({ saw }) => saw);
    const to = from < 0 ? -1 : steps.findIndex(({ saw }, step) => step > from && !saw);
    return to < 0 ? null : steps[to].at - steps[from].at;
  };
  return span(await eventually(() => seen(browser), (steps) => span(steps) !== null, { message: 'what came, gone again' }));
}

/**
 * What the engine tells the page by itself under `event` is heard `ms` later: it travels by another road than the answers, and either
 * can come first. Tauri keeps who listens to each event in an object of the page.
 */
export async function late(browser, event, ms) {
  await browser.execute((event, ms) => {
    const tauri = window.__TAURI_INTERNALS__;
    const all = Object.getOwnPropertyNames(window).filter((name) => name.startsWith('_')).map((name) => window[name]?.[event]).find(Boolean);
    const listeners = Object.getOwnPropertyNames(all ?? {}).map((id) => all[id]);
    if (!listeners.length) throw new Error(`nobody listens to ${event}`);
    for (const listener of listeners) {
      const { handlerId } = listener;
      listener.handlerId = tauri.transformCallback((told) => {
        const heard = new Promise((resolve) => { (window.gddUntold ??= []).push(resolve); setTimeout(resolve, ms); });
        void heard.then(() => tauri.runCallback(handlerId, told));
      });
    }
  }, event, ms);
}

/** How many times `late` has kept the page from hearing something since `tellNow` last ran. */
export const untold = (browser) => browser.execute(() => window.gddUntold?.length ?? 0);

/** Lets the page hear at once what `late` is keeping from it, in the order it came. */
export const tellNow = (browser) => browser.execute(() => window.gddUntold?.splice(0).forEach((resolve) => resolve()));
