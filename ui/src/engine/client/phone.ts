// The paired phone.
import { call, listen } from '../call';
import type { HubView } from '../bindings';

export const phone = {
  hubView: () => call<HubView>('hub_view'),
  hubOpenPairing: () => call<HubView>('hub_open_pairing'),
  hubConfirmPairing: () => call<HubView>('hub_confirm_pairing'),
  hubClosePairing: () => call<HubView>('hub_close_pairing'),
  hubRemoveDevice: (fingerprint: string) => call<HubView>('hub_remove_device', { fingerprint }),
  onHubChanged: (handler: () => void): Promise<() => void> => listen('hub-changed', () => handler()),
};
