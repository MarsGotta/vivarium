import { bootstrapApplication } from '@angular/platform-browser';
import './kimen';
import './state/writing/words';
import { client } from './engine/client';
import { appConfig } from './app/app.config';
import { es } from './copy/es';
import { unexpected } from './engine/trouble';
import { dropSplash } from './shared/splash';

// The Settings window is the app's own page, told which screen to show by its address. Each window loads only its own screen.
const settings = new URLSearchParams(window.location.search).has('settings');
// The picture of the start is the main window's: the Settings window never shows it.
if (settings) dropSplash(document);
const splashWord = document.querySelector('#vv-splash p');
if (splashWord) splashWord.textContent = es.starting;

const screen = settings ? import('./features/settings').then((module) => module.Settings) : import('./app/app').then((module) => module.App);
void screen.then((root) => bootstrapApplication(root, appConfig)).catch((error: unknown) => {
  client.noteTrouble(unexpected('error', error));
  console.error(error);
});

// In full screen macOS hides the window's three buttons, so the room the title bars leave for them goes too.
void client
  .onFullScreen((full) => document.documentElement.classList.toggle('vv-full-screen', full))
  .catch((error: unknown) => client.noteTrouble(unexpected('promise', error)));

// What the page does not take, it refuses, so that the window never leaves the app to show a dropped link or a followed one.
// Files dragged from Finder reach the text and the roots as the page's own drop events (the window does not take them for the app), so
// they are never cancelled early. A drag that is not files, such as a link or a picked-up address, is taken only by editable text,
// which keeps its own way of dropping; anywhere else the page says «no» to it, and the drop never happens.
const ALLOWS_ITS_OWN_DROP = '[contenteditable="true"], textarea, input';
const inEditableText = (event: Event): boolean => event.target instanceof Element && event.target.closest(ALLOWS_ITS_OWN_DROP) !== null;
const dragsFiles = (event: Event): boolean => (event as DragEvent).dataTransfer?.types.includes('Files') ?? false;
window.addEventListener('dragover', (event) => {
  if (dragsFiles(event)) {
    event.preventDefault();
  } else if (!event.defaultPrevented && !inEditableText(event)) {
    event.preventDefault();
    if ((event as DragEvent).dataTransfer) (event as DragEvent).dataTransfer!.dropEffect = 'none';
  }
});
window.addEventListener('drop', (event) => {
  if (dragsFiles(event) || !inEditableText(event)) event.preventDefault();
});

// A link of the author's text, followed in a part that is not editable, goes nowhere: the app has no browser, and the window must
// not turn into one. Links that stay on the page (`#…`) are the app's own and keep their handlers.
document.addEventListener(
  'click',
  (event) => {
    const link = event.target instanceof Element ? event.target.closest('a[href]') : null;
    if (link && !(link.getAttribute('href') ?? '').startsWith('#')) event.preventDefault();
  },
  true,
);
