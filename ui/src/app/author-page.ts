import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { PracticeScreen } from '../features/practice';
import { CapsScreen, PreferencesScreen } from '../features/rules';
import { VoiceScreen } from '../features/voice';
import { RulesStore } from '../state/rules.store';
import { PracticeStore } from '../state/practice.store';

/** The pages of the author space that take the window: the practice guide when it is open, the voice otherwise. */
@Component({
  selector: 'vv-author-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CapsScreen, PracticeScreen, PreferencesScreen, VoiceScreen],
  template: `@if (practice.open()) { <vv-practice /> } @else if (rules.page() === 'preferences') { <vv-preferences /> } @else if (rules.page() === 'caps') { <vv-caps /> } @else { <vv-voice /> }`,
  styles: ':host { display: contents; }',
})
export class AuthorPage {
  protected readonly practice = inject(PracticeStore);
  protected readonly rules = inject(RulesStore);
}
