import { ChangeDetectionStrategy, Component, type ElementRef, afterRenderEffect, computed, effect, inject, signal, untracked, viewChild } from '@angular/core';
import { KiButton, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { SceneInfo } from '../../../engine/bindings';
import { presentText, sceneChanged, sceneData } from '../../../rules/writing/scenes';
import { HeldForms, heldForm } from '../../../state/library/held-forms';
import { SceneStore } from '../../../state/writing/scenes.store';
import { WorkStore } from '../../../state/writing/work.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { Waits } from '../../../shared/waits';
import { QuestionDialog } from '../../../shared/question-dialog';

interface SceneFields {
  readonly when: string;
  readonly place: string;
  readonly present: string;
  readonly kind: string;
}

/** What she has typed about a scene and not saved, with what tells the scene from the others of its part. */
interface SceneWords {
  readonly fields: Partial<SceneFields>;
  readonly seen: SceneFields;
  readonly excerpt: string;
  readonly scenes: number;
}

const FIELDS = ['when', 'place', 'present', 'kind'] as const;

function fieldsOf(scene: SceneInfo | null): SceneFields {
  return { when: scene?.when ?? '', place: scene?.place ?? '', present: presentText(scene?.present ?? []), kind: scene?.kind ?? '' };
}

/**
 * The small popover that hangs from a scene's divider: what the author says about the scene (when it
 * happens in the story, where, who is present, what kind of scene it is) and the way to join it to the
 * one before. Everything is kept in the scene's marker in the part's file.
 */
@Component({
  selector: 'vv-scene-popover',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, KiOption, KiSelect, Waits, QuestionDialog],
  templateUrl: './scene-popover.html',
  styleUrl: './scene-popover.css',
  host: { '(document:keydown.escape)': 'cancel()', '(document:pointerdown)': 'outside($event)' },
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
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly forms = inject(HeldForms);
  private readonly part = computed(() => this.session.current()?.id ?? null);
  /** A scene has a name of its own only when something refers to it; the others go by their place in the part. */
  protected readonly heldKey = computed(() => `scene/${this.openWork.id() ?? ''}/${this.session.current()?.id ?? ''}/${this.scene()?.id ?? this.at()?.index ?? ''}`);
  /** Her words stay when the popover closes over them: Escape lets them go. */
  private readonly words = heldForm<SceneWords | null>(this.heldKey, () => {
    const [work, id] = [this.openWork.id(), this.session.current()?.id];
    return { name: es.unsaved.where.scene, show: () => work && id && this.work.openRequested(work, { place: { kind: 'branch', id } }) };
  }, null);
  protected readonly fields = computed<SceneFields>(() => ({ ...fieldsOf(this.scene()), ...this.words()?.fields }));
  /**
   * Whether she has to look before she saves: the words may be another scene's (the part has more scenes or fewer than when she wrote
   * them, and this one starts otherwise), or the file says something else now where she typed.
   */
  protected readonly unsure = computed(() => {
    const [words, scene] = [this.words(), this.scene()];
    if (!words || !scene) return false;
    const now = fieldsOf(scene);
    return (words.scenes !== this.scenes.open().length && words.excerpt !== scene.excerpt)
      || FIELDS.some((field) => words.fields[field] !== undefined && words.seen[field] !== now[field]);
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
      if (this.part() !== null) untracked(() => this.close());
    });
    effect(() => {
      const open = this.at();
      untracked(() => {
        if (open) void this.scenes.suggest(open.index);
      });
    });
  }

  private change(typed: Partial<SceneFields>): void {
    const scene = this.scene();
    if (!scene) return;
    const now = this.words() ?? { fields: {}, seen: fieldsOf(scene), excerpt: scene.excerpt, scenes: this.scenes.open().length };
    const fields = { ...now.fields, ...typed };
    if (sceneChanged(scene, { ...fieldsOf(scene), ...fields })) this.words.set({ ...now, fields });
    else this.words.drop();
  }

  protected usePlace(name: string): void {
    this.change({ place: name });
  }

  protected addPresent(name: string): void {
    this.change({ present: presentText([...this.fields().present.split(',').map((one) => one.trim()).filter(Boolean), name]) });
  }

  protected useLabel(name: string): string {
    return fill(this.suggest.use, { name });
  }

  protected addLabel(name: string): string {
    return fill(this.suggest.add, { name });
  }

  protected set(field: keyof SceneFields, event: Event): void {
    const target = event.target;
    if (target instanceof HTMLElement && 'value' in target && typeof target.value === 'string') {
      this.change({ [field]: target.value });
    }
  }

  protected chooseKind(event: Event): void {
    this.change({ kind: (event.currentTarget as HTMLSelectElement).value });
  }

  protected cancel(): void {
    if (this.at() && !this.busy()) this.words.drop();
    this.close();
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
    const key = this.heldKey();
    await this.run(async () => {
      const saved = await this.scenes.save(open.index, sceneData(this.fields()));
      if (saved) this.forms.drop(key);
      return saved;
    });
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
