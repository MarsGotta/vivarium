import {
  type ApplicationConfig, inject, provideAppInitializer, provideBrowserGlobalErrorListeners, provideZonelessChangeDetection,
} from '@angular/core';
import { AppearanceStore } from '../state/appearance.store';
import { TextStore } from '../state/text.store';

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideZonelessChangeDetection(),
    provideAppInitializer(() => inject(AppearanceStore).load()),
    provideAppInitializer(() => inject(TextStore).load()),
  ],
};
