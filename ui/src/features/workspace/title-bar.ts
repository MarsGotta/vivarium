import { ChangeDetectionStrategy, Component, computed, inject, input, output, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { CycleActions } from './cycle-actions';
import { DocumentModes } from './document-modes';
import { PlaceMore } from './place-more';
import { TitleTrail } from './title-trail';
import { TitleViews } from './title-views';

/**
 * The title bar, as PropBarra.dc.html draws it: the window's controls, the lateral's toggle, back and forward, where the
 * author is (the work, then the way to the place), «Mapa» and «Métricas» always, and the actions of what is open, each with its words.
 */
@Component({
  selector: 'vv-title-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CycleActions, DocumentModes, KiButton, KiIcon, KiIconButton, KiTooltip, PlaceMore, TitleTrail, TitleViews],
  templateUrl: './title-bar.html',
  styleUrl: './title-bar.css',
})
export class TitleBar {
  readonly work = input.required<string>();
  /** The way to the place the author is in, from the first level under the work to the place itself. */
  readonly trail = input<readonly string[]>([]);
  readonly viewShown = input<'map' | 'metrics' | null>(null);
  readonly viewChosen = output<'map' | 'metrics'>();
  /** Whether a root's page is open: its bar offers to ask the AI about it. */
  readonly rootActions = input(false);
  /** Whether a document is open (a page of the Árbol, or the practice guide): how it is seen, and asking the AI about it. */
  readonly documentActions = input(false);
  /** Whether a page of the Cuaderno is open: its bar offers «Nueva entrada». */
  readonly notebookActions = input(false);
  /** Whether a part is what is open: a view, a root or the notebook brings none of the part's actions. */
  readonly partActions = input(true);
  readonly navigatorShown = input(true);
  readonly panelShown = input(true);
  readonly canForward = input(false);
  readonly toggleNavigator = output<void>();
  readonly togglePanel = output<void>();
  readonly openCycleClose = output<void>();
  /** The work level: back to the work's editor. */
  readonly workOpened = output<void>();
  /** «Atrás»: the screen the author was on, or up one level of the trail. */
  readonly back = output<void>();
  /** «Adelante»: the screen «Atrás» came from. */
  readonly forward = output<void>();
  readonly askAi = output<void>();
  readonly newEntry = output<void>();
  readonly openPublish = output<void>();
  readonly returnToEditor = output<void>();
  /** Whether what is open is not a part, whose «⋯» the cycle's actions hold: the bar ends with a «⋯» of its own then. */
  readonly placeMore = input(false);
  /** «Mostrar en el Finder» of the «⋯» of a place that is not a part. */
  readonly revealPlace = output<void>();
  protected readonly copy = es.titleBar;
  /** A line stands between the views of the work and the actions of the place, when there are both. */
  protected readonly placeActions = computed(() => this.rootActions() || this.documentActions() || this.notebookActions() || this.cycleActions()?.shown() === true);
  private readonly cycleActions = viewChild(CycleActions);
  /** Without an AI, «Preguntar a la IA» waits for one and says how to connect it (E05), as «Revisar» and «Borrador» do. */
  protected readonly connections = inject(ConnectionsStore);
  protected readonly noAi = es.branchMenu.needsAi;
  protected readonly aiTag = es.branchMenu.noAi;
  protected readonly notebookCopy = es.notebook;
}
