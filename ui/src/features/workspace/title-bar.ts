import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { CycleActions } from './cycle-actions';

/** The title bar: the system's window controls, the work and where the author is in it, and the cycle's group. */
@Component({
  selector: 'vv-title-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CycleActions, KiButton, KiIcon, KiIconButton, KiTooltip],
  templateUrl: './title-bar.html',
  styleUrl: './title-bar.css',
})
export class TitleBar {
  readonly work = input.required<string>();
  /** The space's name: its folder, as no other name is kept. */
  readonly space = input<string>('');
  readonly crumb = input<string>('');
  /** The whole way to the place, when the crumb shows only its own label. */
  readonly crumbTitle = input<string>('');
  readonly rootOpen = input(false);
  readonly mapOpen = input(false);
  readonly timelineOpen = input(false);
  /** Whether the work's kit has a story time: otherwise the timeline has nothing to show and is left out. */
  readonly storyTime = input(true);
  readonly canonOpen = input(false);
  readonly calendarOpen = input(false);
  readonly metricsOpen = input(false);
  readonly mapToggled = output<void>();
  readonly timelineToggled = output<void>();
  readonly canonToggled = output<void>();
  readonly calendarToggled = output<void>();
  readonly toggleMetrics = output<void>();
  readonly navigatorShown = input(true);
  readonly panelShown = input(true);
  readonly toggleNavigator = output<void>();
  readonly togglePanel = output<void>();
  readonly closingCycle = input(false);
  readonly busy = input(false);
  readonly openCycleClose = output<void>();
  /** The space level: back to the library. */
  readonly closed = output<void>();
  /** The work level: back to the work's editor. */
  readonly workOpened = output<void>();
  /** «Atrás»: the screen the author was on, or up one level of the trail. */
  readonly back = output<void>();
  readonly openPublish = output<void>();
  readonly returnToEditor = output<void>();
  protected readonly mapCopy = es.maps;
  protected readonly timelineCopy = es.timeline;
  protected readonly canonCopy = es.canon;
  protected readonly calendarCopy = es.calendar;
  protected readonly metrics = es.metrics;
  protected readonly copy = es.titleBar;
  protected readonly spaceLabel = computed(() => fill(this.copy.spaceLabel, { space: this.space() }));
}
