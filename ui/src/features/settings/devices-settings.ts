import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiDialog, KiIcon, KiQr } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { HubStore } from '../../state/phone/hub.store';

/**
 * «Conectar un iPhone o iPad» in Conexiones: the paired devices with «Quitar», and the pairing window with its QR code. The rows
 * are drawn like the connections' above them.
 */
@Component({
  selector: 'vv-devices-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiIcon, KiQr],
  templateUrl: './devices-settings.html',
  styleUrl: './devices-settings.css',
})
export class DevicesSettings {
  private readonly hub = inject(HubStore);
  protected readonly copy = es.settings.devices;
  protected readonly offer = this.hub.offer;
  protected readonly confirm = this.hub.confirm;
  protected readonly failed = this.hub.failed;
  protected wants(name: string): string {
    return fill(this.copy.wants, { name });
  }
  protected readonly devices = computed(() =>
    this.hub.devices().map((device) => ({
      ...device,
      since: fill(this.copy.pairedOn, {
        date: new Date(device.pairedAt * 1000).toLocaleDateString('es', { day: 'numeric', month: 'long' }),
      }),
    })),
  );

  constructor() {
    this.hub.start();
  }

  protected open(): void {
    void this.hub.open();
  }

  protected accept(): void {
    void this.hub.confirmPairing();
  }

  protected close(): void {
    void this.hub.close();
  }

  protected remove(fingerprint: string): void {
    void this.hub.remove(fingerprint);
  }
}
