import { Injectable } from '@angular/core';
import { client } from './client';

/** The engine as the screens use it: one injectable over the typed client. */
@Injectable({ providedIn: 'root' })
export class Engine {
  readonly spellingSettings = client.spellingSettings;
  readonly checkSpelling = client.checkSpelling;
  readonly claudeStatus = client.claudeStatus;
  readonly claudeAuth = client.claudeAuth;
  readonly cancelClaudeAuth = client.cancelClaudeAuth;
  readonly claudeSetup = client.claudeSetup;
  readonly startReview = client.startReview;
  readonly cancelReview = client.cancelReview;
  readonly onReviewProgress = client.onReviewProgress;
  readonly listenSettings = client.listenSettings;
  readonly speechVoices = client.speechVoices;
  readonly speechControl = client.speechControl;
  readonly onSpeech = client.onSpeech;
  readonly spaceStatus = client.spaceStatus;
  readonly confirmClose = client.confirmClose;
  readonly openWork = client.openWork;
  readonly serveWork = client.serveWork;
  readonly resume = client.resume;
  readonly clockNow = client.clockNow;
  readonly closeWork = client.closeWork;
  readonly listRoots = client.listRoots;
  readonly branchMentions = client.branchMentions;
  readonly mentionPreview = client.mentionPreview;
  readonly rootMentions = client.rootMentions;
  readonly dismissMention = client.dismissMention;
  readonly openRoot = client.openRoot;
  readonly previewRoot = client.previewRoot;
  readonly createRoot = client.createRoot;
  readonly saveRoot = client.saveRoot;
  readonly openBranch = client.openBranch;
  readonly peekBranch = client.peekBranch;
  readonly branchComments = client.branchComments;
  readonly commentAction = client.commentAction;
  readonly saveBranch = client.saveBranch;
  readonly copyForPublishing = client.copyForPublishing;
  readonly checkNorm = client.checkNorm;
  readonly fixNorm = client.fixNorm;
  readonly addOptions = client.addOptions;
  readonly addBranch = client.addBranch;
  readonly branchVersions = client.branchVersions;
  readonly versionText = client.versionText;
  readonly restoreVersion = client.restoreVersion;
  readonly onVersionsChanged = client.onVersionsChanged;
  readonly publishInfo = client.publishInfo;
  readonly publishBranch = client.publishBranch;
  readonly onMentionRulesChanged = client.onMentionRulesChanged;
  readonly onBranchChangedOutside = client.onBranchChangedOutside;
  readonly onCommentCreated = client.onCommentCreated;
  readonly onCloseRequested = client.onCloseRequested;
}
