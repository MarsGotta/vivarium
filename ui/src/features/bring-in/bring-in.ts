import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { es } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { BringInFooter } from './footer';
import { BringInPage } from './page';
import { ProposalStep } from './proposal-step';
import { SpaceStep } from './space-step';

/** "Traer un árbol existente": the four steps that convert the author's folder into a tree. */
@Component({
  selector: 'vv-bring-in',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [BringInFooter, BringInPage, ProposalStep, SpaceStep],
  templateUrl: './bring-in.html',
  styleUrl: './bring-in.css',
})
export class BringIn {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
}
