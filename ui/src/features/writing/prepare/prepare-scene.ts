import { ChangeDetectionStrategy, Component, computed, inject, resource } from '@angular/core';
import { discoveries as copy } from '../../../copy/discoveries';
import { Engine } from '../../../engine/engine.service';
import { castOf } from '../../../rules/documents/preparation';
import { castNamed, readerScene, sceneOf } from '../../../rules/story/discoveries-scene';
import { PreparationStore } from '../../../state/writing/preparation.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { WorkStore } from '../../../state/writing/work.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** In the open card: what changes what each one of the scene would say, or what who reads learns here. */
@Component({
  selector: 'vv-prepare-scene',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (section of scene(); track section.title) {
      <section class="scene-section">
        <h3>{{ section.title }}</h3>
        @for (line of section.lines; track $index) {
          <p class="line">
            <span class="heading">{{ line.heading }}</span>
            <span>@for (item of line.items; track $index) {@if ($index) { · }@if (item.root; as root) {<button type="button" class="root" (click)="open(root)">{{ item.text }}</button>} @else {{{ item.text }}}}</span>
          </p>
        }
      </section>
    }
    @if (scene().length) {
      <button type="button" class="link" (click)="see()">{{ copy.see }}</button>
    }
  `,
  styleUrl: './prepare-panel.css',
  styles: `
    :host { display: contents; }
    .scene-section { align-items: stretch; gap: 0; }
    h3 { margin: 0; padding-bottom: 7px; font-size: 13px; line-height: 20px; font-weight: 600; color: var(--vv-ink); border-bottom: 1px solid var(--vv-line); }
    .line { display: grid; grid-template-columns: 160px minmax(0, 1fr); margin: 0; padding: 6px 0; border-bottom: 1px solid var(--vv-line); color: var(--vv-ink); }
    .heading { color: var(--vv-ink-3); }
    .root { padding: 0; border: 0; border-bottom: 1px dotted var(--vv-ink-3); background: transparent; font: inherit; color: inherit; cursor: pointer; }
    button.link { align-self: flex-start; margin-top: calc(-1 * var(--vv-s2)); }
  `,
})
export class PrepareScene {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly context = inject(PreparationStore).context;
  protected readonly copy = copy.scene;
  private readonly read = resource({
    params: () => ({ work: this.openWork.id(), branch: this.session.current()?.id }),
    loader: ({ params }) => (params.work ? this.engine.discoveries(params.work).catch(() => null) : Promise.resolve(null)),
  });
  private readonly cast = computed(() => {
    const catalogue = this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value() : undefined;
    return castNamed(catalogue, castOf(this.context()?.roots ?? [], catalogue).map((root) => root.name));
  });
  protected readonly scene = computed(() => {
    const read = this.read.hasValue() ? this.read.value() : null;
    const at = read?.parts.findIndex((part) => part.id === this.session.current()?.id) ?? -1;
    if (!read || at < 0) return [];
    return read.readerOnly ? readerScene(read, at) : sceneOf(read, at, this.cast());
  });

  protected open(root: string): void {
    void this.work.openMentionRoot(root);
  }

  protected see(): void {
    this.work.askOldNotes();
  }
}
