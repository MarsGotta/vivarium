import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { DocumentFrame, type FramedDocument } from './document-frame';

/**
 * Where a document of the work stands in the editor's column (P19): its Vista in place of the text while it is chosen in the
 * bar. The column keeps the text in its editor under it, out of sight.
 */
@Component({
  selector: 'vv-document-place',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DocumentFrame],
  template: `
    @if (shown(); as kind) {
      <vv-document-frame [workId]="workId()" [documentId]="documentId()" [kind]="kind" />
    }
  `,
  styles: ':host { display: contents; }',
})
export class DocumentPlace {
  /** The document whose Vista is shown, or null while its text is. */
  readonly shown = input<FramedDocument | null>(null);
  readonly workId = input<string | null>(null);
  readonly documentId = input('');
}
