import { ChangeDetectionStrategy, Component, Injector, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { RootPick } from './root-pick';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { TemplatePropertyView } from '../../../engine/bindings';
import { referenceTo } from '../../../rules/roots/properties';
import { type Linked, linksOf } from '../../../rules/roots/root-page';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { RootStore } from '../../../state/roots/root.store';
import { WorkStore } from '../../../state/writing/work.store';

/** One root or several (P6): chosen from those the property accepts, made here in draft when it is not there. */
@Component({
  selector: 'vv-value-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, RootPick],
  template: `
    @for (link of links(); track link.written) {
      <div class="one">
        @if (link.id; as id) {
          <a href="#" (click)="open($event, id)">{{ link.name }}</a>
          <button type="button" class="vv-plain x" [attr.aria-label]="unlinkLabel(link.name)" (click)="drop(link)"><ki-icon name="x" /></button>
        } @else if (link.gone) {
          <span>{{ goneLabel(link.name) }}</span>
          <ki-button variant="secondary" size="xs" (click)="again(link)">{{ copy.createAgain }}</ki-button>
          <ki-button variant="quaternary" size="xs" (click)="asText(link)">{{ copy.leaveAsText }}</ki-button>
        } @else {
          <span>{{ link.name }}</span>
          <button type="button" class="vv-plain x" [attr.aria-label]="unlinkLabel(link.name)" (click)="drop(link)"><ki-icon name="x" /></button>
        }
      </div>
    }
    @if (room()) {
      @if (choosing()) {
        <vv-root-pick [accepts]="template()?.accepts ?? []" [taken]="taken()" [creatable]="true" (chosen)="choose($event)" (make)="make($event)" (closed)="choosing.set(false)" />
      } @else {
        <button type="button" class="vv-chip add" (click)="start()"><ki-icon name="plus" />{{ copy.linkOther }}</button>
      }
    }
  `,
  styles: `
    :host { display: flex; flex-direction: column; gap: 6px; align-items: flex-start; }
    .one { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; }
    .x { border: 0; background: none; padding: 0; color: var(--vv-ink-3); cursor: pointer; }
    .add { background: transparent; color: var(--vv-ink-3); padding-left: 0; cursor: pointer; }
  `,
})
export class ValueRoot {
  readonly words = input.required<readonly string[]>();
  readonly template = input<TemplatePropertyView | null>(null);
  readonly autofocus = input(false);
  readonly changed = output<string[]>();
  private readonly page = inject(RootPageStore);
  private readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly injector = inject(Injector);
  protected readonly copy = es.rootPage.properties;
  protected readonly choosing = signal(false);
  protected readonly links = computed(() => linksOf(this.page.rootId(), this.words(), this.page.catalogue()));
  protected readonly room = computed(() => this.template()?.howMany !== 'one' || this.links().length === 0);
  protected readonly taken = computed(() => this.links().map((link) => link.id));

  constructor() {
    afterNextRender(() => {
      if (this.autofocus() && !this.links().length) this.start();
    }, { injector: this.injector });
  }

  protected start(): void {
    this.choosing.set(true);
  }

  protected goneLabel(name: string): string {
    return fill(this.copy.gone, { name });
  }

  protected unlinkLabel(name: string): string {
    return fill(this.copy.unlink, { name });
  }

  private say(words: string[]): void {
    this.choosing.set(false);
    this.changed.emit(words);
  }

  protected choose(id: string): void {
    this.say([...this.words().filter((word) => word !== ''), referenceTo(this.page.rootId(), id)]);
  }

  protected drop(link: Linked): void {
    this.say(this.words().filter((word) => word !== link.written && word !== ''));
  }

  protected asText(link: Linked): void {
    this.say(this.words().map((word) => (word === link.written ? link.name : word)));
  }

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }

  protected async make(name: string): Promise<void> {
    const id = await this.newRoot(name);
    if (id) this.choose(id);
  }

  protected async again(link: Linked): Promise<void> {
    const id = await this.newRoot(link.name);
    if (id) this.say(this.words().map((word) => (word === link.written ? referenceTo(this.page.rootId(), id) : word)));
  }

  /** A root made from here is born in draft, of the template the property asks for, or blank. */
  private async newRoot(name: string): Promise<string | null> {
    const type = this.template()?.accepts[0] ?? 'Root';
    return this.roots.makeQuietly(type, name);
  }
}
