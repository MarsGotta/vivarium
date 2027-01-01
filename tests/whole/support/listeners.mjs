// Who is listening in the page to what the engine tells: each time it begins to listen, less each time it stops, counted by
// event from the moment this is called. Tauri's calls travel through `fetch` to ipc://localhost/<command>.
export async function countListeners(browser) {
  await browser.execute(() => {
    const fetching = window.fetch;
    const changes = { 'plugin:event|listen': 1, 'plugin:event|unlisten': -1 };
    window.gddListeners = {};
    window.fetch = async (input, init) => {
      const change = changes[decodeURIComponent(String(input?.url ?? input).split('/').pop())];
      const answer = await fetching.call(window, input, init);
      if (change) {
        const { event } = JSON.parse(init.body);
        window.gddListeners[event] = (window.gddListeners[event] ?? 0) + change;
      }
      return answer;
    };
  });
}

/** How many more listen now to an event than when the count began. */
export const listening = (browser, event) => browser.execute((name) => window.gddListeners[name] ?? 0, event);
