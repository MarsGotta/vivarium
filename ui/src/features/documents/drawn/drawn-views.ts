// What draws the fences of a text (P20): each kind has its component, made where the text puts the block.
import { ApplicationRef, type ComponentRef, EnvironmentInjector, Injectable, type Type, createComponent, inject, untracked } from '@angular/core';
import type { DrawnHost, Drawer, Drawing } from '../../../editor/drawn-node';
import { Engine } from '../../../engine/engine.service';
import { type DrawnKind, drawnKind } from '../../../rules/writing/rich';
import { ChartDrawing } from './chart-drawing';
import { DiagramDrawing } from './diagram-drawing';
import type { Fenced } from './fenced';
import { FormDrawing } from './form-drawing';
import { RootsDrawing } from './roots-drawing';

const KINDS: Readonly<Record<DrawnKind, Type<Fenced>>> = { grafica: ChartDrawing, mermaid: DiagramDrawing, ficha: FormDrawing, vista: RootsDrawing };

/** A host for a text that is only read: nothing is written and there is nowhere to leave. */
const READ_ONLY: DrawnHost = { write: () => undefined, editable: () => false, leave: () => undefined };

@Injectable({ providedIn: 'root' })
export class DrawnViews {
  private readonly app = inject(ApplicationRef);
  private readonly injector = inject(EnvironmentInjector);
  private readonly engine = inject(Engine);

  /** What the editor draws each kind of fence with. */
  readonly drawers: Readonly<Record<DrawnKind, Drawer>> = {
    grafica: (text, host) => this.draw('grafica', text, host),
    mermaid: (text, host) => this.draw('mermaid', text, host),
    ficha: (text, host) => this.draw('ficha', text, host),
    vista: (text, host) => this.draw('vista', text, host),
  };

  /** What a screen's editor draws its blocks with. */
  readonly editor = { drawers: this.drawers, size: (workId: string | null, owner: string, path: string) => this.engine.attachmentSize(workId, owner, path) };

  /**
   * Draws the fences of a text that is only read, in the place of their words (the `pre[data-drawn]` elements of `rich-view`);
   * returns what lets go of them.
   */
  still(root: HTMLElement): () => void {
    const drawn = [...root.querySelectorAll<HTMLElement>('pre[data-drawn]')].flatMap((words) => {
      const kind = drawnKind(words.dataset['drawn'] ?? '');
      if (!kind) return [];
      const drawing = this.draw(kind, words.textContent, READ_ONLY);
      drawing.lock?.(true);
      const element = document.createElement('div');
      element.className = 'vv-drawn';
      element.dataset['kind'] = kind;
      element.append(drawing.element);
      words.replaceWith(element);
      return [drawing];
    });
    return () => drawn.forEach((drawing) => drawing.destroy?.());
  }

  private draw(kind: DrawnKind, text: string, host: DrawnHost): Drawing {
    const element = document.createElement('div');
    const made = untracked(() => this.make(KINDS[kind], element, text, host));
    return {
      element,
      update: (next) => this.set(made, 'text', next),
      lock: (locked) => this.set(made, 'locked', locked),
      destroy: () => made.destroy(),
    };
  }

  private make(kind: Type<Fenced>, element: HTMLElement, text: string, host: DrawnHost): ComponentRef<Fenced> {
    const made = createComponent(kind, { environmentInjector: this.injector, hostElement: element });
    made.setInput('text', text);
    made.setInput('host', host);
    this.app.attachView(made.hostView);
    return made;
  }

  private set(made: ComponentRef<Fenced>, input: 'text' | 'locked', value: string | boolean): void {
    untracked(() => made.setInput(input, value));
  }
}
