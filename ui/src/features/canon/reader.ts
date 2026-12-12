import { ChangeDetectionStrategy, Component, computed, effect, ElementRef, inject, input, output, signal } from '@angular/core';
import { KiButton, KiIcon, KiInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonDocumentView, CanonLineView, CanonProposal } from '../../engine/bindings';
import { canonRows, whoOf } from '../../rules/canon';

/** What the author decided of one line: who speaks and to whom. */
export interface Confirmation {
  readonly line: string;
  readonly speaker: string | null;
  readonly addressee: string | null;
}

/** A canon document as it is read, with who speaks each line, what the AI proposes and the way to correct either. */
@Component({
  selector: 'vv-canon-reader',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiInput],
  templateUrl: './reader.html',
  styleUrl: './reader.css',
})
export class CanonReader {
  readonly view = input.required<CanonDocumentView>();
  readonly focus = input<string | null>(null);
  readonly busy = input(false);
  readonly saveFailed = input(false);
  readonly attributeMessage = input('');
  readonly confirm = output<Confirmation>();
  readonly dismiss = output<string>();
  readonly attribute = output<void>();
  protected readonly copy = es.canon;
  protected readonly rows = computed(() => canonRows(this.view()));
  protected readonly editing = signal<string | null>(null);
  protected readonly speakerDraft = signal('');
  protected readonly addresseeDraft = signal('');
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);

  /** A line asked for from a search comes into view. */
  private readonly reveal = effect(() => {
    const line = this.focus();
    this.rows();
    if (line === null) return;
    setTimeout(() => this.host.nativeElement.querySelector<HTMLElement>(`#canon-${CSS.escape(line)}`)?.scrollIntoView({ block: 'center' }));
  });

  protected readonly summary = computed(() => {
    const document = this.view().document;
    return `${fill(this.copy.lines, { count: String(document.lines) })} · ${fill(this.copy.attributed, { count: String(document.attributed) })}`;
  });

  protected who(line: CanonLineView): string {
    return whoOf(line.speaker, line.addressee) || this.copy.narration;
  }

  protected editLabel(line: CanonLineView): string {
    return fill(this.copy.editFor, { id: line.id });
  }

  protected proposalLabel(proposal: CanonProposal): string {
    return fill(this.copy.proposal, { who: whoOf(proposal.speaker, proposal.addressee) });
  }

  protected reason(proposal: CanonProposal): string {
    return fill(this.copy.proposalReason, { reason: proposal.reason });
  }

  protected edit(line: CanonLineView): void {
    this.speakerDraft.set(line.speaker ?? '');
    this.addresseeDraft.set(line.addressee ?? '');
    this.editing.set(line.id);
  }

  protected read(event: Event): string {
    const field = event.target;
    return field instanceof HTMLElement && 'value' in field && typeof field.value === 'string' ? field.value : '';
  }

  protected save(event: Event, line: string): void {
    event.preventDefault();
    const speaker = this.speakerDraft().trim();
    const addressee = this.addresseeDraft().trim();
    this.editing.set(null);
    this.confirm.emit({ line, speaker: speaker || null, addressee: speaker && addressee ? addressee : null });
  }

  protected removeAttribution(line: string): void {
    this.editing.set(null);
    this.confirm.emit({ line, speaker: null, addressee: null });
  }
}
