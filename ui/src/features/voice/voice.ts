import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { RulesStore } from '../../state/voice/rules.store';
import { SpaceStore } from '../../state/library/space.store';
import { VoiceStore } from '../../state/voice/voice.store';
import { VoiceEditor } from './voice-editor';
import { VoiceKindPicker } from './voice-kind';
import { VoiceOverview } from './voice-overview';
import { VoiceProposalPage } from './voice-proposal';

/**
 * Tu voz (P14): the current voice and the ideal one, the distance and the log, each voice edited in its own view and the
 * proposals of the closes on their own page. «Pulir mi voz» is set in Ajustes › Voz only, so no page here holds a switch.
 */
@Component({
  selector: 'vv-voice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, VoiceEditor, VoiceKindPicker, VoiceOverview, VoiceProposalPage],
  templateUrl: './voice.html',
  styleUrl: './voice.css',
  host: { '[class.vv-window]': '!framed()', '[class.framed]': 'framed()', '(window:keydown)': 'key($event)' },
})
export class VoiceScreen {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly voice = inject(VoiceStore);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.voice;
  protected readonly upLabel = es.titleBar.back;
  protected readonly rules = inject(RulesStore);
  protected readonly rulesCopy = es.rules;
  protected readonly page = this.voice.page;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  /** The last word of the breadcrumb, inside a voice. */
  protected readonly where = computed(() => {
    const at = this.page().at;
    if (at === 'current') return this.copy.current;
    if (at === 'ideal') return this.copy.ideal;
    return at === 'proposal' ? this.copy.proposal.one : null;
  });

  /** Inside a voice, whose navigator fills the height. */
  protected readonly editing = computed(() => this.page().at === 'current' || this.page().at === 'ideal');

  protected back(): void {
    if (this.page().at === 'overview') this.voice.hide();
    else this.voice.go({ at: 'overview' });
  }

  /** ⌘Z outside a text field puts back the last change; Escape goes back. A field keeps both for itself. */
  protected key(event: KeyboardEvent): void {
    const target = event.target as HTMLElement;
    // Keys pressed with nothing in focus are the voice's too; those pressed elsewhere are not.
    if (target !== document.body && !this.element.contains(target)) return;
    if (event.defaultPrevented || target.closest('[contenteditable], input, textarea, ki-input, ki-textarea, ki-menu, ki-dialog')) return;
    if (event.key === 'z' && event.metaKey && !event.shiftKey) {
      event.preventDefault();
      void this.voice.undo();
    } else if (event.key === 'Escape') {
      this.back();
    }
  }
}
