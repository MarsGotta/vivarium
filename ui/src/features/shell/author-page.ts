import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { CloudPage } from '../cloud';
import { CloudStore } from '../../state/cloud/cloud.store';
import { PracticeScreen, CapsScreen, PreferencesScreen, VoiceScreen } from '../voice';
import { AuthorPages } from '../../state/shell/author-pages';
import { RulesStore } from '../../state/voice/rules.store';
import { PracticeStore } from '../../state/voice/practice.store';

/** The pages of the author space that take the window: the practice guide when it is open, the voice otherwise. */
@Component({
  selector: 'vv-author-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CapsScreen, CloudPage, PracticeScreen, PreferencesScreen, VoiceScreen],
  template: `@if (pages.open()) { @if (cloud.open()) { <vv-cloud-page [framed]="framed()" /> } @else if (practice.open()) { <vv-practice [framed]="framed()" /> } @else if (rules.page() === 'preferences') { <vv-preferences [framed]="framed()" /> } @else if (rules.page() === 'caps') { <vv-caps [framed]="framed()" /> } @else { <vv-voice [framed]="framed()" /> } }`,
  styles: ':host { display: contents; }',
})
export class AuthorPage {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly practice = inject(PracticeStore);
  protected readonly rules = inject(RulesStore);
  protected readonly cloud = inject(CloudStore);
  /** The workspace holds this element always and it shows nothing while no page is open. */
  protected readonly pages = inject(AuthorPages);
}
