import { ChangeDetectionStrategy, Component, ElementRef, effect, inject, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { RootStore } from '../../state/root.store';
import { RootDraftFields } from './root-draft-fields';
import { RootProposals } from './root-proposals';
import { RootRecords } from './root-records';

@Component({
  selector: 'vv-root-fields',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, RootDraftFields, RootProposals, RootRecords],
  templateUrl: './root-fields.html',
  styleUrl: './root-fields.css',
})
export class RootFields {
  protected readonly roots = inject(RootStore);
  protected readonly copy = es.roots;
  protected readonly aliasOpen = signal(false);
  private readonly aliasInput = viewChild<ElementRef<HTMLInputElement>>('aliasInput');

  constructor() {
    effect(() => this.aliasInput()?.nativeElement.focus());
    effect(() => {
      const loaded = this.roots.loaded();
      this.aliasOpen.set(loaded !== null && this.roots.aliasRequest() !== null);
    });
  }

  openAlias(): void {
    this.aliasOpen.set(true);
  }

  protected addAlias(event: Event, alias: string): void {
    event.preventDefault();
    this.roots.addAlias(alias);
    this.closeAlias();
  }

  protected closeAlias(): void {
    this.roots.aliasRequest.set(null);
    this.aliasOpen.set(false);
  }

  protected addLabel(field: string): string {
    return fill(this.copy.addRecord, { field });
  }
}
