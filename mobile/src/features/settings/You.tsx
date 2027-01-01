// Tú: the author's menu as a tab. On the iPad the same menu is the foot of the sidebar.
import { es, fill } from '@ui/copy/es';
import { barView } from '@ui/rules/cloud/cloud';
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';

import { useCloud } from '../cloud/cloud-context';
import { useSpace } from '../../space/space-context';
import { rowWord } from '../cloud/cloud-model';
import { liveTrees } from '../../space/trees';
import { treesCount, you } from '../../copy/copy';
import { Avatar } from '../../ui/wide';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../../ui/phone';
import { Foot, Group, Row, Sec } from '../../ui/kit';
import { DatumGap } from '../../ui/skeletons';
import { HealthSheet, useHealth } from '../story/Health';

export function You() {
  const { reading, current } = useSpace();
  const author = reading?.author ?? '';
  // `?health=1` opens the sheet of Salud at once: the screenshots' way to it.
  const { health: opened } = useLocalSearchParams<{ health?: string }>();
  const [health, setHealth] = useState(opened === '1');
  const healthRead = useHealth();
  const { rows, meta, failed } = healthRead;
  const { status } = useCloud();
  const cloud = rowWord(status);
  const copyBar = barView(status);
  return (
    <PhoneScreen testID="you">
      <NavBar />
      <LargeTitle>{you.title}</LargeTitle>
      <PhoneBody>
        <Group>
          <Row leading={<Avatar name={author} large />} title={author} detail={current ? fill(you.writingNow, { title: current.title }) : undefined} />
        </Group>
        <Group style={{ marginTop: 20 }}>
          <Row
            icon="library"
            title={es.library.heading}
            meta={reading ? treesCount(liveTrees(reading.works).length) : undefined}
            onPress={() => router.push('/biblioteca')}
            testID="open-library"
          />
          <Row icon={copyBar?.icon ?? 'cloud'} title={es.cloud.title} meta={cloud.word} warn={cloud.warns} onPress={() => router.push('/copia')} testID="open-cloud" />
        </Group>
        <Sec>{you.writing}</Sec>
        <Group>
          <Row icon="feather" title={you.voice} onPress={() => router.push('/voz')} testID="open-voice" />
          <Row icon="target" title={you.guide} onPress={() => router.push({ pathname: '/documento', params: { doc: 'guide' } })} testID="open-guide" />
        </Group>
        <Sec>{you.app}</Sec>
        <Group>
          <Row icon="heart-pulse" title={you.health} meta={meta} trailing={rows || failed ? undefined : <DatumGap />} warn={(rows?.length ?? 0) > 0} onPress={() => setHealth(true)} testID="open-health" />
          <Row icon="settings" title={you.settings} onPress={() => router.push('/ajustes')} testID="open-settings" />
        </Group>
        <Foot>{you.lives}</Foot>
      </PhoneBody>
      <HealthSheet visible={health} onClose={() => setHealth(false)} health={healthRead} />
    </PhoneScreen>
  );
}
