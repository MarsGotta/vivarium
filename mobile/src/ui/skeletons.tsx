// The shape of each page while it opens, as the boards «Cargando» draw them: the gaps stand where the words will, so nothing jumps when
// they come. The frame of the page (its bar, its title, its tabs) is the page's own and is there from the start.
import { useEffect, useState, type ReactNode } from 'react';
import { View, type DimensionValue } from 'react-native';

import { usePalette } from '../theme/palette';
import { Gap, Skeleton } from './waits';

/** Draws the gaps first and, once they are on the screen, the page: one that reads the author's folder while it draws holds the app's thread. */
export function AfterPaint({ gaps, children }: { gaps: ReactNode; children: ReactNode }) {
  const [painted, setPainted] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setPainted(true), 0);
    return () => clearTimeout(timer);
  }, []);
  return painted ? children : gaps;
}

/** The one datum a row is still waiting for; the row itself is already there. */
export function DatumGap({ sidebar = false }: { sidebar?: boolean }) {
  return (
    <Skeleton sidebar={sidebar} testID="gap-datum">
      <Gap w={24} h={10} />
    </Skeleton>
  );
}

/** Lines one under another, each of its own length. */
export function Lines({ widths, gap = 14, h }: { widths: readonly DimensionValue[]; gap?: number; h?: number }) {
  return (
    <View style={{ gap }}>
      {widths.map((width, at) => (
        <Gap key={at} w={width} h={h} />
      ))}
    </View>
  );
}

/** `.vm-group` with nothing in it yet: the sheet, and what stands for its rows. */
function Sheet({ children, padded = true }: { children: ReactNode; padded?: boolean }) {
  const p = usePalette();
  return <View style={{ borderRadius: 12, backgroundColor: p.raised, paddingHorizontal: 16, paddingVertical: padded ? 16 : 0 }}>{children}</View>;
}

/** The hairline box of the documents' boards. */
function Outline({ children, flex }: { children: ReactNode; flex?: boolean }) {
  const p = usePalette();
  return <View style={{ flex: flex ? 1 : undefined, padding: 16, gap: 12, borderRadius: 12, borderWidth: 1, borderColor: p.line }}>{children}</View>;
}

const NAMES: readonly DimensionValue[] = ['46%', '62%', '38%', '54%', '42%', '58%', '34%', '50%'];

/** Rows of a list, 44 points each: an icon and a name. */
export function Rows({ count, icon = true }: { count: number; icon?: boolean }) {
  return (
    <Sheet padded={false}>
      {NAMES.slice(0, count).map((width, at) => (
        <View key={at} style={{ height: 44, flexDirection: 'row', alignItems: 'center', gap: 12 }}>
          {icon ? <Gap w={22} h={22} shape="line" /> : null}
          <Gap w={width} />
        </View>
      ))}
    </Sheet>
  );
}

/** Rows of two lines: what it is, and what is known of it. */
function Entries({ widths, dot = false }: { widths: readonly DimensionValue[]; dot?: boolean }) {
  return (
    <Sheet>
      <View style={{ gap: 22 }}>
        {widths.map((width, at) => (
          <View key={at} style={{ flexDirection: 'row', gap: 12 }}>
            {dot ? <Gap w={14} h={14} shape="dot" /> : null}
            <View style={{ flex: 1, gap: 8 }}>
              <Gap w={width} />
              <Gap w={110} h={10} />
            </View>
          </View>
        ))}
      </View>
    </Sheet>
  );
}

/** The small capitals over a group. */
const Heading = ({ first }: { first?: boolean }) => (
  <View style={{ marginTop: first ? 4 : 24, marginBottom: 10, marginHorizontal: 4 }}>
    <Gap w={96} h={10} />
  </View>
);

/** The segmented control of a page that has not been read yet. */
const Tabs = () => <Gap h={32} shape="tag" style={{ marginBottom: 14 }} />;

const STOPS: readonly { name: number; line: DimensionValue }[] = [
  { name: 170, line: '94%' },
  { name: 130, line: '80%' },
  { name: 190, line: '90%' },
  { name: 150, line: '86%' },
  { name: 160, line: '64%' },
  { name: 140, line: '78%' },
  { name: 90, line: '82%' },
  { name: 110, line: '88%' },
];

/** The Escaleta (`iPhoneCargando`): where the work is, and its stops one under another. */
export function OutlineGaps() {
  return (
    <Skeleton testID="gaps-outline">
      <Gap w={250} h={13} style={{ marginTop: 4, marginBottom: 20, marginLeft: 4 }} />
      {STOPS.map((stop, at) => (
        <View key={at} style={{ flexDirection: 'row', gap: 12, marginBottom: 24 }}>
          <Gap w={28} h={28} shape="dot" />
          <View style={{ flex: 1, gap: 9, paddingTop: 6 }}>
            <Gap w={stop.name} h={15} />
            <Gap w={stop.line} />
          </View>
        </View>
      ))}
    </Skeleton>
  );
}

/** The Semilla, the Tono and the guide: a title, unless the page already says it, what matters most in a box, two more and the text. */
export function DocumentGaps({ titled = true }: { titled?: boolean }) {
  return (
    <Skeleton testID="gaps-document">
      <View style={{ paddingTop: 4, gap: 14 }}>
        {titled ? <Gap w={150} h={28} shape="serif" /> : null}
        <Outline>
          <Gap w="60%" h={20} shape="serif" />
          <Lines widths={['100%', '74%']} />
        </Outline>
        <View style={{ flexDirection: 'row', gap: 12 }}>
          {[0, 1].map((at) => (
            <Outline key={at} flex>
              <Lines widths={['60%', '90%']} />
            </Outline>
          ))}
        </View>
        <Lines widths={['88%', '70%', '94%', '52%']} />
      </View>
    </Skeleton>
  );
}

/** Dónde estamos: today first, then the week and what is pending. */
export function TodayGaps() {
  return (
    <Skeleton testID="gaps-today">
      <View style={{ paddingTop: 4, gap: 18 }}>
        <Gap w={190} h={28} shape="serif" />
        <Outline>
          <Gap w={90} h={10} />
          <Gap w="66%" h={20} shape="serif" />
          <Gap w="80%" />
        </Outline>
        <View style={{ flexDirection: 'row', justifyContent: 'space-between' }}>
          {[0, 1, 2, 3, 4, 5, 6].map((day) => (
            <Gap key={day} w={38} h={38} shape="tag" />
          ))}
        </View>
        <Lines widths={['80%', '64%', '72%']} />
      </View>
    </Skeleton>
  );
}

/** Decisiones: the tabs, and each decision with where it stands. */
export function DecisionsGaps() {
  return (
    <Skeleton testID="gaps-decisions">
      <Tabs />
      <Entries widths={['84%', '66%', '78%', '58%', '72%']} />
    </Skeleton>
  );
}

/** Entregas: a month, and its days one under another. */
export function DeliveriesGaps() {
  return (
    <Skeleton testID="gaps-deliveries">
      <Heading first />
      <Sheet>
        <View style={{ gap: 22 }}>
          {(['62%', '48%', '70%', '54%', '60%'] as const).map((width, at) => (
            <View key={at} style={{ flexDirection: 'row', alignItems: 'center', gap: 14 }}>
              <Gap w={34} h={34} shape="tag" />
              <View style={{ flex: 1, gap: 8 }}>
                <Gap w={width} />
                <Gap w={90} h={10} />
              </View>
            </View>
          ))}
        </View>
      </Sheet>
    </Skeleton>
  );
}

/** Métricas: the bars of the roots, and the rhythm of a part. */
export function MetricsGaps() {
  return (
    <Skeleton testID="gaps-metrics">
      <Heading first />
      <Sheet>
        <View style={{ gap: 18 }}>
          {(['88%', '70%', '56%', '44%', '30%'] as const).map((width, at) => (
            <View key={at} style={{ gap: 8 }}>
              <Gap w={90} h={10} />
              <Gap w={width} h={8} />
            </View>
          ))}
        </View>
      </Sheet>
      <Heading />
      <Gap h={132} shape="box" />
    </Skeleton>
  );
}

/** Tu voz: the tabs, and how she writes line by line. */
export function VoiceGaps() {
  return (
    <Skeleton testID="gaps-voice">
      <Tabs />
      <Heading first />
      <Entries widths={['72%', '58%', '80%', '64%']} />
      <Heading />
      <Rows count={2} icon={false} />
    </Skeleton>
  );
}

/** The trees of the library: a cover, its title and where it is. */
export function LibraryGaps({ wide = false }: { wide?: boolean }) {
  return (
    <Skeleton testID="gaps-library">
      <View style={{ flexDirection: wide ? 'row' : 'column', gap: wide ? 14 : 10 }}>
        {(wide ? [0, 1, 2] : [0, 1]).map((at) => (
          <View key={at} style={{ flex: wide ? 1 : undefined }}>
            <Outline>
              <View style={{ flexDirection: 'row', gap: 12 }}>
                <Gap w={44} h={60} shape="tag" />
                <View style={{ flex: 1, gap: 12, paddingTop: 6 }}>
                  <Gap w="70%" h={16} shape="serif" />
                  <Gap w="45%" h={10} />
                </View>
              </View>
            </Outline>
          </View>
        ))}
      </View>
    </Skeleton>
  );
}

/** A root: its face and its name first, then its sheet. */
export function RootGaps() {
  return (
    <Skeleton testID="gaps-root">
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 14, paddingTop: 4, marginBottom: 24 }}>
        <Gap w={64} h={64} shape="dot" />
        <View style={{ flex: 1, gap: 12 }}>
          <Gap w={170} h={22} shape="serif" />
          <Gap w={110} h={10} />
        </View>
      </View>
      <Sheet>
        <View style={{ gap: 20 }}>
          {(['56%', '44%', '62%', '34%', '50%'] as const).map((width, at) => (
            <View key={at} style={{ flexDirection: 'row', gap: 16 }}>
              <Gap w={84} />
              <Gap w={width} />
            </View>
          ))}
        </View>
      </Sheet>
    </Skeleton>
  );
}

const ROOTS: readonly { left: DimensionValue; top: DimensionValue; size: number }[] = [
  { left: '44%', top: '42%', size: 72 },
  { left: '22%', top: '18%', size: 44 },
  { left: '74%', top: '26%', size: 50 },
  { left: '76%', top: '66%', size: 40 },
  { left: '20%', top: '68%', size: 46 },
  { left: '56%', top: '12%', size: 34 },
];

/** The map: the roots in their place, and no lines yet. */
export function MapGaps() {
  return (
    <Skeleton testID="gaps-map">
      <View style={{ height: 480 }}>
        {ROOTS.map((root, at) => (
          <Gap key={at} w={root.size} h={root.size} shape="dot" style={{ position: 'absolute', left: root.left, top: root.top }} />
        ))}
      </View>
    </Skeleton>
  );
}

/** What is told one thing after another: the chronology, and the canon. */
export function ListGaps() {
  return (
    <Skeleton testID="gaps-list">
      <Tabs />
      <Entries widths={['70%', '54%', '76%', '62%', '48%']} dot />
    </Skeleton>
  );
}

/** The world of the work: the search, its views and its types. */
export function RootsGaps() {
  return (
    <Skeleton testID="gaps-roots">
      <Gap h={38} shape="tag" />
      <Heading />
      <Rows count={3} />
      <Heading />
      <Rows count={6} />
    </Skeleton>
  );
}

/** The list of the iPad's sidebar. */
export function SidebarGaps() {
  return (
    <Skeleton sidebar testID="gaps-sidebar" style={{ paddingHorizontal: 10 }}>
      <Gap h={32} shape="tag" />
      <Heading />
      <View style={{ gap: 22 }}>
        {NAMES.map((width, at) => (
          <Gap key={at} w={width} />
        ))}
      </View>
    </Skeleton>
  );
}

/** A part: its title, until that is known, and two paragraphs. Seen only when a very long one opens. */
export function TextGaps({ titled = true }: { titled?: boolean }) {
  return (
    <Skeleton testID="gaps-text" style={{ paddingTop: 8 }}>
      {titled ? <Gap w={170} h={26} shape="serif" style={{ marginBottom: 22 }} /> : null}
      <Lines widths={['100%', '94%', '98%', '60%']} gap={18} h={14} />
      <View style={{ height: 34 }} />
      <Lines widths={['100%', '88%', '40%']} gap={18} h={14} />
    </Skeleton>
  );
}

/** Cards of a list in a review: a label, what it is about and what it says. */
export function CardsGaps() {
  return (
    <Skeleton testID="gaps-cards">
      <Sheet>
        <View style={{ gap: 30 }}>
          {(['86%', '70%', '78%'] as const).map((width, at) => (
            <View key={at} style={{ gap: 12 }}>
              <Gap w={92} h={18} shape="serif" />
              <Lines widths={[width, '54%']} />
            </View>
          ))}
        </View>
      </Sheet>
    </Skeleton>
  );
}

/** What a conversation will say: a few lines where its words will be. */
export function LinesGaps({ widths }: { widths: readonly DimensionValue[] }) {
  return (
    <Skeleton testID="gaps-lines">
      <Lines widths={widths} />
    </Skeleton>
  );
}

/** Rows of a list inside a page that is already there: settings, options, names. */
export function RowsGaps({ count = 4, icon = false, titled = false }: { count?: number; icon?: boolean; titled?: boolean }) {
  return (
    <Skeleton testID="gaps-rows">
      {titled ? <Gap w={190} h={30} shape="serif" style={{ marginTop: 4, marginBottom: 14, marginLeft: 4 }} /> : null}
      <Rows count={count} icon={icon} />
    </Skeleton>
  );
}
