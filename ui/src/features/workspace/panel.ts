import { ChangeDetectionStrategy, Component } from '@angular/core';
import { KiIcon, KiTab, KiTabPanel, KiTabs } from '@kimen/angular';
import { es } from '../../copy/es';

/** The side panel: the chat, which needs an AI that is not connected. */
@Component({
  selector: 'vv-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiTab, KiTabPanel, KiTabs],
  templateUrl: './panel.html',
  styleUrl: './panel.css',
})
export class Panel {
  protected readonly copy = es.panel;
}
