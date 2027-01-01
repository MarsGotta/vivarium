// The touch frame of the boards (`vivarium-movil.css`) as React Native pieces: grouped lists, rows, buttons, cards,
// section titles and notes. Sizes and colours are the CSS's, read from the file and not guessed.
import { Children, cloneElement, isValidElement, type ReactElement, type ReactNode } from 'react';
import { Pressable, StyleSheet, Text, useWindowDimensions, View, type StyleProp, type TextStyle, type ViewStyle } from 'react-native';

import type { Font } from '@engine/bindings';

import { PROSE_FONT, PROSE_FONT_ITALIC, PROSE_FONT_MEDIUM, PROSE_FONT_MEDIUM_ITALIC, PROSE_FONT_TITLE } from '../theme/vivarium-theme';
import { usePalette, withAlpha, type Palette } from '../theme/palette';
import { Icon } from './Icon';
import { ByFirstLine } from './first-line';

/** From this size up a title takes the cut for large letters, as the Mac's letter does by itself. */
const LARGE = 22;

/** Literata: 500 for a title, which says its size when it is a large one, and 400 for running prose. */
export const prose = (medium = true, size = 0): TextStyle => ({ fontFamily: !medium ? PROSE_FONT : size < LARGE ? PROSE_FONT_MEDIUM : PROSE_FONT_TITLE });

/** Literata in italic, at the weight `prose` would give. */
export const proseItalic = (medium = true): TextStyle => ({ fontFamily: medium ? PROSE_FONT_MEDIUM_ITALIC : PROSE_FONT_ITALIC });

/** The face of the letter she chose in Ajustes; the system's needs none named. */
export const faceOf = (font: Font): TextStyle => (font === 'literata' ? { fontFamily: PROSE_FONT } : font === 'georgia' ? { fontFamily: 'Georgia' } : {});

/** `.vm-sec`: the small capitals above a group; `more` is the quiet action at its end, which acts when `onMore` is given. */
export function Sec({ children, more, onMore, first, testID }: { children: ReactNode; more?: string; onMore?: () => void; first?: boolean; testID?: string }) {
  const p = usePalette();
  return (
    <View style={{ marginTop: first ? 4 : 18, marginHorizontal: 4, marginBottom: 6, flexDirection: 'row', alignItems: 'center', gap: 6 }}>
      <Text style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, color: p.ink3, textTransform: 'uppercase', letterSpacing: 0.26 }}>{children}</Text>
      {more ? (
        <Pressable
          testID={testID}
          accessibilityRole={onMore ? 'button' : undefined}
          accessibilityLabel={more}
          accessibilityState={{ disabled: !onMore }}
          disabled={!onMore}
          onPress={onMore}
          hitSlop={{ top: 13, bottom: 13, left: 10, right: 4 }}
          style={{ marginLeft: 'auto' }}
        >
          <Text style={{ fontSize: 14, lineHeight: 18, color: p.moss }}>{more}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

/** `.vm-foot`. */
export function Foot({ children, style }: { children: ReactNode; style?: StyleProp<TextStyle> }) {
  const p = usePalette();
  return <Text style={[{ marginTop: 6, marginHorizontal: 16, fontSize: 13, lineHeight: 18, color: p.ink3 }, style]}>{children}</Text>;
}

/** `.vm-group`: rows on a raised sheet with 12 points of radius. */
/** `oneOf` names a group she picks one row of: its rows say which is `checked`. */
export function Group({ children, style, testID, ring, oneOf }: { children: ReactNode; style?: StyleProp<ViewStyle>; testID?: string; ring?: boolean; oneOf?: string }) {
  const p = usePalette();
  const items = Children.toArray(children).filter(isValidElement) as ReactElement<RowProps>[];
  return (
    <View testID={testID} accessibilityRole={oneOf ? 'radiogroup' : undefined} accessibilityLabel={oneOf} style={[{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden', boxShadow: ring ? `0 0 0 1px ${p.line}` : undefined }, style]}>
      {items.map((item, index) => {
        const before = items[index - 1];
        // A line starts under the text of the row above it: 52 points in when that row has an icon, 16 otherwise.
        const separator = index === 0 ? undefined : before?.props.icon ? 52 : 16;
        return cloneElement(item, { separator, key: item.key ?? index });
      })}
    </View>
  );
}

export interface RowProps {
  readonly icon?: string;
  /** `.vm-row[data-ind]`: how far a branch sits inside another, 1 or 2. */
  readonly indent?: 1 | 2;
  readonly current?: boolean;
  /** A row of one to choose among a few: told as a radio button, on or off. */
  readonly checked?: boolean;
  readonly strong?: boolean;
  readonly title: string;
  /** The title drawn in its own face: a font's name in that font, as the desktop's Apariencia draws it. */
  readonly titleStyle?: TextStyle;
  readonly detail?: string;
  /** The detail cut to this many lines. */
  readonly detailLines?: number;
  /** `.vm-r`: the quiet word on the right. */
  readonly meta?: string;
  /** A small glyph before that word. */
  readonly metaIcon?: string | undefined;
  readonly chevron?: 'right' | 'down';
  /** A row that is drawn dimmed and cannot be pressed. */
  readonly dimmed?: boolean;
  readonly warn?: boolean;
  readonly leading?: ReactNode;
  readonly trailing?: ReactNode;
  readonly onPress?: () => void;
  readonly onLongPress?: () => void;
  readonly separator?: number | undefined;
  readonly testID?: string;
}

/** Over this size of the system's text, what a row says at its right goes under its title, so that neither is cut. */
const STACKED = 1.6;

/** A row's title: two lines at the usual sizes; with larger text all it needs, and a single word shrinks rather than break. */
function RowTitle({ title, stacked, style }: { title: string; stacked: boolean; style: StyleProp<TextStyle> }) {
  const word = stacked && !title.includes(' ');
  return (
    <Text numberOfLines={word ? 1 : stacked ? undefined : 2} adjustsFontSizeToFit={word} style={style}>
      {title}
    </Text>
  );
}

/** `.vm-row`: 44 points tall at the least, 17 points of text, an icon in moss, a word and a chevron on the right. */
export function Row(props: RowProps) {
  const p = usePalette();
  const stacked = useWindowDimensions().fontScale > STACKED;
  const { icon, indent, current, strong, title, titleStyle, detail, meta, chevron, dimmed, warn, leading, trailing, onPress, onLongPress, separator, testID, metaIcon, detailLines } = props;
  const left = indent === 2 ? 60 : indent === 1 ? 40 : 16;
  const pressable = onPress !== undefined && !dimmed;
  const radio = props.checked !== undefined;
  return (
    <Pressable
      testID={testID}
      accessibilityRole={radio ? 'radio' : pressable ? 'button' : undefined}
      accessibilityState={radio ? { disabled: !pressable, checked: props.checked } : { disabled: !pressable, selected: current ?? false }}
      accessibilityLabel={[title, detail, meta].filter(Boolean).join(', ')}
      disabled={!pressable}
      onPress={onPress}
      onLongPress={onLongPress}
      style={({ pressed }) => [
        {
          minHeight: 44,
          paddingVertical: 10,
          paddingLeft: left,
          paddingRight: 16,
          flexDirection: 'row',
          alignItems: 'center',
          gap: 12,
          backgroundColor: current ? p.mossTint : pressed ? p.sunk : 'transparent',
          opacity: dimmed ? 0.4 : 1,
        },
      ]}
    >
      {separator !== undefined ? (
        <View style={{ position: 'absolute', top: 0, left: separator, right: 0, height: 1, backgroundColor: p.line }} />
      ) : null}
      {icon ? (
        <ByFirstLine line={22}>
          <Icon name={icon} size={22} color={p.moss} />
        </ByFirstLine>
      ) : null}
      {leading ? <ByFirstLine line={22}>{leading}</ByFirstLine> : null}
      <View style={{ flexShrink: 1, flexGrow: 1 }}>
        <RowTitle title={title} stacked={stacked} style={[{ fontSize: indent ? 15 : 17, lineHeight: 22, color: p.ink, fontWeight: strong ? '600' : '400' }, titleStyle]} />
        {detail ? <Text numberOfLines={detailLines} style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{detail}</Text> : null}
        {meta && stacked ? <Text style={{ fontSize: 15, color: p.ink3 }}>{meta}</Text> : null}
      </View>
      {meta || chevron || trailing || warn ? (
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          {warn ? <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p.warn }} /> : null}
          {metaIcon ? <Icon name={metaIcon} size={16} color={p.ink3} /> : null}
          {meta && !stacked ? <Text style={{ fontSize: 15, color: p.ink3 }}>{meta}</Text> : null}
          {trailing}
          {chevron ? <Icon name={chevron === 'right' ? 'chevron-right' : 'chevron-down'} size={16} color={p.ink4} /> : null}
        </View>
      ) : null}
    </Pressable>
  );
}

export type ButtonVariant = 'primary' | 'secondary' | 'quiet' | 'danger';

/** The look of `.vm-btn`: 50 points tall, or 36 when small; ink fill, sunk fill, moss text, or the fill of what cannot be taken back. `ring` is the ink its wait spins in. */
export function buttonLook(p: Palette, variant: ButtonVariant, small = false) {
  const ink = { primary: p.paper, secondary: p.ink, quiet: p.moss, danger: p.paper }[variant];
  const box: ViewStyle = {
    minHeight: small ? 36 : 50,
    paddingHorizontal: small ? 14 : 20,
    borderRadius: small ? 18 : 12,
    backgroundColor: { primary: p.ink, secondary: p.sunk, quiet: 'transparent', danger: p.del }[variant],
    alignItems: 'center',
    justifyContent: 'center',
    flexDirection: 'row',
    gap: 6,
  };
  const text: TextStyle = { fontSize: small ? 15 : 17, fontWeight: '600', color: ink };
  const ring = ({ primary: 'paper', secondary: 'ink', quiet: 'moss', danger: 'paper' } as const)[variant];
  return { box, text, ink, ring };
}

/** `.vm-btn`: a button whose work ends at once; one that waits is `WaitButton`. */
export function Btn({
  label,
  variant = 'primary',
  small,
  wide,
  onPress,
  disabled,
  testID,
  style,
}: {
  label: string;
  variant?: ButtonVariant;
  small?: boolean;
  wide?: boolean;
  onPress?: () => void;
  disabled?: boolean;
  testID?: string;
  style?: StyleProp<ViewStyle>;
}) {
  const p = usePalette();
  const look = buttonLook(p, variant, small);
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: disabled ?? false }}
      disabled={disabled}
      onPress={onPress}
      // The small one is 36 points to the eye and 44 to the finger.
      hitSlop={small ? 4 : undefined}
      style={[look.box, { alignSelf: wide ? 'stretch' : 'auto' }, style]}
    >
      <Text maxFontSizeMultiplier={small ? 1.4 : undefined} style={look.text}>{label}</Text>
    </Pressable>
  );
}

/** `.vm-card`: a raised sheet with a hairline ring. */
export function Card({ children, style, ring, wash, testID, onPress }: { children: ReactNode; style?: StyleProp<ViewStyle>; ring?: boolean; wash?: boolean; testID?: string; onPress?: () => void }) {
  const p = usePalette();
  const body: ViewStyle = {
    backgroundColor: wash ? p.mossWash : p.raised,
    borderRadius: 12,
    paddingVertical: 14,
    paddingHorizontal: 16,
    boxShadow: ring ? `0 0 0 2px ${p.moss}` : wash ? `0 0 0 1px ${withAlpha(p.mossRgb, 0.16)}` : `0 0 0 1px ${p.line}`,
  };
  if (!onPress) return <View testID={testID} style={[body, style]}>{children}</View>;
  return (
    <Pressable testID={testID} accessibilityRole="button" onPress={onPress} style={[body, style]}>
      {children}
    </Pressable>
  );
}

/** `.vv-eyebrow`. */
export function Eyebrow({ children, color }: { children: ReactNode; color?: string }) {
  const p = usePalette();
  return (
    <Text style={{ fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: color ?? p.ink3 }}>{children}</Text>
  );
}

/** `.vm-ib`: a 44 point icon button. */
export function IconButton({ name, label, onPress, color, disabled, testID }: { name: string; label: string; onPress?: () => void; color?: string; disabled?: boolean; testID?: string }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: disabled ?? !onPress }}
      disabled={disabled ?? !onPress}
      onPress={onPress}
      style={{ width: 44, height: 44, borderRadius: 22, alignItems: 'center', justifyContent: 'center', opacity: disabled ? 0.4 : 1 }}
    >
      <Icon name={name} size={22} color={color ?? p.moss} />
    </Pressable>
  );
}

export const hairline = StyleSheet.hairlineWidth;
