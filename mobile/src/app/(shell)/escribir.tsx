import { useLocalSearchParams } from 'expo-router';

import { Write } from '../../screens/Write';

export default function Escribir() {
  const { work, part, title, proof, focus, panel, spell, ask, apply, draft } = useLocalSearchParams<{ work: string; part: string; title?: string; proof?: string; focus?: string; panel?: string; spell?: string; ask?: string; apply?: string; draft?: string }>();
  return <Write spell={spell} work={work ?? ''} part={part} title={title} proof={proof === 'save' || proof === 'spelling' || proof === 'rotate' ? proof : proof === '1' || proof === 'editor' ? 'editor' : undefined} focus={focus === '1'} panel={panel === 'comments' || panel === 'check' || panel === 'mention' || panel === 'close' || panel === 'chat' || panel === 'draft' ? panel : undefined} asks={{ ask, apply: apply === '1', draft }} />;
}
