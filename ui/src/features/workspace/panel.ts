import { ChangeDetectionStrategy, Component, inject, output } from '@angular/core';
import { KiIcon, KiTab, KiTabPanel, KiTabs } from '@kimen/angular';
import { es } from '../../copy/es';
import { NormStore } from '../../state/norm.store';
import { CheckPanel } from './check-panel';

/** The side panel: the norm check when it is open, otherwise the chat, which needs an AI. */
@Component({
  selector: 'vv-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiTab, KiTabPanel, KiTabs, CheckPanel],
  templateUrl: './panel.html',
  styleUrl: './panel.css',
})
export class Panel {
  protected readonly copy = es.panel;
  protected readonly normHeading = es.norm.heading;
  protected readonly norm = inject(NormStore);
  readonly publish = output<void>();
}
