// P8, comments-8: what the phone's list of comments says that its rows do not: a cut inside its sentence, and that none is open.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { Text } from 'react-native';
import renderer, { act } from 'react-test-renderer';
import type { CommentCard } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { CommentsBody } from '../src/features/review/comments';
import type { CommentsController } from '../src/features/review/use-review';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import commentsJson from './payloads/review/comments.json';

const [first] = JSON.parse(JSON.stringify(commentsJson)) as CommentCard[];
const card = (over: Partial<CommentCard['comment']>) => ({ ...first!, comment: { ...first!.comment, ...over } });

/** Every word on screen, each `Text` with its own pieces joined. */
function words(cards: readonly CommentCard[]): string {
  const ctl = { cards, readings: [], unread: false, draft: null, active: null, busy: null, trouble: null, load: async () => undefined } as unknown as CommentsController;
  let tree!: renderer.ReactTestRenderer;
  act(
    () =>
      void (tree = renderer.create(
        <KimenThemeProvider theme={selectVivariumTheme} groups={[icon, progress].map(vivariumGroup)}>
          <CommentsBody ctl={ctl} catalogue={null} onRoot={() => undefined} onAsk={async () => false} />
        </KimenThemeProvider>,
      )),
  );
  const read = (node: renderer.ReactTestInstance | string): string => (typeof node === 'string' ? node : node.children.map(read).join(''));
  return tree.root.findAllByType(Text).map(read).join('\n');
}

it('shows a proposal that only cuts inside its sentence, as the Mac does', () => {
  const cut = card({ quote: ' como si lo supiera', proposal: '', prefix: 'Nora asintió', suffix: '. Nora sabía' });
  expect(words([cut])).toContain('Nora asintió como si lo supiera. Nora');
});

it('says that no comment is open once every one is decided, and not while one is', () => {
  expect(words([card({ status: 'accepted' })])).toContain(es.comments.noneOpen);
  expect(words([card({})])).not.toContain(es.comments.noneOpen);
});
