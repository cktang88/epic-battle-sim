import test from 'node:test';
import assert from 'node:assert/strict';
import { PlaybackClock } from '../playback.js';

for (const speed of [1, 10, 60, 100, 300, 1200]) {
  test(`${speed}× stays independent of display refresh`, () => {
    for (const fps of [24, 30, 59, 60, 90, 120, 144]) {
      const clock = new PlaybackClock(2);
      let ticks = 0;
      for (let i = 0; i < 10 * fps; i++) {
        clock.accrue(1000 / fps, speed);
        ticks += clock.take();
        assert.equal(ticks, Math.floor((i + 1) * speed / fps / 2), `${fps} Hz at frame ${i}`);
      }
    }
  });
}

test('jitter, a speed change and waiting on a busy engine preserve the remainder', () => {
  const clock = new PlaybackClock(2);
  clock.accrue(19, 60);
  assert.equal(clock.take(), 0);
  clock.accrue(32, 60);
  assert.equal(clock.take(), 1);
  clock.accrue(12, 100);
  clock.accrue(25, 100);
  assert.equal(clock.take(), 2);
  assert.ok(Math.abs(clock.pending - 0.76) < 1e-8);
});

test('large stalls leave finite work, with no reverse or phantom ticks', () => {
  const clock = new PlaybackClock(2);
  clock.accrue(30000, 1200);
  assert.equal(clock.take(), 60);
  clock.accrue(-10, 60);
  assert.equal(clock.take(), 0);
});
