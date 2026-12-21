// Finds the Mac on the same Wi-Fi with the system's Bonjour (through react-native-zeroconf, which asks iOS's own NetServiceBrowser).
// Raw multicast from Rust would need an entitlement; this does not. The Mac announces `_vivarium._tcp` with the first sixteen
// characters of its certificate's fingerprint in the TXT record, so only the remembered Mac is taken for it.
import Zeroconf from 'react-native-zeroconf';

import type { FoundMac } from '../model/link';

// The screenshots' note of what Bonjour found: it exists only in a build made with EXPO_PUBLIC_E2E=1.
const note = process.env.EXPO_PUBLIC_E2E === '1' ? (require('../e2e/note') as typeof import('../e2e/note')).note : () => undefined;

const SCAN_MS = 2500;

/** The Macs that answer as `fingerprint`'s within a moment; an empty list when Bonjour finds nothing or is not allowed. */
export function discoverMac(fingerprint: string, within: number = SCAN_MS): Promise<FoundMac[]> {
  return new Promise((resolve) => {
    const found: FoundMac[] = [];
    let zeroconf: Zeroconf | null = null;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const finish = () => {
      clearTimeout(timer);
      if (zeroconf) {
        try {
          zeroconf.stop();
          zeroconf.removeDeviceListeners();
        } catch {
          // Stopping a scan that never started has nothing to undo.
        }
      }
      note('discovery.json', { found, within });
      resolve(found);
    };
    try {
      zeroconf = new Zeroconf();
      zeroconf.on('resolved', (service) => {
        if (service.txt?.fp !== fingerprint.slice(0, 16)) return;
        found.push({ port: service.port, addresses: service.ipv4 ?? service.addresses ?? [] });
        finish();
      });
      zeroconf.on('error', () => undefined);
      zeroconf.scan({ type: 'vivarium', protocol: 'tcp', domain: 'local.' });
      timer = setTimeout(finish, within);
    } catch {
      finish();
    }
  });
}
