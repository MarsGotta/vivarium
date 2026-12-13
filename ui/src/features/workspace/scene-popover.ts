import { ChangeDetectionStrategy, Component, type ElementRef, afterRenderEffect, computed, effect, inject, linkedSignal, signal, untracked, viewChild } from '@angular/core';
import { KiButton, KiDialog, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { presentText, sceneChanged, sceneData } from '../../rules/scenes';
import { SceneStore } from '../../state/scenes.store';

/**
 * The small popover that hangs from a scene's divider: what the author says about the scene (when it
 * happens in the story, where, who is present, what kind of scene it is) and the way to join it to the
 * one before. Everything is kept in the scene's marker in the part's file.
 */
@Component({
  selector: 'vv-scene-popover',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiInput, KiOption, KiSelect],
  templateUrl: './scene-popover.html',
  styleUrl: './scene-popover.css',
  host: { '(document:keydown.escape)': 'close()', '(document:pointerdown)': 'outside($event)' },
})
export class ScenePopover {
  protected readonly scenes = inject(SceneStore);
  protected readonly copy = es.scenes;
  protected readonly suggest = es.storyChecks.suggest;
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  private readonly form = viewChild<ElementRef<HTMLFormElement>>('form');

  protected readonly at = this.scenes.popover;
  protected readonly scene = computed(() => {
    const open = this.at();
    return open ? this.scenes.open().find((scene) => scene.index === open.index) ?? null : null;
  });
  protected readonly title = computed(() => fill(this.copy.dialog, { n: String((this.scene()?.index ?? 0) + 1) }));
  protected readonly fields = linkedSignal(() => {
    const scene = this.scene();
    return {
      when: scene?.when ?? '',
      place: scene?.place ?? '',
      present: presentText(scene?.present ?? []),
      kind: scene?.kind ?? '',
    };
  });
  protected readonly dirty = computed(() => {
    const scene = this.scene();
    return scene !== null && sceneChanged(scene, this.fields());
  });
  protected readonly canJoin = computed(() => (this.scene()?.index ?? 0) > 0);
  protected readonly position = computed(() => {
    const open = this.at();
    return open ? { left: Math.max(8, Math.min(open.left, window.innerWidth - 336)), top: Math.max(8, Math.min(open.top + 6, window.innerHeight - 540)) } : null;
  });

  /** Places and characters the scene names that its data does not say yet. */
  protected readonly placeChoices = computed(() => {
    const here = this.fields().place.trim().toLowerCase();
    return (this.scenes.suggestions()?.places ?? []).filter((name) => name.toLowerCase() !== here);
  });
  protected readonly presentChoices = computed(() => {
    const named = new Set(this.fields().present.split(',').map((name) => name.trim().toLowerCase()));
    return (this.scenes.suggestions()?.present ?? []).filter((name) => !named.has(name.toLowerCase()));
  });

  constructor() {
    afterRenderEffect({ write: () => this.form()?.nativeElement.showPopover() });
    effect(() => {
      const open = this.at();
      untracked(() => {
        if (open) void this.scenes.suggest(open.index);
      });
    });
  }

  protected usePlace(name: string): void {
    this.fields.update((fields) => ({ ...fields, place: name }));
  }

  protected addPresent(name: string): void {
    this.fields.update((fields) => ({ ...fields, present: presentText([...fields.present.split(',').map((one) => one.trim()).filter(Boolean), name]) }));
  }

  protected useLabel(name: string): string {
    return fill(this.suggest.use, { name });
  }

  protected addLabel(name: string): string {
    return fill(this.suggest.add, { name });
  }

  protected set(field: 'when' | 'place' | 'present' | 'kind', event: Event): void {
    const target = event.target;
    if (target instanceof HTMLElement && 'value' in target && typeof target.value === 'string') {
      const value = target.value;
      this.fields.update((fields) => ({ ...fields, [field]: value }));
    }
  }

  protected chooseKind(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    this.fields.update((fields) => ({ ...fields, kind: value }));
  }

  protected close(): void {
    if (!this.busy()) {
      this.failed.set(false);
      this.scenes.close();
    }
  }

  protected outside(event: Event): void {
    const form = this.form()?.nativeElement;
    const target = event.target;
    if (form && target instanceof Node && !form.contains(target) && !(target instanceof Element && target.closest('.vv-scene-tab'))) this.close();
  }

  protected async save(): Promise<void> {
    const open = this.at();
    if (!open || this.busy() || !this.dirty()) return;
    await this.run(() => this.scenes.save(open.index, sceneData(this.fields())));
  }

  protected async join(): Promise<void> {
    const open = this.at();
    if (!open || this.busy() || !this.canJoin()) return;
    await this.run(() => this.scenes.join(open.index));
  }

  protected async remove(confirmed = false): Promise<void> {
    const open = this.at();
    if (!open || this.busy() || !this.canJoin()) return;
    await this.run(async () => (await this.scenes.remove(open.index, confirmed)) || this.scenes.pendingRemoval() !== null);
  }

  /** The author said yes to losing the later scene's data: both scenes had some. */
  protected async confirmRemoval(): Promise<void> {
    const index = this.scenes.pendingRemoval();
    if (index === null || this.busy()) return;
    this.busy.set(true);
    const done = await this.scenes.remove(index, true);
    this.busy.set(false);
    if (!done) this.failed.set(true);
  }

  protected async run(action: () => Promise<boolean>): Promise<void> {
    this.busy.set(true);
    this.failed.set(false);
    const done = await action();
    this.busy.set(false);
    if (done) this.scenes.close();
    else this.failed.set(true);
  }
}
