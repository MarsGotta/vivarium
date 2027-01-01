import { InjectionToken } from '@angular/core';
import { client, type Client } from './client';

/** The engine as the screens use it: the typed client, which a test may put another one in place of. */
export type Engine = Client;
export const Engine = new InjectionToken<Client>('Engine', { providedIn: 'root', factory: () => client });
