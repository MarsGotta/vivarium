import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, signal, viewChild } from '@angular/core';
import { KiDiagram, KiTextarea } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Fenced } from './fenced';

/** A `mermaid` fence: what Kimen's diagram can draw of it is drawn; the rest stays as its words. */
@Component({
  selector: 'vv-diagram-drawing',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDiagram, KiTextarea],
  template: `
    @if (!empty()) {
      <ki-diagram #drawn class="diagram" [class.failed]="failed()" [heading]="name" [description]="text()" [source]="text()" />
    }
    @if (open()) {
      <div class="fill">
        <ki-textarea labelHidden [label]="name" [placeholder]="name" [value]="text()" [rows]="4" data-first-field
          (focusin)="field()" (input)="write($event)" (keydown)="key($event)" />
      </div>
    } @else if (failed() || empty()) {
      <pre class="words"><code>{{ text() }}</code></pre>
    }
  `,
  styleUrls: ['./drawing.css', './diagram-drawing.css'],
})
export class DiagramDrawing extends Fenced {
  protected readonly name = es.insert.blocks.diagram.label;
  private readonly drawn = viewChild('drawn', { read: ElementRef });
  protected readonly failed = signal(false);
  private readonly statements = computed(() => this.text().split(/[\n;]/).filter((line) => line.trim() && !line.trim().startsWith('%%')));

  constructor() {
    super();
    effect((cleanup) => {
      const root = (this.drawn()?.nativeElement as HTMLElement | undefined)?.shadowRoot;
      if (!root) return;
      const look = (): void => this.failed.set(root.querySelector('[part~="error"]') !== null);
      const watch = new MutationObserver(look);
      watch.observe(root, { childList: true, subtree: true });
      look();
      cleanup(() => watch.disconnect());
    });
  }

  /** A diagram with only the line that says its kind draws nothing yet. */
  protected override empty(): boolean {
    return this.statements().length < 2;
  }

  protected write(event: Event): void {
    this.put(this.typed(event));
  }
}
