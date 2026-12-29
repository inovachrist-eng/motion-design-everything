import { describe, expect, it } from 'vitest';
import { ALIKE, alike, directInput, directScript } from './direct-picture.ts';

describe('pictures of a page without a photo', () => {
  it('refuses a picture that is not the one of a photo, even in one corner', () => {
    expect(alike({ mean: 0.4, tile: 2 })).toBe(true);
    expect(alike({ mean: ALIKE.mean + 0.1, tile: 2 })).toBe(false);
    expect(alike({ mean: 0.4, tile: ALIKE.tile + 0.1 })).toBe(false);
    expect(alike({ mean: Number.NaN, tile: Number.NaN })).toBe(false);
  });
  it('sends the page a script that reads alone', () => {
    for (const over of [false, true]) {
      const code = directScript(1920, 1080, '/picture/a"b', over);
      expect(() => new Function(code)).not.toThrow();
      expect(code).toContain(JSON.stringify('/picture/a"b'));
    }
  });
  it('tells FFmpeg the size and the colours of a JPEG', () => {
    expect(directInput(1280, 720).join(' ')).toBe('-f rawvideo -pix_fmt nv12 -color_range pc -colorspace bt470bg -s 1280x720');
  });
});
