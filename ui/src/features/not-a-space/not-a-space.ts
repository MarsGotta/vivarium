import { ChangeDetectionStrategy, Component } from '@angular/core';
import { es } from '../../copy/es';
import { FolderChoice } from '../library';

/** The folder given at launch has no vivarium.yml at its root: nothing is opened and nothing is created. */
@Component({
  selector: 'vv-not-a-space',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FolderChoice],
  templateUrl: './not-a-space.html',
  styleUrl: './not-a-space.css',
})
export class NotASpace {
  protected readonly copy = es.notASpace;
}
