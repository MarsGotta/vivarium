import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { PracticeScreen } from '../features/practice';
import { VoiceScreen } from '../features/voice';
import { PracticeStore } from '../state/practice.store';

/** The pages of the author space that take the window: the practice guide when it is open, the voice otherwise. */
@Component({
  selector: 'vv-author-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [PracticeScreen, VoiceScreen],
  template: `@if (practice.open()) { <vv-practice /> } @else { <vv-voice /> }`,
  styles: ':host { display: contents; }',
})
export class AuthorPage {
  protected readonly practice = inject(PracticeStore);
}
