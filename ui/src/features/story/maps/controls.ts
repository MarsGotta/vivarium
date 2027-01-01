import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiIcon, KiMenu, KiMenuItem, KiSwitch } from '@kimen/angular';
import { MapPicker } from './chapter-picker';
import { agree, es, fill } from '../../../copy/es';
import type { MapGroup, MapView, RootSummary, RootType } from '../../../engine/bindings';
import { initials } from '../../../rules/names';
import { typeShown, type MapMode } from '../../../rules/story/map-layout';
import { Segments, type Segment } from '../../../shared/segments';

export type { MapMode } from '../../../rules/story/map-layout';

/** The most type chips the toolbar shows before the rest go into «N más» (Mapa: Personajes, Lugares, «6 más»). */
const SHOWN_TYPES = 2;

/** The toolbar of the map (Mapa), one row: the three views, the root they are around, chips for the types and, at the right, the suggestions. */
@Component({
  selector: 'vv-map-controls',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiMenu, KiMenuItem, KiSwitch, MapPicker, Segments],
  templateUrl: './controls.html',
  styleUrl: './controls.css',
})
export class MapControls {
  readonly view = input.required<MapView>();
  readonly mode = input.required<MapMode>();
  /** The root «Alrededor de» is around, when there is one. */
  readonly centre = input<RootSummary | null>(null);
  readonly roots = input<readonly RootSummary[]>([]);
  readonly groupOption = input<MapGroup>();
  readonly filters = input.required<ReadonlyMap<string, boolean>>();
  readonly suggestions = input.required<boolean>();
  /** The types the drawing holds a root of: a chip whose type has none drawn is not shown as active (fix pass T16). */
  readonly drawn = input<ReadonlySet<string>>(new Set());
  /** Whether the author has put some node in place: «Reordenar» lets the links place them all again. */
  readonly pinned = input(false);
  readonly reorder = output<void>();
  readonly modeChosen = output<MapMode>();
  readonly centreChosen = output<string>();
  readonly scope = output<string>();
  readonly typeToggled = output<string>();
  readonly suggestionsToggled = output<void>();
  protected readonly copy = es.maps;
  protected readonly initials = initials;
  protected readonly chapterWord = computed(() => {
    const level = this.view().groupLevel;
    return level ? fill(agree(this.copy.oneOf, level.gender), { level: level.noun }) : this.copy.chapter;
  });
  protected readonly modes = computed((): readonly Segment<MapMode>[] => [
    { value: 'around', label: this.copy.around },
    { value: 'chapter', label: this.chapterWord(), disabled: !this.groupOption() },
    { value: 'all', label: this.copy.all },
  ]);
  /** The types as chips: those drawn as nodes first (people, places…); relations, which are lines, wait in «N más». */
  private readonly orderedTypes = computed(() => [...this.view().types].sort((a, b) => Number(a.relation) - Number(b.relation)));
  protected readonly shownTypes = computed(() => this.orderedTypes().slice(0, SHOWN_TYPES));
  protected readonly moreTypes = computed(() => this.orderedTypes().slice(SHOWN_TYPES));
  /** Whether the root the map is around is a person, drawn with initials; anything else shows its type's icon. */
  protected readonly centreIcon = computed(() => {
    const centre = this.centre();
    const kind = this.view().types.find((type) => type.id === centre?.typeId);
    return kind && !kind.relationMember ? kind.icon : null;
  });
  protected readonly moreLabel = computed(() => fill(this.copy.more, { count: String(this.moreTypes().length) }));

  protected pickCentre(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    if (value) this.centreChosen.emit(value);
  }

  /** A type the author has on whose roots none is drawn (no place around her): the chip says so and looks off. */
  protected none(kind: RootType): boolean {
    return this.checked(kind) && !this.drawn().has(kind.id);
  }

  protected checked(kind: RootType): boolean {
    return typeShown(kind, this.filters(), this.view().groupId !== null);
  }
}
