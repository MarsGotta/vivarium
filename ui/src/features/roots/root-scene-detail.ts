import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TogetherMember, TogetherPart, TogetherScene } from '../../engine/bindings';
import { sceneLabelOf } from '../../rules/roots/together';

/** What the author says about one of the two in a scene: they are there, they are not, or the text decides again. */
export interface SaidChoice {
  readonly member: string;
  readonly said: boolean | null;
}

/** One thing she can say about a member of the pair in a scene: the words and what they mean. */
interface Say {
  readonly label: string;
  /** What assistive technology says: the name of the person is in it, so the short label does not repeat it on screen. */
  readonly named: string;
  readonly choice: SaidChoice;
}

/** A member of the pair in the scene: why the text puts them there, and what she can say about it. */
interface Who {
  readonly id: string;
  readonly name: string;
  readonly why: string;
  readonly says: readonly Say[];
}

/**
 * The detail of one scene of a relationship (Relacion's rows lead to it): what names it, where it is, who tells it, who is in it
 * and why, and the correction of who is there, scene by scene. What she says is written in the scene's marker by the caller; the
 * text itself is never touched.
 */
@Component({
  selector: 'vv-scene-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    <div class="scene-detail" role="group" [attr.aria-label]="heading()">
      <p class="detail-head">
        <span class="detail-title">{{ heading() }}</span>
        <span class="vv-meta">{{ where() }}</span>
      </p>
      @for (who of members_(); track who.id) {
        <div class="detail-who">
          <span class="detail-name">{{ who.name }}</span>
          <span class="vv-meta detail-why">{{ who.why }}</span>
          <span class="detail-says">
            @for (say of who.says; track say.label) {
              <ki-button variant="quaternary" size="xs" [attr.aria-label]="say.named" (click)="chosen.emit(say.choice)">{{ say.label }}</ki-button>
            }
          </span>
        </div>
      }
      <p class="detail-open">
        <button type="button" class="detail-link" [attr.aria-label]="openLabel()" (click)="opened.emit()">{{ copy.openScene }}</button>
      </p>
    </div>
  `,
  styleUrl: './root-scene-detail.css',
})
export class SceneDetail {
  readonly part = input.required<TogetherPart>();
  readonly scene = input.required<TogetherScene>();
  readonly members = input.required<readonly TogetherMember[]>();
  readonly chosen = output<SaidChoice>();
  readonly opened = output<void>();
  protected readonly copy = es.together;
  private readonly said = es.together.said;

  protected readonly heading = computed(() => this.scene().title ?? sceneLabelOf(this.scene(), this.copy));

  /** «8 · Aida (III) · Esc. 2 · narra Aida»: where it is in the work, which scene, and who tells it. */
  protected readonly where = computed(() => {
    const scene = this.scene();
    const parts = [this.part().short, sceneLabelOf(scene, this.copy)];
    if (scene.narrator) parts.push(fill(this.copy.presence.narrates, { name: scene.narrator }));
    if (scene.talk) parts.push(this.copy.talk);
    return parts.join(' · ');
  });

  protected readonly members_ = computed<Who[]>(() => {
    const names = new Map(this.members().map((member) => [member.id, member.name]));
    return this.scene().reasons.map((reason) => {
      const name = names.get(reason.member) ?? reason.member;
      const say = (short: string, long: string, said: boolean | null): Say => ({ label: short, named: fill(long, { name }), choice: { member: reason.member, said } });
      return {
        id: reason.member,
        name,
        why: reason.said === false ? this.copy.role.excluded : reason.why.map((item) => this.copy.role[item]).join(' · '),
        says: [
          ...(reason.said === false ? [say(this.copy.saysThere, this.said.there, true)] : [say(this.copy.saysNot, this.said.notThere, false)]),
          ...(reason.said === null ? [] : [say(this.copy.saysUndo, this.said.undo, null)]),
        ],
      };
    });
  });

  protected openLabel(): string {
    return fill(this.copy.open, { location: this.part().location, number: String(this.scene().number) });
  }
}
