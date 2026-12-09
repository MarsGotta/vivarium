import { bootstrapApplication } from '@angular/platform-browser';
import './kimen';
import { App } from './app/app';
import { appConfig } from './app/app.config';
import { followSystemAppearance } from './rules/appearance';

followSystemAppearance(document.documentElement, window.matchMedia('(prefers-color-scheme: dark)'));

bootstrapApplication(App, appConfig).catch((error: unknown) => console.error(error));
