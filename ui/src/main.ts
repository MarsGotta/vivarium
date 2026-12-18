import { bootstrapApplication } from '@angular/platform-browser';
import './kimen';
import { App } from './app/app';
import { appConfig } from './app/app.config';
import { Settings } from './features/settings';

// The Settings window is the app's own page, told which screen to show by its address.
const root = new URLSearchParams(window.location.search).has('settings') ? Settings : App;

void bootstrapApplication(root, appConfig).catch((error: unknown) => console.error(error));

// Files dragged from Finder reach the text as the page's own drop events (the window does not take them for the app). One dropped
// anywhere else must not make the window leave the app to show it, so the page refuses it.
for (const type of ['dragover', 'drop']) {
  window.addEventListener(type, (event) => {
    if ((event as DragEvent).dataTransfer?.types.includes('Files')) event.preventDefault();
  });
}
