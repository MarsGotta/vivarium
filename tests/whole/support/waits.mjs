// Waits of a chosen length, without replacing the engine: the call goes out as always, and only its answer is held back
// in the page. Tauri's calls travel through `fetch` to ipc://localhost/<command>.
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
      if (wait) await new Promise((resolve) => setTimeout(resolve, wait));
      return answer;
    };
  }, command, ms);
}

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
