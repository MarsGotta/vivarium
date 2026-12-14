import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiAlert, KiButton, KiCard, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { MigrationStore } from '../../state/migration.store';

/** The library of a space with no trees yet: how to start one or bring one in, and the note when no AI is connected. */
@Component({
  selector: 'vv-library-empty',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiCard, KiIcon, KiIconButton, KiTooltip],
  templateUrl: './empty.html',
  styleUrl: './empty.css',
})
export class LibraryEmpty {
  readonly path = input.required<string>();
  readonly newTree = output();
  protected readonly connections = inject(ConnectionsStore);
  protected readonly migration = inject(MigrationStore);
  protected readonly copy = es.library;
  protected readonly help = es.treeHelp;
  protected readonly offline = computed(() => !!this.connections.connection() && !this.connections.available());
}
