import { afterNextRender, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, input, output, viewChild } from '@angular/core';
import { KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TogetherMember, TogetherScene } from '../../engine/bindings';

/** What the author says about one of the two in a scene: they are there, they are not, or the text decides again. */
export interface SaidChoice {
  readonly member: string;
  readonly said: boolean | null;
}

/** The quiet menu of one scene of «Coinciden en escena»: correct who is in it, scene by scene. */
@Component({
  selector: 'vv-together-said',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiMenu, KiMenuItem],
  template: `
    <ki-icon-button [id]="anchor()" variant="quaternary" size="xs" [label]="copy.menu" (click)="open()"><ki-icon name="ellipsis" /></ki-icon-button>
    <ki-menu #menu [anchor]="anchor()" [label]="copy.menu" (ki-select)="choose($event)">
      @for (item of items(); track item.value) {
        <ki-menu-item [value]="item.value">{{ item.label }}</ki-menu-item>
      }
    </ki-menu>
  `,
})
export class TogetherSaid {
  readonly scene = input.required<TogetherScene>();
  readonly members = input.required<readonly TogetherMember[]>();
  /** An id no other scene's button has. */
  readonly anchor = input.required<string>();
  readonly chosen = output<SaidChoice>();
  protected readonly copy = es.together.said;
  private readonly injector = inject(Injector);
  private readonly menu = viewChild<string, ElementRef<HTMLKiMenuElement>>('menu', { read: ElementRef });

  /** What she can say about each of the two, given what she said before. */
  protected readonly items = computed(() => {
    const names = new Map(this.members().map((member) => [member.id, member.name]));
    return this.scene().reasons.flatMap((reason) => {
      const name = names.get(reason.member) ?? reason.member;
      const value = (action: string): string => `${reason.member}|${action}`;
      return [
        ...(reason.said === false ? [] : [{ value: value('not'), label: fill(this.copy.notThere, { name }) }]),
        ...(reason.said === false ? [{ value: value('there'), label: fill(this.copy.there, { name }) }] : []),
        ...(reason.said === null ? [] : [{ value: value('undo'), label: fill(this.copy.undo, { name }) }]),
      ];
    });
  });

  protected open(): void {
    // The menu opens once its anchor and items are those of this scene.
    afterNextRender(() => {
      const element = this.menu()?.nativeElement;
      if (element) element.open = true;
    }, { injector: this.injector });
  }

  protected choose(event: Event): void {
    const [member, action] = (event as CustomEvent<{ value: string }>).detail.value.split('|');
    if (member) this.chosen.emit({ member, said: action === 'there' ? true : action === 'not' ? false : null });
  }
}
