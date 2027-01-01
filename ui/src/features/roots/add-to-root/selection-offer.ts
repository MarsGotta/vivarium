import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { addToRoot as copy } from '../../../copy/add-to-root';
import { AddToRoot, type AddRequest } from '../../../state/roots/add-to-root.store';
import { ChatStore } from '../../../state/team/chat.store';
import { CommentsStore } from '../../../state/review/comments.store';
import { hold, readingSelection } from './selection';

/** The bar over words selected in the chat or in the canon: copy them, keep them in a root or ask the AI about them. */
@Component({
  selector: 'vv-selection-offer',
  host: { '(document:pointerup)': 'look($event)', '(document:keyup)': 'look($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    @if (offered(); as selection) {
      <div class="vv-pop bar" role="toolbar" [attr.aria-label]="copy.selection" [style.left.px]="selection.anchor.left" [style.top.px]="selection.anchor.bottom + 8">
        <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="copyWords(selection)">{{ copy.copy }}</ki-button>
        <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="add(selection)"><ki-icon slot="start" name="network" />{{ copy.title }}</ki-button>
        @if (chat.connection.connected()) {
          <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="ask(selection)">{{ copy.ask }}</ki-button>
        }
      </div>
    }
  `,
  styles: '.bar { position: fixed; z-index: 20; display: flex; gap: 2px; padding: var(--vv-s1); border-radius: 10px; }',
})
export class SelectionOffer {
  private readonly store = inject(AddToRoot);
  protected readonly chat = inject(ChatStore);
  private readonly comments = inject(CommentsStore);
  protected readonly copy = copy;
  protected readonly offered = signal<AddRequest | null>(null);

  protected look(event: Event): void {
    if (event.target instanceof Element && event.target.closest('vv-selection-offer')) return;
    this.offered.set(this.store.request() ? null : readingSelection());
  }

  /** The words stay selected while a button of the bar is pressed. */
  protected keep(event: PointerEvent): void {
    event.preventDefault();
  }

  protected copyWords(selection: AddRequest): void {
    this.offered.set(null);
    void navigator.clipboard.writeText(selection.words).catch(reportError);
  }

  protected add(selection: AddRequest): void {
    hold();
    this.offered.set(null);
    void this.store.open(selection);
  }

  protected ask(selection: AddRequest): void {
    this.offered.set(null);
    this.chat.suggest(`«${selection.words}»`);
    this.comments.showTab('chat');
  }
}
