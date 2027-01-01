import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { discoveries as copy } from '../../../copy/discoveries';
import { candidates } from '../../../rules/story/discoveries-panel';
import type { Discoveries } from '../../../engine/bindings';
import { READER } from '../../../rules/story/discoveries';
import type { Save } from './selection';
import { OneStop } from '../../../shared/one-stop';

export interface Named {
  readonly id: string;
  readonly name: string;
}

/** «Añadir»: what is found out and who will know it; where, later. */
@Component({
  selector: 'vv-discovery-add',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, OneStop],
  templateUrl: './add.html',
  styleUrl: './panel.css',
})
export class DiscoveryAdd {
  readonly read = input.required<Discoveries>();
  readonly secrets = input.required<readonly Named[]>();
  readonly people = input.required<readonly Named[]>();
  readonly save = output<Save>();
  readonly newRoot = output<void>();
  readonly closed = output<void>();
  protected readonly copy = copy;
  protected readonly what = signal<string | null>(null);
  protected readonly who = signal<string | null>(null);
  protected readonly askable = computed(() => {
    const secret = this.read().secrets.find((one) => one.id === this.what());
    const everyone = this.read().readerOnly ? [] : this.people();
    return candidates(secret, everyone).map((id) => ({
      id,
      name: id === READER ? copy.reader : (everyone.find((one) => one.id === id)?.name ?? id),
    }));
  });

  protected pick(secret: string): void {
    this.what.set(secret);
    this.who.set(null);
  }

  protected create(): void {
    const [secret, who] = [this.what(), this.who()];
    if (!secret || !who) return;
    this.save.emit({ secret, change: { kind: 'add', who, property: copy.property }, said: copy.addedToast });
  }
}
