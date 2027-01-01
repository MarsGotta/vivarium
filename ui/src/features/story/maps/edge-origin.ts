import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { EdgeOrigin, RootSummary } from '../../../engine/bindings';
import { Waits } from '../../../shared/waits';

/** One row of a line's fields: «Escenas juntas · 38, en 14 capítulos». */
export interface EdgeField {
  readonly label: string;
  readonly value: string;
}

/** One reason a line is drawn, in the line's panel: its label on the map, its fields and what the author can do with it. */
@Component({
  selector: 'vv-map-edge-origin',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, KiOption, KiSelect, Waits],
  templateUrl: './edge-origin.html',
  styleUrl: './edge-origin.css',
})
export class MapEdgeOrigin {
  readonly origin = input.required<EdgeOrigin>();
  readonly sentence = input('');
  readonly labelText = input('');
  readonly fields = input<readonly EdgeField[]>([]);
  readonly openLabel = input('');
  readonly busy = input(false);
  /** The two ends of the line, either of which can change. */
  readonly ends = input.required<readonly RootSummary[]>();
  /** What an end can become. */
  readonly options = input<readonly RootSummary[]>([]);
  readonly typed = output<string>();
  readonly saveLabel = output<void>();
  readonly open = output<void>();
  readonly remove = output<void>();
  readonly hide = output<void>();
  readonly suggest = output<void>();
  readonly dismiss = output<void>();
  /** An end changed: the old one and the one that takes its place. */
  readonly endChanged = output<{ readonly old: string; readonly next: string }>();
  protected readonly copy = es.maps.edge;
  /** «Con tus palabras. Aparece en la línea del mapa.» (EstadosMapaLineas). */
  protected readonly labelHelp = es.maps.linking.labelHelp;
  /** A relationship or a labelled link: a line with words of its own, and ends that can change. */
  protected readonly named = computed(() => this.origin().kind === 'relationship' || this.origin().kind === 'labelled');
  protected readonly changing = signal(false);
  protected readonly replaced = signal<string | null>(null);
  protected readonly replacement = signal('');

  protected read(event: Event): string {
    const field = event.target;
    return field instanceof HTMLElement && 'value' in field && typeof field.value === 'string' ? field.value : '';
  }

  protected type(event: Event): void {
    this.typed.emit(this.read(event));
  }

  protected saveEnd(): void {
    const next = this.replacement();
    if (!next) return;
    this.changing.set(false);
    this.endChanged.emit({ old: this.replaced() ?? this.ends()[0].id, next });
  }
}
