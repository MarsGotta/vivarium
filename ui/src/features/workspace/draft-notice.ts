import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { DraftStore } from '../../state/draft.store';

@Component({
  selector: 'vv-draft-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './draft-notice.html',
  styleUrl: './draft-notice.css',
})
export class DraftNotice {
  protected readonly drafts = inject(DraftStore);
  protected readonly copy = es.drafts;
}
