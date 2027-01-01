import { ChangeDetectionStrategy, Component, type ElementRef, effect, inject, viewChild } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { type LinkHint, OutlineLinks } from './outline-links';

const SHOW_AFTER = 60;

/**
 * What the links of the Escaleta say about themselves: a Kimen tooltip while the pointer is over one, and, while the caret
 * sits inside one, a quiet button that opens it, so the keyboard can follow it too. Neither takes a click from the text.
 */
@Component({
  selector: 'vv-outline-hint',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiTooltip],
  template: `
    @if (links.hovered(); as over) {
      <ki-tooltip [label]="tip(over)" placement="top">
        <span #anchor class="anchor" aria-hidden="true"
          [style.top.px]="over.top" [style.left.px]="over.left" [style.width.px]="over.width" [style.height.px]="over.height"></span>
      </ki-tooltip>
    }
    @if (links.caretIn(); as inside) {
      <div class="open" [style.top.px]="inside.top + inside.height + 2" [style.left.px]="inside.left">
        <ki-icon-button variant="quaternary" size="xs" aria-keyshortcuts="Meta+Enter" [label]="openLabel(inside)"
          (pointerdown)="keep($event)" (click)="links.follow(inside.id, inside.kind)">
          <ki-icon name="arrow-right" />
        </ki-icon-button>
      </div>
    }
  `,
  styles: `
    :host { position: absolute; inset: 0; pointer-events: none; }
    .anchor { position: absolute; display: block; pointer-events: none; }
    .open { position: absolute; pointer-events: auto; z-index: 1; }
  `,
})
export class OutlineHint {
  protected readonly links = inject(OutlineLinks);
  private readonly anchor = viewChild<ElementRef<HTMLElement>>('anchor');

  constructor() {
    // The tooltip opens as a pointer enters its trigger; the anchor lets clicks through, so it is told the pointer is there.
    effect(() => {
      const anchor = this.anchor()?.nativeElement;
      if (anchor) window.setTimeout(() => anchor.dispatchEvent(new PointerEvent('pointerenter')), SHOW_AFTER);
    });
  }

  protected tip(link: LinkHint): string {
    return fill(es.outline.linkTip, { label: link.label });
  }

  protected openLabel(link: LinkHint): string {
    return fill(es.outline.openLink, { label: link.label });
  }

  /** The press never takes the caret out of the text. */
  protected keep(event: PointerEvent): void {
    event.preventDefault();
  }
}
