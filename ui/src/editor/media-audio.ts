// A quiet row for a sound: a play button, a thin moss track that can be clicked or dragged to seek, and the times in the second ink.
// It stands on the panel colour in both appearances and every text of it reads at 4.5:1. The system's own bar is not used: it is
// loud, and in the light appearance its times are white on grey.
import { es } from '../copy/es';

function made<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  if (className) element.className = className;
  return element;
}

/** Seconds as «m:ss». */
export function clock(seconds: number): string {
  const whole = Number.isFinite(seconds) ? Math.max(0, Math.floor(seconds)) : 0;
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
}

/**
 * The row for the sound at `src`, named `title` for assistive technology. `failed` is called when the file cannot be played, so that the
 * caller can say it is missing; the sound never starts by itself.
 */
export function audioRow(src: string, title: string, failed: () => void): HTMLElement {
  const row = made('div', 'vv-audio');
  row.setAttribute('role', 'group');
  row.setAttribute('aria-label', title);
  const sound = made('audio');
  sound.preload = 'metadata';
  sound.src = src;
  const play = made('button', 'vv-audio-play');
  play.type = 'button';
  play.setAttribute('aria-label', es.media.play);
  const icon = made('ki-icon');
  icon.setAttribute('name', 'play');
  icon.setAttribute('aria-hidden', 'true');
  play.append(icon);
  const track = made('input', 'vv-audio-track');
  track.type = 'range';
  track.min = '0';
  track.max = '1000';
  track.value = '0';
  track.setAttribute('aria-label', es.media.seek);
  const time = made('span', 'vv-audio-time');
  const draw = (): void => {
    const length = Number.isFinite(sound.duration) ? sound.duration : 0;
    const share = length > 0 ? sound.currentTime / length : 0;
    if (document.activeElement !== track || !sound.paused) track.value = String(Math.round(share * 1000));
    track.style.setProperty('--vv-audio-fill', `${Math.round(share * 100)}%`);
    time.textContent = `${clock(sound.currentTime)} / ${clock(length)}`;
  };
  const toggle = (): void => {
    const name = sound.paused ? 'pause' : 'play';
    icon.setAttribute('name', name);
    play.setAttribute('aria-label', name === 'pause' ? es.media.pause : es.media.play);
  };
  play.addEventListener('click', () => void (sound.paused ? sound.play().catch(failed) : sound.pause()));
  track.addEventListener('input', () => {
    if (Number.isFinite(sound.duration)) sound.currentTime = (Number(track.value) / 1000) * sound.duration;
    draw();
  });
  for (const event of ['loadedmetadata', 'timeupdate', 'durationchange', 'seeked']) sound.addEventListener(event, draw);
  for (const event of ['play', 'pause', 'ended']) sound.addEventListener(event, toggle);
  sound.addEventListener('error', failed);
  row.append(play, track, time, sound);
  draw();
  return row;
}
