// «Copia en la nube» as every screen of the phone sees it (P25). What runs it is in `cloud-provider`, apart, so that a screen that only
// reads it brings none of the engine or the Keychain with it.
import type { CloudStatus, GithubSignIn } from '@engine/bindings';
import { createContext, useContext } from 'react';
import { Platform } from 'react-native';

import { NO_COPY } from './cloud-model';

export interface Came {
  /** The device it came from, and the files, as `work/branch`. */
  readonly device: string;
  readonly paths: readonly string[];
  /** When this screen learned of it, in milliseconds. */
  readonly at: number;
}

interface Cloud {
  readonly status: CloudStatus;
  readonly github: GithubSignIn;
  /** What this device is called in the copy. */
  readonly name: string;
  readonly came: Came | null;
  readonly refresh: () => Promise<void>;
  readonly catchUp: () => void;
}

const nothing = async () => undefined;
export const CloudContext = createContext<Cloud>({ status: NO_COPY, github: { type: 'unavailable' }, name: 'iPhone', came: null, refresh: nothing, catchUp: () => undefined });

/** The time in seconds, minute by minute, for «Hace 4 minutos». It is apart so that only the words that say it are drawn again as it
 * goes by. */
export const CloudClock = createContext(0);

export const deviceKind = (): string => (Platform.OS === 'ios' && Platform.isPad ? 'iPad' : 'iPhone');

export function useCloud(): Cloud {
  return useContext(CloudContext);
}

export function useCloudClock(): number {
  return useContext(CloudClock);
}
