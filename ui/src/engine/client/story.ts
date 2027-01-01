// What the story holds: the graph, the maps, the chronology, the discoveries, the metrics and the health.
import { call, listen } from '../call';
import type {
  ArchivedReceipt,
  AsideChange,
  Discoveries,
  DiscoveryChange,
  DiscoveryReceipt,
  FirstMention,
  HealthFinding,
  LinkFile,
  MapPin,
  MapView,
  MentionDraft,
  MentionMark,
  MentionParagraph,
  MetricsDraft,
  PresenceChoice,
  PresencePreview,
  PresenceProposal,
  PresenceScope,
  PreviewRoot,
  RelationScenes,
  ReviewStage,
  RootMentions,
  RootMoments,
  SceneSuggestions,
  StoryFunctions,
  StorySetups,
  StoryWarning,
  Timeline,
  Understanding,
  WhereWeAreView,
  WhoKnows,
  WorkMetrics,
  WorkViews,
} from '../bindings';

export const story = {
  // «Quién sabe qué».
  whoKnows: (workId: string, through: string | null, drafts: boolean) => call<WhoKnows>('who_knows', { workId, through, drafts }),
  /** Every file of the space with a link to a file or a heading that is not there. */
  brokenLinks: () => call<LinkFile[]>('broken_links'),
  // «Dónde estamos» as its view draws it, every day on the author's own clock. Nothing is written.
  whereWeAreView: (workId: string) => call<WhereWeAreView>('where_we_are_view', { workId }),
  workMap: (workId: string, group: string | null, current: string | null) => call<MapView>('work_map', { workId, group, current }),
  // The nodes the author moved on the map (kept in `.vivarium/map-pins.json`), and «Reordenar», which clears them.
  mapPins: (workId: string) => call<MapPin[]>('map_pins', { workId }),
  pinMapNode: (workId: string, rootId: string, x: number, y: number) => call<MapPin[]>('pin_map_node', { workId, rootId, x, y }),
  // Notes the bring-in kept in the archive whose type the kit has now: brought in as roots, or the proposal declined.
  bringArchivedRoots: (workId: string, fingerprint: string) => call<ArchivedReceipt>('bring_archived_roots', { workId, fingerprint }),
  declineArchivedRoots: (workId: string, fingerprint: string) => call<void>('decline_archived_roots', { workId, fingerprint }),
  clearMapPins: (workId: string) => call<void>('clear_map_pins', { workId }),
  // What the author says about a character in one scene: there, not there, or (null) the names decide.
  setScenePresence: (workId: string, at: { readonly branchId: string; readonly scene: number }, root: string, said: boolean | null) =>
    call<void>('set_scene_presence', { workId, branchId: at.branchId, scene: at.scene, root, said }),
  workTimeline: (workId: string, group: string | null, current: string | null) => call<Timeline>('work_timeline', { workId, group, current }),
  // Puts an event whose words do not place it before another event (or last), writing its order in its own file.
  arrangeEvent: (workId: string, eventId: string, base: string, before: string | null) => call<Timeline>('arrange_event', { workId, eventId, base, before }),
  branchMentions: (workId: string, branchId: string, paragraphs: readonly MentionParagraph[]) =>
    call<MentionMark[]>('branch_mentions', { workId, branchId, paragraphs }),
  mentionPreview: (workId: string, rootId: string) => call<PreviewRoot>('mention_preview', { workId, rootId }),
  discoveries: (workId: string) => call<Discoveries>('discoveries', { workId }),
  changeDiscovery: (workId: string, rootId: string, change: DiscoveryChange) =>
    call<DiscoveryReceipt>('change_discovery', { workId, rootId, change }),
  setMetricsAside: (workId: string, change: AsideChange) => call<void>('set_metrics_aside', { workId, change }),
  workMetrics: (workId: string, draft: MetricsDraft | null): Promise<WorkMetrics> => call<WorkMetrics>('work_metrics', { workId, draft }),
  projectHealth: (workId: string): Promise<HealthFinding[]> => call<HealthFinding[]>('project_health', { workId }),
  rebuildIndex: (workId: string) => call<void>('rebuild_index', { workId }),
  resolveAlias: (workId: string, alias: string, keep: string) => call<void>('resolve_alias', { workId, alias, keep }),
  dropAlias: (workId: string, alias: string) => call<void>('drop_alias', { workId, alias }),
  keepAlias: (workId: string, alias: string) => call<void>('keep_alias', { workId, alias }),
  recoverFile: (workId: string, path: string) => call<void>('recover_file', { workId, path }),
  rootMentions: (workId: string, rootId: string, draft: MentionDraft | null = null) =>
    call<RootMentions>('root_mentions', { workId, rootId, draft }),
  relationScenes: (workId: string, rootId: string) => call<RelationScenes>('relation_scenes', { workId, rootId }),
  dismissMention: (workId: string, branchId: string, revision: string, mark: MentionMark) =>
    call<void>('dismiss_mention', { workId, branchId, revision, mark }),
  /** What each character moves part by part, the arcs the story announced and the warnings from both. */
  storyFunctions: (workId: string) => call<StoryFunctions>('story_functions', { workId }),
  /** The setups the story planted and has not paid, and the payoffs nothing planted. */
  storySetups: (workId: string) => call<StorySetups>('story_setups', { workId }),
  /** What a check of who is present would read, before it starts. Nothing is asked of the AI. */
  presencePreview: (workId: string, scope: PresenceScope) => call<PresencePreview>('presence_preview', { workId, scope }),
  /** Asks the fast model who is present in the scenes of a relationship or a part, and waits for it. */
  checkPresence: (workId: string, scope: PresenceScope) => call<ReviewStage>('check_presence', { workId, scope }),
  /** Stops the check that is running. */
  stopPresence: () => call<void>('stop_presence'),
  /** What the AI proposed of who is present and the author has not decided. */
  presenceProposals: (workId: string, scope: PresenceScope | null) => call<PresenceProposal[]>('presence_proposals', { workId, scope }),
  /** The author accepts a proposal: the character is present in the scene from now on. */
  acceptPresence: (workId: string, choice: PresenceChoice) => call<void>('accept_presence', { workId, choice }),
  /** The author sets a proposal aside; it is not offered again for the same text. */
  dismissPresence: (workId: string, choice: PresenceChoice) => call<void>('dismiss_presence', { workId, choice }),
  /** What the part's scenes do not agree about in the story's time and in who knows what. */
  storyWarnings: (workId: string, branchId: string) => call<StoryWarning[]>('story_warnings', { workId, branchId }),
  /** The places and the characters a scene's prose names. */
  sceneSuggestions: (workId: string, branchId: string, scene: number) =>
    call<SceneSuggestions>('scene_suggestions', { workId, branchId, scene }),
  /** The views of «Vistas» that have something to show, and what the work remembers of them on this Mac. */
  workViews: (workId: string) => call<WorkViews>('work_views', { workId }),
  /** Keeps whether «Vistas» stands open (`null` leaves it), and that the view that appeared was told. */
  rememberRoute: (workId: string, route: boolean) => call<void>('remember_route', { workId, route }),
  rememberViews: (workId: string, open: boolean | null, told: boolean) => call<void>('remember_views', { workId, open, told }),
  /** What the words of a moment are understood to say, for a property that holds one; nothing for any other. */
  understandDate: (workId: string, key: string, text: string) => call<Understanding | null>('understand_date', { workId, key, text }),
  /** What the roots of a work say of the months, all at once, with what each moment is understood to say. */
  rootMoments: (workId: string) => call<RootMoments>('root_moments', { workId }),
  /** Where each root is first named, reading the work once. */
  firstMentions: (workId: string) => call<FirstMention[]>('first_mentions', { workId }),
  /** What the health, the metrics and the story's checks are read from changed on disk, whoever changed it. */
  onReadingsChanged: (handler: (workId: string) => void): Promise<() => void> =>
    listen<string>('readings-changed', (event) => handler(event.payload)),
  onMentionRulesChanged: (handler: (workId: string) => void): Promise<() => void> =>
    listen<string>('mention-rules-changed', (event) => handler(event.payload)),
  onGraphChanged: (handler: (workId: string) => void): Promise<() => void> =>
    listen<string>('graph-changed', (event) => handler(event.payload)),
};
