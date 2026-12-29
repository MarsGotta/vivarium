import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { CloudPage } from '../cloud';
import { CloudStore } from '../../state/cloud.store';
import { PracticeScreen } from '../practice';
import { CapsScreen, PreferencesScreen } from '../rules';
import { VoiceScreen } from '../voice';
import { VoiceStore } from '../../state/voice.store';
import { RulesStore } from '../../state/rules.store';
import { PracticeStore } from '../../state/practice.store';

/** The pages of the author space that take the window: the practice guide when it is open, the voice otherwise. */
@Component({
  selector: 'vv-author-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CapsScreen, CloudPage, PracticeScreen, PreferencesScreen, VoiceScreen],
  template: `@if (shown()) { @if (cloud.open()) { <vv-cloud-page [framed]="framed()" /> } @else if (practice.open()) { <vv-practice [framed]="framed()" /> } @else if (rules.page() === 'preferences') { <vv-preferences [framed]="framed()" /> } @else if (rules.page() === 'caps') { <vv-caps [framed]="framed()" /> } @else { <vv-voice [framed]="framed()" /> } }`,
  styles: ':host { display: contents; }',
})
export class AuthorPage {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly practice = inject(PracticeStore);
  protected readonly rules = inject(RulesStore);
  private readonly voice = inject(VoiceStore);
  protected readonly cloud = inject(CloudStore);
  /** Whether one of the pages is open: the workspace holds this element always and it shows nothing otherwise. */
  protected readonly shown = computed(() => this.practice.open() || this.rules.open() || this.voice.open() || this.cloud.open());
}
