import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { PracticeStore } from '../../state/practice.store';
import { SpaceStore } from '../../state/space.store';

/** The practice guide and its log, as documents of the author space: plain Markdown the author writes, saved as they pause. */
@Component({
  selector: 'vv-practice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './practice.html',
  styleUrl: './practice.css',
  host: { class: 'vv-window', '(keydown.escape)': 'practice.hide()' },
})
export class PracticeScreen {
  protected readonly practice = inject(PracticeStore);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.practice;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  protected readonly isLog = computed(() => this.practice.document() === 'practiceLog');
  protected readonly text = computed(() => this.practice.draft() ?? this.practice.view()?.text ?? '');

  protected type(event: Event): void {
    if (event.target instanceof HTMLTextAreaElement) this.practice.type(event.target.value);
  }
}
