import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { VoiceStore } from '../../state/voice/voice.store';

/** The kind of writing whose voice is shown; a menu only when the space has several. */
@Component({
  selector: 'vv-voice-kind',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiMenu, KiMenuItem],
  template: `
    @if (voice.shown(); as kind) {
      @if ((voice.view()?.kinds?.length ?? 0) > 1) {
        <button type="button" id="voice-kind" class="vv-chip menu" aria-haspopup="menu">{{ kind.name }}<ki-icon name="chevron-down" aria-hidden="true" /></button>
        <ki-menu anchor="voice-kind" [label]="kind.name" (ki-select)="chose($event)">
          @for (other of voice.view()?.kinds; track other.id) { <ki-menu-item [value]="other.id">{{ other.name }}</ki-menu-item> }
        </ki-menu>
      } @else {
        <span class="vv-chip">{{ kind.name }}</span>
      }
    }
  `,
  styles: `.menu { min-height: 28px; border: 0; background: var(--vv-raised); box-shadow: inset 0 0 0 1px var(--vv-line-2); }`,
})
export class VoiceKindPicker {
  protected readonly voice = inject(VoiceStore);

  protected chose(event: Event): void {
    this.voice.chosen.set((event as CustomEvent<{ value: string }>).detail.value);
    this.voice.go({ at: 'overview' });
  }
}
