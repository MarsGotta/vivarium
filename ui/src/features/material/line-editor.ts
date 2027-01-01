import { ChangeDetectionStrategy, Component, type OnInit, input, output, signal } from '@angular/core';
import { KiButton, KiInput } from '@kimen/angular';
import { es } from '../../copy/es';
import type { CanonLineView } from '../../engine/bindings';
import { cueOf } from '../../rules/material/canon';

/** What the author decided of one line: who speaks and to whom. */
export interface Confirmation {
  readonly line: string;
  readonly speaker: string | null;
  readonly addressee: string | null;
}

/** Who speaks one line and to whom, as the author corrects it. */
@Component({
  selector: 'vv-line-editor',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput],
  templateUrl: './line-editor.html',
  styleUrl: './line-editor.css',
})
export class LineEditor implements OnInit {
  readonly line = input.required<CanonLineView>();
  readonly saved = output<Confirmation>();
  readonly cancelled = output<void>();
  protected readonly copy = es.canon;
  protected readonly speakerDraft = signal('');
  protected readonly addresseeDraft = signal('');

  ngOnInit(): void {
    const line = this.line();
    this.speakerDraft.set(line.speaker ?? cueOf(line.text).cue ?? '');
    this.addresseeDraft.set(line.addressee ?? '');
  }

  protected read(event: Event): string {
    const field = event.target;
    return field instanceof HTMLElement && 'value' in field && typeof field.value === 'string' ? field.value : '';
  }

  protected save(event: Event): void {
    event.preventDefault();
    const speaker = this.speakerDraft().trim();
    const addressee = this.addresseeDraft().trim();
    this.saved.emit({ line: this.line().id, speaker: speaker || null, addressee: speaker && addressee ? addressee : null });
  }

  protected removeAttribution(): void {
    this.saved.emit({ line: this.line().id, speaker: null, addressee: null });
  }
}
