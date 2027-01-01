// A command the engine refuses, without touching the engine: the page gets the answer Tauri gives to an error. Tauri's calls
// travel through `fetch` to ipc://localhost/<command>.
export const refuseNext = (browser, command, code = 'invalid') => browser.execute((command, code) => {
  const fetching = window.fetch;
  let refused = false;
  window.fetch = async (input, init) => {
    if (refused || decodeURIComponent(String(input?.url ?? input)).split('/').pop() !== command) return fetching.call(window, input, init);
    refused = true;
    return new Response(JSON.stringify({ code, detail: 'refused by the test' }), {
      headers: { 'Content-Type': 'application/json', 'Tauri-Response': 'error' },
    });
  };
}, command, code);

/** As `refuseNext`, but every call of the command until `answerAgain`. */
export const refuseAll = (browser, command) => browser.execute((command) => {
  const fetching = window.fetch;
  window.gddRefused = command;
  window.fetch = async (input, init) => {
    if (window.gddRefused !== decodeURIComponent(String(input?.url ?? input)).split('/').pop()) return fetching.call(window, input, init);
    return new Response(JSON.stringify({ code: 'invalid', detail: 'refused by the test' }), {
      headers: { 'Content-Type': 'application/json', 'Tauri-Response': 'error' },
    });
  };
}, command);

export const answerAgain = (browser) => browser.execute(() => { window.gddRefused = null; });
