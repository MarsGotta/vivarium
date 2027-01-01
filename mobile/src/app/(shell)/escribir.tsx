import { useLocalSearchParams } from 'expo-router';

import { Write } from '../../features/writing/Write';

export default function Escribir() {
  const { work, part, title, proof, focus, panel, spell, ask, apply, draft, keep, keepAs, step, cover, outputs, show, conversation, asked } = useLocalSearchParams<{ work: string; part: string; title?: string; proof?: string; focus?: string; panel?: string; spell?: string; ask?: string; apply?: string; draft?: string; keep?: string; keepAs?: string; step?: string; cover?: string; outputs?: string; show?: string; conversation?: string; asked?: string }>();
  return <Write spell={spell} work={work ?? ''} part={part} title={title} proof={proof === 'save' || proof === 'spelling' || proof === 'rotate' ? proof : proof === '1' || proof === 'editor' ? 'editor' : undefined} focus={focus === '1'} panel={panel === 'comments' || panel === 'review' || panel === 'mention' || panel === 'insert' || panel === 'publish' || panel === 'versions' || panel === 'close' || panel === 'chat' || panel === 'draft' || panel === 'approve' ? panel : undefined} request={{ asked: asked ?? conversation, show: show === 'approve' || show === 'versions' ? show : undefined, conversation }} asks={{ ask, apply: apply === '1', draft }} opens={{ keep, keepAs, step: step === '1', cover, outputs }} />;
}
