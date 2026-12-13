import { ChangeDetectionStrategy, Component, computed, inject, resource, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { PresenceScope, TogetherPart, TogetherScene, TogetherWhy } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { RootStore } from '../../state/root.store';
import { PresenceCheck } from '../presence';
import { type SaidChoice, TogetherSaid } from './root-said';
import { WorkStore } from '../../state/work.store';

/** Where a relationship happens: the scenes that name both of its members, part by part. */
@Component({
  selector: 'vv-root-together',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, PresenceCheck, TogetherSaid],
  templateUrl: './root-together.html',
  styleUrl: './root-together.css',
})
export class RootTogether {
  private readonly work = inject(WorkStore);
  protected readonly copy = es.together;
  private readonly engine = inject(Engine);
  protected readonly roots = inject(RootStore);
  /** Asked only for a relationship, once its work and root are open. */
  protected readonly report = resource({
    params: () => {
      const work = this.work.work()?.id;
      const view = this.roots.view();
      return work && view && !view.summary.malformed && this.roots.type()?.relation
        ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => this.engine.relationScenes(params.work, params.root),
  });
  protected readonly data = computed(() => (this.report.hasValue() ? this.report.value() : null));
  protected readonly loading = computed(() => this.report.isLoading());
  protected readonly failed = signal(false);
  /** What the AI check looks at: the parts where one member is present and the other is not. */
  protected readonly scope = computed<PresenceScope | null>(() => {
    const view = this.roots.view();
    return view ? { kind: 'relation', root: view.summary.id } : null;
  });
  protected readonly shown = computed(() => Boolean(this.roots.type()?.relation) && !this.roots.draft());

  protected readonly empty = computed(() => {
    const [first, second] = this.data()?.members ?? [];
    return fill(this.copy.empty, { first: first?.name ?? '', second: second?.name ?? '' });
  });

  protected readonly summary = computed(() => {
    const data = this.data();
    if (!data) return '';
    const scenes = fill(data.scenes === 1 ? this.copy.sceneOne : this.copy.sceneMany, { count: String(data.scenes) });
    if (!data.groups) return fill(this.copy.ungrouped, { scenes });
    const template = data.ungrouped ? this.copy.mixed : this.copy.summary;
    return fill(template, { scenes, groups: String(data.groups), level: data.groups === 1 ? data.noun : data.plural });
  });

  /** A proposal was accepted: the scenes where the pair happens are read again. */
  protected reload(): void {
    this.report.reload();
  }

  protected sceneLabel(scene: TogetherScene): string {
    return fill(this.copy.scene, { number: String(scene.number) });
  }

  /** Why each member counts in a scene, quietly: «Anya Butler: nombre, habla · Elise Zakaria: presente · hablan». */
  protected whys(scene: TogetherScene): string {
    const names = new Map((this.data()?.members ?? []).map((member) => [member.id, member.name]));
    const why: Record<TogetherWhy, string> = this.copy.why;
    const parts = scene.reasons.map((reason) => {
      const name = names.get(reason.member) ?? reason.member;
      return reason.said === false ? `${name}: ${why.excluded}` : `${name}: ${reason.why.map((item) => why[item]).join(', ')}`;
    });
    if (scene.talk) parts.push(this.copy.talk);
    return parts.join(' · ');
  }

  /** Why a scene the author set aside does not count, in words. */
  protected aside(scene: TogetherScene): string {
    const names = new Map((this.data()?.members ?? []).map((member) => [member.id, member.name]));
    const out = scene.reasons.filter((reason) => reason.said === false).map((reason) => names.get(reason.member) ?? reason.member);
    return fill(out.length === 1 ? this.copy.said.setAside : this.copy.said.setAsideMany, { names: out.join(', ') });
  }

  protected saidId(part: TogetherPart, scene: TogetherScene): string {
    return `said-${part.branchId.replace(/[^a-z0-9]/gi, '-')}-${scene.number}`;
  }

  /** What the author chose in a scene's menu is written in the scene's marker, and the scenes are read again. */
  protected async said(part: TogetherPart, scene: TogetherScene, choice: SaidChoice): Promise<void> {
    const workId = this.work.work()?.id;
    if (!workId) return;
    this.failed.set(false);
    try {
      await this.engine.setScenePresence(workId, { branchId: part.branchId, scene: scene.number - 1 }, choice.member, choice.said);
      this.report.reload();
    } catch {
      this.failed.set(true);
    }
  }

  protected sceneName(part: TogetherPart, scene: TogetherScene): string {
    return fill(this.copy.open, { location: part.location, number: String(scene.number) });
  }

  protected open(scene: TogetherScene): void {
    void this.work.openMentionBranch(scene.row);
  }

  protected memberLabel(name: string): string {
    return fill(es.mentions.openNamed, { name });
  }

  protected openMember(id: string): void {
    void this.work.openMentionRoot(id);
  }
}
