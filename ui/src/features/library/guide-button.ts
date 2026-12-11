import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { PracticeStore } from '../../state/practice.store';

/** «Guía de práctica» in the title bar of the library, once the space holds the guide. */
@Component({
  selector: 'vv-guide-button',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './guide-button.html',
  styles: ':host { display: contents; }',
})
export class GuideButton {
  protected readonly practice = inject(PracticeStore);
  protected readonly copy = es.library;
}
