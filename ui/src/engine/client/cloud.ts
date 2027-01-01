// The copy in the cloud.
import { call, emit, listen } from '../call';
import type {
  CloudAnswer,
  CloudChangeDetail,
  CloudConnect,
  CloudDay,
  CloudDeletedTree,
  CloudFile,
  CloudOutcome,
  CloudStatus,
  GithubCopies,
  GithubCreate,
  GithubPage,
  GithubSignIn,
} from '../bindings';

export const cloud = {
  /** «Copia en la nube» (P25). */
  cloudStatus: () => call<CloudStatus>('cloud_status'),
  cloudDeviceName: () => call<string>('cloud_device_name'),
  connectCloud: (request: CloudConnect) => call<CloudOutcome>('connect_cloud', { request }),
  findCloudCopy: (request: CloudConnect) => call<CloudOutcome>('find_cloud_copy', { request }),
  bringCloudSpace: (request: CloudConnect) => call<CloudOutcome>('bring_cloud_space', { request }),
  stopBringing: () => call<void>('stop_bringing'),
  catchUpCloud: () => call<void>('catch_up_cloud'),
  disconnectCloud: () => call<CloudStatus>('disconnect_cloud'),
  answerCloudQuestion: (id: string, answer: CloudAnswer) => call<CloudStatus>('answer_cloud_question', { id, answer }),
  undoCloudAnswer: (id: string) => call<CloudStatus>('undo_cloud_answer', { id }),
  cloudChanges: () => call<CloudDay[]>('cloud_changes'),
  cloudChange: (id: string, path: string) => call<CloudChangeDetail>('cloud_change', { id, path }),
  cloudDeletedTrees: () => call<CloudDeletedTree[]>('cloud_deleted_trees'),
  recoverTree: (folder: string) => call<void>('recover_tree', { folder }),
  cloudWouldLose: (workId: string) => call<CloudFile[]>('cloud_would_lose', { workId }),
  moveSpaceOutOfIcloud: (destination: string) => call<void>('move_space_out_of_icloud', { destination }),
  onCloudChanged: (handler: () => void): Promise<() => void> => listen('cloud-changed', () => handler()),
  onCloudArrived: (handler: (device: string, paths: string[]) => void): Promise<() => void> =>
    listen<[string, string[]]>('cloud-arrived', (event) => handler(...event.payload)),
  /** The window of Ajustes asks the main one for the page of the copy. */
  githubSignIn: () => call<GithubSignIn>('github_sign_in'),
  startGithubSignIn: () => call<GithubSignIn>('start_github_sign_in'),
  cancelGithubSignIn: () => call<GithubSignIn>('cancel_github_sign_in'),
  openGithubPage: (page: GithubPage) => call<void>('open_github_page', { page }),
  createGithubCopy: (request: GithubCreate) => call<CloudOutcome>('create_github_copy', { request }),
  githubCopies: () => call<GithubCopies>('github_copies'),
  onGithubSignIn: (handler: (state: GithubSignIn) => void): Promise<() => void> =>
    listen<GithubSignIn>('github-sign-in', (event) => handler(event.payload)),
  openCloudPage: () => emit('open-cloud'),
  onOpenCloudPage: (handler: () => void): Promise<() => void> => listen('open-cloud', () => handler()),
};
