import { bootstrapApplication } from '@angular/platform-browser';
import './kimen';
import { App } from './app/app';
import { appConfig } from './app/app.config';
import { Settings } from './features/settings';

// The Settings window is the app's own page, told which screen to show by its address.
const root = new URLSearchParams(window.location.search).has('settings') ? Settings : App;

void bootstrapApplication(root, appConfig).catch((error: unknown) => console.error(error));
