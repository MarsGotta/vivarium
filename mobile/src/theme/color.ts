// Colour maths for deriving Vivarium's native Kimen theme from Kimen's reference theme: parse the CSS colours the token
// data uses, move them between families by lightness and write them back. No dependencies.

export interface Rgba {
  readonly r: number;
  readonly g: number;
  readonly b: number;
  readonly a: number;
}

const HEX = /^#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/i;
const FUNCTION = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)(?:\s*[,/]\s*([\d.]+%?))?\s*\)$/i;

/** Whether a token value is a CSS colour the data writes as a hex or an rgb() string. */
export function isColor(value: unknown): value is string {
  return typeof value === 'string' && (HEX.test(value) || FUNCTION.test(value));
}

/** Reads `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()` and `rgba()`. */
export function parseColor(value: string): Rgba | null {
  const hex = HEX.exec(value);
  if (hex?.[1]) {
    let digits = hex[1];
    if (digits.length <= 4) digits = [...digits].map((digit) => digit + digit).join('');
    const at = (index: number) => parseInt(digits.slice(index, index + 2), 16);
    return { r: at(0), g: at(2), b: at(4), a: digits.length === 8 ? at(6) / 255 : 1 };
  }
  const call = FUNCTION.exec(value);
  if (call) {
    const alpha = call[4];
    const a = alpha === undefined ? 1 : alpha.endsWith('%') ? parseFloat(alpha) / 100 : parseFloat(alpha);
    return { r: Number(call[1]), g: Number(call[2]), b: Number(call[3]), a };
  }
  return null;
}

const two = (channel: number) => Math.round(Math.min(255, Math.max(0, channel))).toString(16).padStart(2, '0');

/** `#rrggbb`, or `#rrggbbaa` when it is not opaque. */
export function formatColor({ r, g, b, a }: Rgba): string {
  const base = `#${two(r)}${two(g)}${two(b)}`;
  return a >= 1 ? base : `${base}${two(a * 255)}`;
}

/** Hue in degrees, saturation and lightness in 0..1. */
export function hsl({ r, g, b }: Rgba): { h: number; s: number; l: number } {
  const [red, green, blue] = [r / 255, g / 255, b / 255] as const;
  const max = Math.max(red, green, blue);
  const min = Math.min(red, green, blue);
  const l = (max + min) / 2;
  const delta = max - min;
  if (delta === 0) return { h: 0, s: 0, l };
  const s = delta / (1 - Math.abs(2 * l - 1));
  let h: number;
  if (max === red) h = ((green - blue) / delta) % 6;
  else if (max === green) h = (blue - red) / delta + 2;
  else h = (red - green) / delta + 4;
  return { h: (h * 60 + 360) % 360, s, l };
}

/** Perceived lightness, 0..1: the rank used to match a colour to its place in another ramp. */
export function luma({ r, g, b }: Rgba): number {
  const linear = (channel: number) => {
    const unit = channel / 255;
    return unit <= 0.04045 ? unit / 12.92 : ((unit + 0.055) / 1.055) ** 2.4;
  };
  const y = 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
  return Math.cbrt(y);
}

/** A point of a ramp: where a colour of the reference theme sits and what it becomes. */
export interface Stop {
  readonly at: number;
  readonly to: Rgba;
}

/** The colour a lightness becomes on a ramp: the nearest stops' colours, mixed by where the lightness falls between them. */
export function onRamp(ramp: readonly Stop[], lightness: number): Rgba {
  const first = ramp[0];
  const last = ramp[ramp.length - 1];
  if (!first || !last) throw new Error('a ramp needs stops');
  if (lightness <= first.at) return first.to;
  if (lightness >= last.at) return last.to;
  for (let index = 1; index < ramp.length; index += 1) {
    const upper = ramp[index];
    const lower = ramp[index - 1];
    if (!upper || !lower || lightness > upper.at) continue;
    const span = upper.at - lower.at;
    const mix = span === 0 ? 0 : (lightness - lower.at) / span;
    const blend = (from: number, to: number) => from + (to - from) * mix;
    return { r: blend(lower.to.r, upper.to.r), g: blend(lower.to.g, upper.to.g), b: blend(lower.to.b, upper.to.b), a: 1 };
  }
  return last.to;
}

/** Sorts stops by where they sit, and keeps the first of two at the same place. */
export function ramp(stops: readonly Stop[]): Stop[] {
  const sorted = [...stops].sort((a, b) => a.at - b.at);
  return sorted.filter((stop, index) => index === 0 || stop.at !== sorted[index - 1]?.at);
}
