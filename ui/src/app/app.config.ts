import {
  type ApplicationConfig, ErrorHandler, inject, provideAppInitializer, provideBrowserGlobalErrorListeners, provideZonelessChangeDetection,
} from '@angular/core';
import { AppearanceStore } from '../state/library/appearance.store';
import { TextStore } from '../state/library/text.store';
import { OpenWorkStore } from '../state/tree/open-work.store';
import { WorkStore } from '../state/writing/work.store';
import { OPEN_WORK, type OpenWork } from '../shared/open-work';
import { RecordingErrorHandler } from './error-record';

/** What the pieces of `shared` are told of the open work: which it is, from its owner, and the way to a branch. */
function openWork(): OpenWork {
  const writing = inject(WorkStore);
  return { work: inject(OpenWorkStore).work, openBranch: (id) => writing.openBranch(id) };
}

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideZonelessChangeDetection(),
    { provide: ErrorHandler, useClass: RecordingErrorHandler },
    { provide: OPEN_WORK, useFactory: openWork },
    provideAppInitializer(() => inject(AppearanceStore).load()),
    provideAppInitializer(() => inject(TextStore).load()),
  ],
};
