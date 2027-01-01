import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, output, signal } from '@angular/core';
import { KiButton, KiDialog, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { branchChoices, referenceTo } from '../../../rules/roots/properties';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { RootStore } from '../../../state/roots/root.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';

/** «Conectar dos raíces»: a label and since when, and no root of its own (E141). The page and the Map ask with it. */
@Component({
  selector: 'vv-connect-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiInput, KiOption, KiSelect],
  template: `
    <ki-dialog open [heading]="copy.title" (ki-close)="closed.emit()">
      <div class="ends">
        <ki-select [label]="copy.between" size="sm" [value]="first()" (change)="first.set(value($event))">
          <ki-option value="">{{ copy.pick }}</ki-option>
          @for (root of choices(second()); track root.id) {
            <ki-option [value]="root.id">{{ root.name }}</ki-option>
          }
        </ki-select>
        <ki-select [label]="copy.and" size="sm" [value]="second()" (change)="second.set(value($event))">
          <ki-option value="">{{ copy.pick }}</ki-option>
          @for (root of choices(first()); track root.id) {
            <ki-option [value]="root.id">{{ root.name }}</ki-option>
          }
        </ki-select>
      </div>
      <ki-input size="sm" [label]="copy.label" [helpText]="copy.labelHelp" [value]="label()" (input)="label.set(value($event))" (keydown.enter)="connect()" />
      <ki-select [label]="copy.valid" size="sm" [value]="since()" (change)="since.set(value($event))">
        <ki-option value="">{{ always }}</ki-option>
        @for (node of parts(); track node.id) {
          <ki-option [value]="node.id">{{ fromText(node.code) }}</ki-option>
        }
      </ki-select>
      @if (failed()) {
        <p class="vv-meta" role="alert">{{ failure() }}</p>
      }
      <div class="buttons">
        <ki-button variant="quaternary" size="sm" (click)="closed.emit()">{{ copy.cancel }}</ki-button>
        <ki-button variant="primary" size="sm" [disabled]="!ready()" (click)="connect()">{{ copy.confirm }}</ki-button>
      </div>
    </ki-dialog>
  `,
  styles: `
    ki-dialog { --ki-dialog-heading-font-size: calc(15px * var(--vv-text-scale, 1)); --ki-dialog-heading-font-weight: 700; --ki-dialog-divider-width: 0; --ki-dialog-heading-font-family: var(--vv-font-ui); --ki-dialog-heading-padding-block-end: 4px; --ki-dialog-body-padding-block-start: 0; }
    ki-dialog::part(header), ki-dialog::part(heading) { justify-content: flex-start; text-align: left; }
    .ends { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 10px; }
    ki-input, ki-select { display: block; }
    ki-input, ki-select[size] { margin-top: 12px; }
    .ends ki-select { margin-top: 0; }
    .buttons { display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; }
  `,
})
export class ConnectDialog {
  /** The root of «Entre» and of «Y», when they are known already. */
  readonly from = input('');
  readonly to = input('');
  readonly closed = output<void>();
  readonly connected = output<void>();
  private readonly page = inject(RootPageStore);
  private readonly roots = inject(RootStore);
  private readonly session = inject(EditorSessionStore);
  protected readonly copy = es.rootPage.connect;
  protected readonly always = es.rootPage.since.always;
  protected readonly first = linkedSignal(() => this.from());
  protected readonly second = linkedSignal(() => this.to());
  protected readonly label = signal('');
  protected readonly since = signal('');
  private readonly sending = signal(false);
  protected readonly failed = signal(false);
  protected readonly failure = computed(() => (this.roots.issue() === 'conflict' ? es.roots.conflict : es.roots.saveFailed));
  protected readonly ready = computed(() => !this.sending() && Boolean(this.first() && this.second() && this.label().trim()));
  protected readonly parts = computed(() => branchChoices(this.page.nodes(), this.session.loaded()?.view.id ?? null).slice(0, 12));

  protected choices(taken: string): { id: string; name: string }[] {
    return this.page.catalogue().filter((root) => root.id !== taken && !root.deprecated);
  }

  protected value(event: Event): string {
    return (event.target as HTMLElement & { value?: string }).value ?? '';
  }

  protected fromText(where: string): string {
    return fill(es.rootPage.since.from, { where });
  }

  protected async connect(): Promise<void> {
    if (!this.ready()) return;
    const [from, to] = [this.first(), this.second()];
    const since = this.since() ? referenceTo(from, this.since()) : null;
    const change = { kind: 'connect', with: referenceTo(from, to), label: this.label().trim(), since } as const;
    // The dialog stays, with what she chose, until the file takes it.
    const open = this.roots.view()?.summary.id === from;
    this.sending.set(true);
    this.failed.set(false);
    const written = await (open ? this.roots.change(change) : this.roots.changeElsewhere(from, change));
    this.sending.set(false);
    this.failed.set(!written);
    // Somebody else changed the same connection: the open page asks, with what she chose beside the question.
    if (!written) return open && this.roots.issue() === 'conflict' ? this.closed.emit() : undefined;
    this.closed.emit();
    this.tellDone(from, to);
    this.connected.emit();
  }

  private tellDone(from: string, to: string): void {
    const name = (id: string): string => this.page.catalogue().find((root) => root.id === id)?.name ?? id;
    this.page.tell(fill(this.copy.done, { name: from === this.page.rootId() ? this.page.shortName() : name(from), other: name(to) }));
  }
}
