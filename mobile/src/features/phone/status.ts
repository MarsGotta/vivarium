// What the connection with the Mac says about itself, in the words of Ajustes.
import { hub } from '../../copy/copy';
import type { LinkState } from './link';

export function stateText(state: LinkState): string {
  switch (state.kind) {
    case 'connected':
      return state.route === 'tailscale' ? hub.state.tailscale : hub.state.wifi;
    case 'checking':
      return hub.state.checking;
    case 'offline':
      return hub.state.offline;
    case 'slow':
      return hub.state.slow;
    case 'version':
      return hub.state.version;
    case 'otherSpace':
      return hub.state.otherSpace;
    case 'forgotten':
      return hub.state.forgotten;
    case 'none':
      return '';
  }
}
