import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, viewChild, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiInput, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { branchChoices, plainName, referenceTo, resolvePath } from '../../../rules/roots/properties';
import { wordsOfPart } from '../../../rules/roots/root-page';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';

import { focusInside } from './focus';

let menus = 0;
const ALWAYS = 'always';
const SEARCH = 'search';

/** «Desde cuándo»: since always, or one of the parts of the work, the open one first. */
@Component({
  selector: 'vv-since-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiInput, KiMenu, KiMenuGroup, KiMenuItem],
  template: `
    <ki-button [id]="anchor" variant="secondary" size="xs" [attr.aria-label]="copy.whenFrom + ': ' + label()">{{ ask() || label() }}<ki-icon slot="end" name="chevron-down" /></ki-button>
    <ki-menu [anchor]="anchor" [label]="copy.whenFrom" (ki-select)="chose($event)">
      <ki-menu-item [value]="always">{{ copy.always }}</ki-menu-item>
      <ki-menu-group [label]="group()">
        @for (node of near(); track node.id) {
          <ki-menu-item [value]="node.id" [shortcut]="node.firm ? '' : copy.draft">{{ node.code }}</ki-menu-item>
        }
      </ki-menu-group>
      <ki-divider />
      <ki-menu-item [value]="search">{{ otherLabel() }}</ki-menu-item>
    </ki-menu>
    @if (searching()) {
      <div class="vv-ar search" role="dialog" [attr.aria-label]="otherLabel()" (keydown.escape)="stop($event)">
        <ki-input #box size="sm" [label]="otherLabel()" [labelHidden]="true" [placeholder]="otherLabel()" (input)="typed($event)">
          <ki-icon slot="start" name="search" />
        </ki-input>
        <div class="list">
          @for (node of all(); track node.id) {
            <button type="button" class="vv-ar-i" (click)="pick(node.id)">{{ node.code }}</button>
          }
        </div>
      </div>
    }
  `,
  styles: `
    :host { display: inline-flex; position: relative; --ki-button-xs-radius: 999px; --ki-button-font-weight: 400; }
    .search { position: absolute; top: calc(100% + 4px); left: 0; z-index: 30; width: 240px; padding: 8px; box-sizing: border-box; }
    .list { display: flex; flex-direction: column; max-height: 240px; overflow: auto; margin-top: 4px; }
    .list button { width: 100%; cursor: pointer; }
  `,
})
export class SinceMenu {
  readonly since = input<string | null>(null);
  /** What the button says when it is not since when it holds. */
  readonly ask = input('');
  readonly chosen = output<string | null>();
  private readonly page = inject(RootPageStore);
  private readonly session = inject(EditorSessionStore);
  protected readonly copy = es.rootPage.since;
  protected readonly anchor = `vv-since-${(menus += 1)}`;
  protected readonly always = ALWAYS;
  protected readonly search = SEARCH;
  protected readonly searching = signal(false);
  private readonly query = signal('');
  private readonly box = viewChild('box', { read: ElementRef<HTMLElement> });
  private readonly injector = inject(Injector);
  private readonly choices = computed(() => branchChoices(this.page.nodes(), this.session.loaded()?.view.id ?? null));
  private readonly first = computed(() => this.choices()[0] ?? null);
  private readonly holder = computed(() => this.page.nodes().find((node) => node.id === this.first()?.parentId) ?? null);
  /** The heading over the near parts: the outermost branch that holds them, by its number and title. */
  protected readonly group = computed(() => {
    let found = this.holder();
    for (let above = found; above; above = this.page.nodes().find((node) => node.id === above?.parentId) ?? null) found = above;
    if (!found) return '';
    return found.numberText && found.title ? `${found.numberText} · ${found.title}` : found.short;
  });
  protected readonly near = computed(() => this.choices().filter((node) => node.parentId === this.first()?.parentId).slice(0, 5));
  protected readonly all = computed(() => {
    const wanted = plainName(this.query());
    return this.choices().filter((node) => plainName(`${node.code} ${node.short}`).includes(wanted));
  });
  protected readonly label = computed(() => this.labelOf(this.since()));
  protected readonly otherLabel = computed(() => fill(this.copy.searchOther, wordsOfPart()));

  private labelOf(since: string | null): string {
    if (!since) return this.copy.always;
    const node = this.page.nodes().find((one) => one.id === resolvePath(this.page.rootId(), since));
    return node ? fill(this.copy.from, { where: node.code }) : fill(this.copy.gone, wordsOfPart());
  }

  protected chose(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    if (value === SEARCH) {
      this.query.set('');
      this.searching.set(true);
      afterNextRender(() => focusInside(() => this.box()?.nativeElement, 'input'), { injector: this.injector });
      return;
    }
    this.pick(value === ALWAYS ? null : value);
  }

  protected pick(branch: string | null): void {
    this.searching.set(false);
    this.chosen.emit(branch === null ? null : referenceTo(this.page.rootId(), branch));
  }

  protected stop(event: Event): void {
    event.stopPropagation();
    this.searching.set(false);
  }

  protected typed(event: Event): void {
    this.query.set((event.target as HTMLElement & { value?: string }).value ?? '');
  }
}
