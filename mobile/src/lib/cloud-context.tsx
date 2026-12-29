// «Copia en la nube» as every screen of the phone sees it (P25). What runs it is in `cloud-provider`, apart, so that a screen that only
// reads it brings none of the engine or the Keychain with it.
import type { CloudStatus, GithubSignIn } from '@engine/bindings';
import { createContext, useContext } from 'react';
import { Platform } from 'react-native';

import { NO_COPY } from '../model/cloud';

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
  /** In seconds, for «Hace 4 minutos». */
  readonly now: number;
  /** What this device is called in the copy. */
  readonly name: string;
  readonly came: Came | null;
  readonly refresh: () => Promise<void>;
  readonly catchUp: () => void;
}

const nothing = async () => undefined;
export const CloudContext = createContext<Cloud>({ status: NO_COPY, github: { type: 'unavailable' }, now: 0, name: 'iPhone', came: null, refresh: nothing, catchUp: () => undefined });

export const deviceName = (): string => (Platform.OS === 'ios' && Platform.isPad ? 'iPad' : 'iPhone');

export function useCloud(): Cloud {
  return useContext(CloudContext);
}
