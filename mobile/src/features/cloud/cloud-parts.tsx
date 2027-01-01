// The pieces the screens of the copy share: the fields of another address, what GitHub asks of her, and the sheet that connects.
import type { GithubSignIn } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { whenWords } from '@ui/rules/cloud/cloud';
import { type ReactNode, useState } from 'react';
import { Pressable, Text, TextInput, View, useWindowDimensions } from 'react-native';

import { useCloud, useCloudClock } from './cloud-context';
import { useSpace } from '../../space/space-context';
import { accessWords, type Connect, connectRefusalWords, openGithub, signInToGithub, type Typed, useOpenCode } from './use-connect';
import { onDevice } from './cloud-model';
import { phoneCloud } from '../../copy/cloud-copy';
import { shellFor } from '../../platform/layout';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Btn, type ButtonVariant, Foot, Group, Row, Sec, prose } from '../../ui/kit';
import { Sheet } from '../../ui/sheet';
import { Ring } from '../../ui/waits';
import { ByFirstLine } from '../../ui/first-line';
import { titleCap } from '../../ui/title-cap';

const copy = es.cloud;

/** The iPad draws the steps as a card in the middle, and their buttons on one line. */
const useWide = () => shellFor(useWindowDimensions().width) === 'sidebar';

function Field({ label, help, value, onChange, secret, testID, address }: { label: string; help?: string; value: string; onChange: (text: string) => void; secret?: boolean; testID: string; address?: boolean }) {
  const p = usePalette();
  return (
    <View style={{ marginTop: 10 }}>
      <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink2 }}>{label}</Text>
      <TextInput
        testID={testID}
        accessibilityLabel={label}
        value={value}
        onChangeText={onChange}
        secureTextEntry={secret}
        autoCapitalize="none"
        autoCorrect={false}
        spellCheck={false}
        keyboardType={address ? 'url' : 'default'}
        placeholder={address ? 'https://' : undefined}
        placeholderTextColor={p.ink3}
        style={{ minHeight: 44, marginTop: 4, paddingHorizontal: 12, borderRadius: 8, borderWidth: 1, borderColor: p.line2, backgroundColor: p.raised, fontSize: 17, color: p.ink }}
      />
      {help ? <Text style={{ marginTop: 4, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{help}</Text> : null}
    </View>
  );
}

export function AddressFields({ typed, onType }: { typed: Typed; onType: (part: Partial<Typed>) => void }) {
  const words = copy.connectFlow;
  return (
    <View>
      <Field testID="cloud-address" address label={words.addressLabel} help={words.addressHelp} value={typed.address} onChange={(address) => onType({ address })} />
      <Field testID="cloud-user" label={words.user} value={typed.user} onChange={(user) => onType({ user })} />
      <Field testID="cloud-key" secret label={words.key} help={words.keyHelp} value={typed.key} onChange={(key) => onType({ key })} />
    </View>
  );
}

export function Heading({ children, step }: { children: string; step?: number }) {
  const p = usePalette();
  return (
    <View>
      {step ? <Text style={{ fontSize: 11, fontWeight: '600', textTransform: 'uppercase', color: p.ink3 }}>{fill(copy.connectFlow.step, { n: String(step), total: '3' })}</Text> : null}
      <Text accessibilityRole="header" maxFontSizeMultiplier={titleCap(24)} style={[prose(false, 24), { marginTop: 2, fontSize: 24, lineHeight: 30, color: p.ink }]}>{children}</Text>
    </View>
  );
}

export function Words({ children, testID }: { children: string; testID?: string }) {
  const p = usePalette();
  return <Text testID={testID} style={{ marginTop: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{children}</Text>;
}

const PROBLEMS: Partial<Record<GithubSignIn['type'], { title: string; why: string; again: string }>> = {
  codeExpired: { title: copy.github.expired, why: copy.github.expiredWhy, again: copy.github.another },
  noPermission: { title: copy.github.refused, why: copy.github.refusedWhy, again: copy.github.again },
  offline: { title: copy.refusal.offline, why: '', again: copy.github.again },
  failed: { title: copy.github.refused, why: '', again: copy.github.again },
};

/** The code to type at GitHub, and what stands in its place when it could not be. The button that opens it is the screen's. */
export function GithubCode({ bring, code: shown }: { bring?: boolean; code: ReturnType<typeof useOpenCode> }) {
  const { space } = useSpace();
  const { github, refresh } = useCloud();
  const wide = useWide();
  const words = copy.github;
  const problem = PROBLEMS[github.type];
  if (problem) {
    return (
      <View testID="github-problem">
        <Heading>{problem.title}</Heading>
        {problem.why ? <Words>{problem.why}</Words> : null}
        <Btn wide label={problem.again} onPress={() => void signInToGithub(space, refresh)} testID="github-again" style={{ marginTop: 12 }} />
      </View>
    );
  }
  if (github.type !== 'waiting') return null;
  const steps = [bring ? words.accountBring : words.account, phoneCloud.pasteCode, bring ? words.allowBring : words.allow];
  const told = bring ? phoneCloud.codeCopiesBring : phoneCloud.codeCopies;
  return (
    <View testID="github-code">
      <Words>{wide ? phoneCloud.codeCopiesWide : told}</Words>
      <TheCode code={github.code} framed={bring} kept={shown.kept} onCopy={wide ? shown.keep : undefined} />
      {steps.map((line, at) => (
        <Numbered key={line} at={at + 1} line={line} />
      ))}
      {bring ? null : <Foot style={{ marginHorizontal: 2, marginTop: 10 }}>{words.unseen}</Foot>}
      {shown.opened && !wide ? (
        <>
          <Sec>{words.waiting}</Sec>
          <Words>{phoneCloud.githubWaiting}</Words>
        </>
      ) : null}
    </View>
  );
}

/** «Esperando a GitHub», on the line of the iPad's buttons once she has opened it. */
export function Waiting() {
  const p = usePalette();
  return (
    <View testID="github-waiting" style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
      <Ring label={copy.github.waiting} />
      <Text style={{ fontSize: 13, color: p.ink3 }}>{copy.github.waiting}</Text>
    </View>
  );
}

/** The code in its box: sunk in the card of the steps, white and edged where it lies on the window. On the iPad, «Copiar» beside it. */
function TheCode({ code, framed, kept, onCopy }: { code: string; framed?: boolean; kept: boolean; onCopy?: () => void }) {
  const p = usePalette();
  const wide = useWide();
  const box = framed || !wide ? p.raised : p.sunk;
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'space-between', gap: 12, marginVertical: 16, paddingLeft: 18, paddingRight: 12, paddingVertical: 12, borderRadius: 12, backgroundColor: box, borderWidth: framed && wide ? 1 : 0, borderColor: p.line }}>
      <Text selectable maxFontSizeMultiplier={1.4} style={{ fontFamily: 'Menlo', fontSize: 24, lineHeight: 32, letterSpacing: 2, color: p.ink }}>
        {code}
      </Text>
      {onCopy ? <Btn small variant="secondary" label={kept ? copy.github.copied : copy.github.copy} onPress={onCopy} testID="github-copy" style={framed ? undefined : { backgroundColor: p.raised }} /> : null}
    </View>
  );
}

function Numbered({ at, line }: { at: number; line: string }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 10, paddingVertical: 3, paddingHorizontal: 2 }}>
      <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink3 }}>{`${at}.`}</Text>
      <Text style={{ flex: 1, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{line}</Text>
    </View>
  );
}

/** One of the things to choose among, a card of its own: the chosen one is outlined and tinted (`.cn-o`). */
export function ChoiceCard({ icon, title, detail, chosen, onPress, testID }: { icon: string; title: string; detail: string; chosen: boolean; onPress?: () => void; testID?: string }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityState={{ selected: chosen }}
      accessibilityLabel={`${title}, ${detail}`}
      onPress={onPress}
      style={{ flexDirection: 'row', alignItems: 'center', gap: 12, marginTop: 10, padding: 15, borderRadius: 12, borderWidth: 1, borderColor: chosen ? 'transparent' : p.line2, backgroundColor: chosen ? p.mossWash : p.raised, boxShadow: chosen ? `0 0 0 2px ${p.moss}` : undefined }}
    >
      <ByFirstLine line={23}>
        <Icon name={icon} size={22} color={chosen ? p.moss : p.ink3} />
      </ByFirstLine>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 17, lineHeight: 23, fontWeight: '600', color: p.ink }}>{title}</Text>
        <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{detail}</Text>
      </View>
    </Pressable>
  );
}

export function Bar({ done, total }: { done: number; total: number }) {
  const p = usePalette();
  return (
    <View style={{ marginTop: 14, height: 4, borderRadius: 2, backgroundColor: p.line }}>
      <View style={{ width: `${Math.min(100, Math.round((done / total) * 100))}%`, height: 4, borderRadius: 2, backgroundColor: p.ink }} />
    </View>
  );
}

interface Step {
  readonly label: string;
  readonly onPress: () => void;
  readonly testID?: string;
  readonly disabled?: boolean;
  readonly variant?: ButtonVariant;
}

/**
 * What she can press at a step: across the sheet on the iPhone, one over another with the way out last; on the iPad's card one line,
 * with what is beside it at the left and the way out before the main one at the right.
 */
function StepFoot({ main = [], out, aside }: { main?: readonly Step[]; out?: Step; aside?: ReactNode }) {
  const wide = useWide();
  const button = (step: Step, variant: ButtonVariant) => (
    <Btn key={step.label} wide={!wide} small={wide} variant={step.variant ?? variant} label={step.label} disabled={step.disabled} onPress={step.onPress} testID={step.testID} />
  );
  const mains = main.map((step) => button(step, 'primary'));
  if (!wide) {
    return (
      <View style={{ marginTop: 16, gap: 8 }}>
        {mains}
        {out ? button(out, 'quiet') : null}
      </View>
    );
  }
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'flex-end', gap: 8, marginTop: 20 }}>
      <View style={{ marginRight: 'auto' }}>{aside}</View>
      {out ? button(out, 'quiet') : null}
      {mains}
    </View>
  );
}

function Where({ ctl }: { ctl: Connect }) {
  const words = copy.connectFlow;
  const wide = useWide();
  const [sends, setSends] = useState(false);
  const what = <Btn small variant="quiet" label={copy.sends.title} onPress={() => setSends(true)} testID="cloud-where-sends" style={wide ? undefined : { marginTop: 8, alignSelf: 'flex-start' }} />;
  return (
    <>
      <Heading step={1}>{words.where}</Heading>
      <Words>{words.whereWhy}</Words>
      <View style={{ marginTop: 8 }}>
        {ctl.offersGithub ? <ChoiceCard icon="cloud" title={words.github} detail={words.githubWhy} chosen={ctl.place === 'github'} onPress={() => ctl.choose('github')} testID="cloud-place-github" /> : null}
        <ChoiceCard icon="link-2" title={words.other} detail={words.otherWhy} chosen={ctl.place === 'other'} onPress={() => ctl.choose('other')} testID="cloud-place-other" />
      </View>
      {wide ? null : what}
      {sends ? <SendsSheet onClose={() => setSends(false)} /> : null}
      <StepFoot
        aside={what}
        main={[{ label: words.next, onPress: ctl.next, testID: 'cloud-next' }]}
        out={{ label: words.cancel, onPress: ctl.close, testID: 'cloud-cancel', variant: wide ? 'secondary' : 'quiet' }}
      />
    </>
  );
}

function Address({ ctl }: { ctl: Connect }) {
  const words = copy.connectFlow;
  const refused = connectRefusalWords(ctl.refusal);
  return (
    <>
      <Heading step={2}>{words.address}</Heading>
      <Words>{words.addressWhy}</Words>
      <AddressFields typed={ctl.typed} onType={ctl.type} />
      {refused ? <Words testID="cloud-refusal">{refused}</Words> : null}
      <StepFoot
        main={[{ label: words.connect, disabled: ctl.busy || !ctl.typed.address.trim(), onPress: () => void ctl.connect(), testID: 'cloud-connect-go' }]}
        out={{ label: words.back, onPress: ctl.back, testID: 'cloud-back' }}
      />
    </>
  );
}

function Exists({ ctl }: { ctl: Connect }) {
  const { status } = useCloud();
  const now = useCloudClock();
  const words = copy.existing;
  const found = ctl.found;
  if (!found) return null;
  const from = found.device ? fill(words.from, { device: found.device }) : '';
  const body = fill(found.trees === 1 ? words.one : words.many, { count: String(found.trees), when: whenWords(found.at, now), from });
  return (
    <>
      <Heading>{fill(words.title, { space: status.address?.split('/').pop() ?? 'Vivarium' })}</Heading>
      <Words>{body.replace(phoneCloud.thisMac, phoneCloud.here)}</Words>
      <StepFoot
        main={[
          { label: words.join, disabled: ctl.busy, onPress: () => void ctl.join(), testID: 'cloud-join' },
          { label: words.other, variant: 'secondary', onPress: () => void ctl.another(), testID: 'cloud-another' },
        ]}
      />
    </>
  );
}

function Uploading({ ctl }: { ctl: Connect }) {
  const { status, name } = useCloud();
  const words = copy.connectFlow;
  const wide = useWide();
  const progress = status.state.type === 'catchingUp' ? status.state.progress : null;
  return (
    <>
      <Heading step={3}>{words.uploading}</Heading>
      <Words>{wide ? phoneCloud.uploadingWide : onDevice(words.uploadingWhy, name as 'iPhone')}</Words>
      {progress && progress.total > 0 ? (
        <>
          <Bar done={progress.done} total={progress.total} />
          <Words testID="cloud-progress">{fill(copy.bring.files, { done: String(progress.done), total: String(progress.total) })}</Words>
        </>
      ) : null}
      {wide ? null : <Foot style={{ marginHorizontal: 0, marginTop: 14 }}>{phoneCloud.leaving}</Foot>}
      <StepFoot main={[{ label: words.keepWriting, onPress: ctl.close, testID: 'cloud-keep-writing' }]} />
    </>
  );
}

/** She is in, and Vivarium is not in her account yet, or not in the repository that has the copy's name. */
function NoAccess({ ctl }: { ctl: Connect }) {
  const { space } = useSpace();
  const wide = useWide();
  const steps: readonly Step[] = [
    { label: copy.github.open, onPress: () => void openGithub(space, 'access'), testID: 'github-access' },
    { label: copy.github.again, variant: 'secondary', onPress: () => void ctl.create(), testID: 'cloud-again' },
  ];
  return (
    <>
      <Heading>{copy.github.install}</Heading>
      <Words>{accessWords(ctl.taken)}</Words>
      <StepFoot main={wide ? [...steps].reverse() : steps} />
    </>
  );
}

function NotEmpty({ ctl }: { ctl: Connect }) {
  const label = ctl.place === 'github' ? copy.existing.other : copy.refusal.changeAddress;
  return (
    <>
      <Heading>{copy.refusal.notEmpty}</Heading>
      <Words>{copy.refusal.notEmptyWhy}</Words>
      <StepFoot main={[{ label, onPress: () => void ctl.another(), testID: 'cloud-again' }]} />
    </>
  );
}

function Github({ ctl }: { ctl: Connect }) {
  const refused = connectRefusalWords(ctl.refusal, true);
  const code = useOpenCode();
  const wide = useWide();
  const again = code.opened && wide;
  return (
    <>
      <Heading step={2}>{copy.github.title}</Heading>
      <GithubCode code={code} />
      {refused ? <Words>{refused}</Words> : null}
      <StepFoot
        aside={code.opened ? <Waiting /> : null}
        main={code.code ? [{ label: code.opened ? copy.github.openAgain : copy.github.open, variant: again ? 'secondary' : 'primary', onPress: code.open, testID: 'github-open' }] : []}
        out={{ label: copy.connectFlow.back, onPress: ctl.back, testID: 'cloud-back' }}
      />
    </>
  );
}

const STEPS = { where: Where, address: Address, github: Github, exists: Exists, uploading: Uploading, notEmpty: NotEmpty, noAccess: NoAccess } as const;

export function ConnectSheet({ ctl }: { ctl: Connect }) {
  if (!ctl.step) return null;
  const Step = STEPS[ctl.step];
  return (
    <Sheet onClose={ctl.close} testID="connect-sheet" window dialog={480}>
      <Step ctl={ctl} />
    </Sheet>
  );
}

/** «Qué se sube», said before anything goes. */
export function SendsSheet({ onClose }: { onClose: () => void }) {
  const { name, github } = useCloud();
  const words = copy.sends;
  return (
    <Sheet onClose={onClose} testID="sends-sheet" window dialog={440}>
      <Heading>{words.title}</Heading>
      <Sec>{words.sent}</Sec>
      <Group ring>
        {[words.trees, words.voice, words.talk, words.record].map((line) => (
          <Row key={line} icon="check" title={line} />
        ))}
      </Group>
      <Sec>{words.stays}</Sec>
      <Group ring>
        {[words.big, words.folders].map((line) => (
          <Row key={line} icon="minus" title={onDevice(line, name as 'iPhone')} />
        ))}
      </Group>
      {github.type !== 'unavailable' ? <Foot>{copy.github.policy}</Foot> : null}
      <Btn wide label={words.ok} onPress={onClose} style={{ marginTop: 14 }} />
    </Sheet>
  );
}
