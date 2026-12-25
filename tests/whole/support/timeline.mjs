// The prepared space of the story's timeline: Tidewater with four events (three the words place, one they do not),
// two threads and two chapters that tell them out of order. Part ids are the files of the parts.
import { launchApp } from './app.mjs';
import { makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, openView } from './ui.mjs';

export const EPISODE = 'tidewater/branches/ep3-harvest-festival';
export const PARTS = [
  'branches/ep3-harvest-festival/ch-04-faro/part-1.md',
  'branches/ep3-harvest-festival/ch-04-faro/part-2.md',
  'branches/ep3-harvest-festival/ch-05-iris/part-1.md',
  'branches/ep3-harvest-festival/ch-05-iris/part-2.md',
  'branches/ep3-harvest-festival/ch-05-iris/part-3.md',
];
export const EVENTS = ['El naufragio', 'La tormenta', 'La verbena', 'La disputa'];
export const DISPUTA = 'tidewater/roots/events/disputa.md';

export function timelineSpace() {
  return makeSpace({ additions: [['story-timeline/tidewater', 'tidewater']] });
}

export async function inTimeline(run, options) {
  const space = timelineSpace();
  let app;
  try {
    app = await launchApp(space, options);
    await openWork(app.browser);
    return await run(app.browser, space);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

export async function openTimeline(browser) {
  await openView(browser, 'Cronología');
  await eventually(() => eventNames(browser), (names) => names.length > 0, { message: 'the timeline events' });
}

export function eventNames(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-event .name')].map((name) => name.textContent.trim()));
}

export function partIds(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-part')].map((part) => part.dataset.part));
}

/** For each event name, the parts (as indices into the telling's order) the lines from it go to. */
export function toldIn(browser) {
  return browser.execute(() => {
    const parts = [...document.querySelectorAll('vv-timeline .vv-part')].map((part) => part.dataset.part);
    const names = new Map([...document.querySelectorAll('vv-timeline .vv-event')].map((event) => [event.dataset.event, event.querySelector('.name').textContent.trim()]));
    const told = {};
    for (const path of document.querySelectorAll('vv-timeline svg path.told')) {
      (told[names.get(path.dataset.event)] ??= []).push(parts.indexOf(path.dataset.part));
    }
    return told;
  });
}

export function threads(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-timeline svg g.thread')].map((thread) => {
    const line = thread.querySelector('line');
    const label = document.querySelector(`vv-timeline .vv-thread[data-thread="${CSS.escape(thread.dataset.thread)}"] button`);
    return {
      state: [...thread.classList].find((name) => name !== 'thread'),
      label: label.textContent.trim().replace(/\s+/g, ' '),
      from: Number(line.getAttribute('x1')),
      to: Number(line.getAttribute('x2')),
      closing: thread.querySelector('circle.end').getAttribute('visibility') === 'visible',
    };
  }));
}

export function partXs(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-part')].map((part) => parseFloat(part.style.left)));
}

/** Presses Alt and an arrow on the event's own button, as the keyboard does. */
export function pressOnEvent(browser, name, key, altKey = true) {
  return browser.execute((name, key, altKey) => {
    const event = [...document.querySelectorAll('vv-timeline .vv-event')].find((item) => item.querySelector('.name').textContent.trim() === name);
    const button = event.querySelector('button');
    button.focus();
    button.dispatchEvent(new KeyboardEvent('keydown', { key, altKey, bubbles: true, cancelable: true }));
  }, name, key, altKey);
}

/** Drags an event's button by `dx` pixels with pointer events, the way a pointer would. */
export function dragEvent(browser, name, dx) {
  return browser.execute((name, dx) => {
    const event = [...document.querySelectorAll('vv-timeline .vv-event')].find((item) => item.querySelector('.name').textContent.trim() === name);
    const button = event.querySelector('button');
    const box = button.getBoundingClientRect();
    const x = box.left + box.width / 2;
    const init = (clientX) => ({ pointerId: 7, button: 0, clientX, clientY: box.top + 5, bubbles: true, cancelable: true });
    button.dispatchEvent(new PointerEvent('pointerdown', init(x)));
    button.dispatchEvent(new PointerEvent('pointermove', init(x + dx / 2)));
    button.dispatchEvent(new PointerEvent('pointermove', init(x + dx)));
    button.dispatchEvent(new PointerEvent('pointerup', init(x + dx)));
  }, name, dx);
}

export function pick(browser, name) {
  return browser.execute((name) => {
    const event = [...document.querySelectorAll('vv-timeline .vv-event')].find((item) => item.querySelector('.name').textContent.trim() === name);
    event.querySelector('button').click();
  }, name);
}

export function detail(browser) {
  return browser.execute(() => {
    const card = document.querySelector('vv-timeline vv-side.detail aside');
    return card && {
      text: card.innerText.replace(/\s+/g, ' ').trim(),
      buttons: [...card.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
    };
  });
}

export function pressInCard(browser, label) {
  return browser.execute((label) => {
    const button = [...document.querySelectorAll('vv-timeline vv-side.detail ki-button')].find((item) => item.textContent.trim().startsWith(label));
    button.shadowRoot.querySelector('button').click();
  }, label);
}

/** Opens the chapter picker and presses the row called `chapter`. */
export async function chooseChapter(browser, chapter) {
  const picker = () => browser.execute(() => Boolean(document.querySelector('vv-timeline vv-map-picker button')));
  if (!await picker()) {
    await browser.execute(() => document.querySelectorAll('vv-timeline-bar ki-button')[1].shadowRoot.querySelector('button').click());
  }
  await eventually(picker, Boolean, { message: 'the chapter picker' });
  await browser.execute(() => document.querySelector('vv-timeline vv-map-picker button').click());
  await eventually(() => browser.execute((chapter) => {
    const menu = document.querySelector('vv-timeline vv-map-picker ki-menu');
    if (!menu?.open) return false;
    const row = [...menu.querySelectorAll('ki-menu-item')].find((item) => item.textContent.trim() === chapter);
    row?.shadowRoot.querySelector('[part~=item]').click();
    return Boolean(row);
  }, chapter), Boolean, { message: `the picker row ${chapter}` });
  // The chapter shown is read where PropCronologia shows it, in the bar's chip (the trail stays «Raíces / Cronología»).
  await eventually(() => browser.execute(() => document.querySelector('vv-timeline vv-map-picker button')?.textContent.trim() ?? ''), (shown) => shown.includes(chapter), { message: `the ${chapter} timeline` });
}
