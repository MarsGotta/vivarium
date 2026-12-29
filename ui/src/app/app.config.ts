import {
  type ApplicationConfig, ErrorHandler, inject, provideAppInitializer, provideBrowserGlobalErrorListeners, provideZonelessChangeDetection,
} from '@angular/core';
import { AppearanceStore } from '../state/appearance.store';
import { TextStore } from '../state/text.store';
import { RecordingErrorHandler } from './error-record';

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideZonelessChangeDetection(),
    { provide: ErrorHandler, useClass: RecordingErrorHandler },
    provideAppInitializer(() => inject(AppearanceStore).load()),
    provideAppInitializer(() => inject(TextStore).load()),
  ],
};
