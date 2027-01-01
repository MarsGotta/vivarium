import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { DEFAULT_SHORTCUT, problemOfShortcut, shortcutKeys, shortcutOf, type ShortcutProblem } from '../../rules/language/dictation';
import { DictationStore } from '../../state/language/dictation.store';

/** The «Atajo para dictar» row: the keys, «Cambiar» to choose others by pressing them, and «Restablecer». */
@Component({
  selector: 'vv-dictation-shortcut',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './dictation-shortcut.html',
  styleUrl: './dictation-rows.css',
  host: { '(document:keydown)': 'capture($event)' },
})
export class DictationShortcut {
  private readonly dictation = inject(DictationStore);
  protected readonly copy = es.dictation;
  protected readonly capturing = signal(false);
  protected readonly problem = signal<ShortcutProblem | null>(null);
  protected readonly failed = signal(false);
  protected readonly keys = computed(() => shortcutKeys(this.dictation.settings().shortcut));
  protected readonly isDefault = computed(() => this.dictation.settings().shortcut === DEFAULT_SHORTCUT);
  protected readonly problemText = computed(() => {
    const problem = this.problem();
    if (!problem) return null;
    return { app: this.copy.settings.conflictApp, system: this.copy.settings.conflictSystem, needsModifier: this.copy.settings.needsModifier }[problem];
  });

  protected startCapture(): void {
    this.problem.set(null);
    this.failed.set(false);
    this.capturing.set(true);
  }

  protected cancelCapture(): void {
    this.capturing.set(false);
    this.problem.set(null);
  }

  /** While the author is choosing, every key press is theirs: Escape leaves, the first valid combination is kept. */
  protected capture(event: KeyboardEvent): void {
    if (!this.capturing()) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.code === 'Escape') {
      this.cancelCapture();
      return;
    }
    const shortcut = shortcutOf(event);
    if (!shortcut) return;
    const problem = problemOfShortcut(shortcut);
    this.problem.set(problem);
    if (!problem) void this.save(shortcut);
  }

  protected reset(): void {
    void this.save(DEFAULT_SHORTCUT);
  }

  private async save(shortcut: string): Promise<void> {
    this.failed.set(false);
    try {
      await this.dictation.choose({ ...this.dictation.settings(), shortcut });
    } catch {
      this.failed.set(true);
    }
    this.cancelCapture();
  }
}
