import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { discoveries as copy } from '../../../copy/discoveries';

export interface Traced {
  readonly at: number;
  readonly part: string;
  readonly says: string;
  readonly sentence: string;
}

/** Where a thing to learn is named, explained and used, with its sentences (board LibreSabe). */
@Component({
  selector: 'vv-discovery-trail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <section>
      @for (one of trail(); track $index) {
        <div class="item">
          <button type="button" class="link part" (click)="part.emit(one.at)">{{ one.part }}</button>
          <span><b>{{ one.says }}</b>@if (one.sentence) {<q>{{ one.sentence }}</q>}</span>
        </div>
      }
    </section>
    @if (todo()) {
      <section>
        <h3>{{ copy.whatToDo }}</h3>
        <p>{{ todo() }}</p>
      </section>
    }
  `,
  styleUrl: './panel.css',
  host: { style: 'display: contents' },
})
export class DiscoveryTrail {
  readonly trail = input.required<readonly Traced[]>();
  readonly todo = input('');
  readonly part = output<number>();
  protected readonly copy = copy;
}
