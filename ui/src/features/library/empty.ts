import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiAlert, KiButton, KiCard, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import { fromHome } from '../../rules/library/library';
import { ConnectionsStore } from '../../state/team/connections.store';
import { AddTreeStore } from '../../state/bring-in/add-tree.store';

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
  protected readonly shown = computed(() => fromHome(this.path()));
  readonly newTree = output();
  protected readonly connections = inject(ConnectionsStore);
  protected readonly adding = inject(AddTreeStore);
  protected readonly copy = es.library;
  protected readonly help = es.treeHelp;
  protected readonly offline = computed(() => !!this.connections.connection() && !this.connections.available());
}
