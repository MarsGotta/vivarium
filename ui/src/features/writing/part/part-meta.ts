import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

import { KiBadge, KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { BranchNode, DocumentKind } from '../../../engine/bindings';
import { Waits } from '../../../shared/waits';
import { ApprovalStore } from '../../../state/publishing/approval.store';
import { DocumentMeta } from './document-meta';
import { PlannedDate } from './planned-date';
import { PointOfView } from './point-of-view';
import { PublicationState } from './publication-state';

function placeOf(nodes: readonly BranchNode[], id: string | undefined): string | null {
  const node = nodes.find((one) => one.id === id);
  if (!node?.numberText) return null;
  const up = nodes.find((one) => one.id === node.parentId);
  const outer = up ? `${up.numberText ?? ''} ${up.title ?? up.label}`.trim() : null;
  return [outer, `${node.level.noun} ${node.numberText}`].filter(Boolean).join(es.titleBar.crumbSeparator);
}

/**
 * The line under the title of a part, as Main.dc.html draws it: its state, how long it reads, who narrates and when it is due,
 * in 12 points of the third ink. A published part says the day it came out before how long it reads («dom 13 dic · 14 min de
 * lectura»), as PropEstados draws it. The state is the badge, and a draft is approved from the end of the line (P23); the rest of
 * what changes it lives in «⋯», and its popover hangs from the badge.
 */
@Component({
  selector: 'vv-part-meta',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiIcon, KiIconButton, KiTooltip, DocumentMeta, PlannedDate, PointOfView, PublicationState, Waits],
  template: `
    @if (document(); as kind) {
      <vv-document-meta [kind]="kind" [modified]="modified()" />
    }
    @if (badge(); as word) {
      <ki-badge class="state" size="sm" [tone]="published() !== null ? 'success' : 'neutral'">{{ word }}</ki-badge>
    }
    @if (explained()) {
      <ki-tooltip [label]="copy.helpTip" placement="bottom">
        <ki-icon-button class="help" variant="quaternary" size="xs" [label]="copy.help"><ki-icon name="circle-help" /></ki-icon-button>
      </ki-tooltip>
    }
    @if (published(); as day) {
      <span class="vv-meta published-on">{{ reading() ? day + separator + reading() : day }}</span>
    } @else if (reading(); as line) {
      <span class="vv-meta">{{ line }}</span>
    }
    @if (place(); as line) { <span class="vv-meta">{{ line }}</span> }
    @if (!document() && !note()) {
      <vv-point-of-view [hidden]="chipsHidden() || published() !== null || !told()" />
      <vv-planned-date [hidden]="publishHidden() || !installments()" />
      <vv-publication-state [hidden]="publishHidden() || !installments()" />
      @if (written() && !publishHidden() && (narrative() || installments()) && approval.offered()) {
        <ki-button class="approve" variant="quaternary" size="xs" [waits]="approval.busy()" (click)="approval.approve()"><ki-icon slot="start" name="circle-check" />{{ approve }}</ki-button>
      }
    }
  `,
  styles: `
    :host {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 6px 14px;
      font-size: 12px;
      color: var(--vv-ink-3);
    }

    /* No word of a control or of the reading time breaks in two. */
    :host > * {
      white-space: nowrap;
    }

    .help {
      margin-left: -8px;
    }

    /* The state's popover, opened from «⋯», hangs from the badge. */
    .state {
      anchor-name: --vv-state-control;
    }

    :host [popover] {
      white-space: normal;
    }
  `,
})
export class PartMeta {
  protected readonly narrative = inject(OpenWorkStore).narrative;
  protected readonly told = inject(OpenWorkStore).told;
  /** A day of delivery and a published mark are things of installments. */
  private readonly tree = inject(OpenWorkStore).work;
  protected readonly installments = computed(() => this.tree()?.installments === true);
  private readonly open = inject(EditorSessionStore).current;
  /** Where a text of a work that comes out all together stands: «3 El agua · tema 3.2». */
  protected readonly place = computed(() => (this.narrative() || this.installments() ? null : placeOf(this.tree()?.nodes ?? [], this.open()?.id)));
  /** The document of the work that is open, when it is one: it has a line of its own and none of a part's chips. */
  readonly document = input<DocumentKind | null>(null);
  /** Whether it is an episode's notes: no state, point of view, due day or publication of a part. */
  readonly note = input(false);
  /** When the open document last changed, in seconds. */
  readonly modified = input(0);
  readonly badge = input<string | null>(null);
  /** Whether the state needs its «?»: «Aprobada» is told in a few words beside the badge. */
  readonly explained = input(false);
  /** Whether the part has any text: an empty one is not offered to be approved. */
  readonly written = input(false);
  protected readonly approval = inject(ApprovalStore);
  protected readonly copy = es.state;
  protected readonly approve = es.control.approve;
  /** How long it reads, or nothing while the resume shows. */
  readonly reading = input<string | null>(null);
  readonly chipsHidden = input(false);
  readonly publishHidden = input(false);
  /** The day a published part came out, said short («dom 13 dic»); null for a part that is not published. */
  readonly published = input<string | null>(null);
  protected readonly separator = es.titleBar.crumbSeparator;
}
