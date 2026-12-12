import test from 'node:test';
import assert from 'node:assert/strict';
import { Motion, PlaybackClock } from '../playback.js';
import { rankStep } from '../ranks.js';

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

test('motion uses shortest turns and blends only continuing units, cells and figure runs', () => {
  const row = (...values) => new Float32Array(values);
  const prev = {
    t: 2,
    R: row(2, 3, 6.2, 0, 0, 0, 0, 0, 0, 0, 0, 1, 10, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
    L: row(0, 0, 0, 3, 3, 0, 0, 1, 2, 3, 0, 3, 3, 0, 1, 1),
    E: row(0, 0, 1),
    D: row(12, 5, 0, 1, 2, 0, 13, 5, 0, 1, 2, 0, 23, 8, 0, 1, 3, 0),
  };
  const now = {
    t: 4,
    R: row(6, 7, 0.1, 0, 0, 0, 3, 0, 0, 0, 0, 1, 80, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1),
    L: row(4, 2, 0, 4, 4, 0, 0, 1, 100, 3, 0, 3, 3, 1, 1, 1),
    E: row(0, 1),
    D: row(14, 5, 0, 1, 3, 0, 25, 8, 0, 1, 3, 0),
  };
  const saved = structuredClone([prev, now]);
  const motion = new Motion();
  const display = motion.sample(prev, now, 0.5, 12, 8);
  assert.equal(display.t, 3);
  assert.deepEqual([...display.R.slice(0, 2)], [4, 5]);
  assert.ok(Math.abs(display.R[2] - Math.PI * 2) < 0.02);
  assert.equal(display.R[6], 3);
  assert.equal(display.R[12], 80); // arrival
  assert.equal(display.L[0], 2);
  assert.equal(display.L[8], 100); // changed cell identity
  assert.equal(display.D[0], 14); // owner lost a figure
  assert.equal(display.D[6], 24); // next owner's slots shifted in the packed array
  assert.equal(motion.sample(null, now, 0.5, 12, 8), now);
  assert.equal(motion.sample(prev, now, 1, 12, 8), now);
  assert.deepEqual([prev, now], saved);
});

function figures(t, counts) {
  const owners = [], dots = [];
  for (const [owner, count] of counts.entries()) {
    for (let i = 0; i < count; i++) {
      owners.push(owner);
      dots.push(100 * owner + i + t, t, t * 0.1, owner % 2, t, 1);
    }
  }
  return {
    t, D: Float32Array.from(dots), E: Float32Array.from(owners),
    R: Float32Array.of(t, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1),
    L: Float32Array.of(t, 0, 0, 1, 1, 0, 0, 1),
  };
}

test('rank interpolation keeps global slots after loss, disappearance and arrival', () => {
  const prev = figures(0, [4, 33, 16, 17, 0, 31]);
  const now = figures(2, [3, 33, 0, 17, 4, 31]);
  const full = new Motion().sample(prev, now, 0.5, 12, 8);
  const motion = new Motion();
  for (const step of [rankStep(1), rankStep(0.6), rankStep(1.29), 1]) {
    const view = motion.sample(prev, now, 0.5, 12, 8, step);
    assert.equal(view.E, now.E);
    for (let k = 0; k < now.E.length; k++) {
      const o = 6 * k, owner = now.E[k];
      const blend = k % step === 0 && owner !== 0 && owner !== 4;
      assert.equal(view.D[o], now.D[o] - Number(blend));
      const expected = k % step === 0 ? full : now;
      assert.deepEqual(view.D.subarray(o, o + 6), expected.D.subarray(o, o + 6));
    }
  }
  const hidden = motion.sample(prev, now, 0.5, 12, 8, 0);
  assert.equal(hidden.D, null);
  assert.equal(hidden.E, null);
  assert.deepEqual(hidden.R, full.R);
  assert.deepEqual(hidden.L, full.L);
  assert.deepEqual(motion.sample(prev, now, 0.5, 12, 8).D, full.D);
});

test('changing figure counts reuse capacity with exact view lengths and release hidden data', () => {
  const motion = new Motion();
  const sample = n => motion.sample(figures(0, [n]), figures(2, [n]), 0.5, 12, 8).D;
  const first = sample(32);
  for (const count of [31, 0, 7, 32]) {
    const dots = sample(count);
    assert.equal(dots.buffer, first.buffer);
    assert.equal(dots.length, 6 * count);
    if (count) assert.equal(dots[dots.length - 6], count);
  }
  const larger = sample(40);
  assert.notEqual(larger.buffer, first.buffer);
  assert.equal(larger.length, 240);
  assert.equal(sample(39).buffer, larger.buffer);
  const empty = { ...figures(2, []), D: undefined, E: undefined };
  assert.equal(motion.sample(figures(0, [1]), empty, 0.5, 12, 8).D, null);
  assert.notEqual(sample(1).buffer, larger.buffer);
});

for (const speed of [60, 100]) {
  test(`constant motion at ${speed}× advances smoothly between completed ticks`, () => {
    const clock = new PlaybackClock(2);
    const motion = new Motion();
    const snapshot = t => ({ t, R: Float32Array.of(t, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1), L: new Float32Array() });
    let now = snapshot(0);
    for (let i = 0; i < 120; i++) {
      const display = motion.sample(clock.previous, now, clock.pending / clock.dt, 12, 8);
      assert.ok(Math.abs(display.R[0] - display.t) < 1e-5);
      assert.ok(Math.abs(display.t - Math.max(0, i * speed / 60 - clock.dt)) < 1e-6);
      clock.accrue(1000 / 60, speed);
      const ticks = clock.take();
      if (ticks) {
        const next = snapshot(now.t + ticks * clock.dt);
        clock.received(now, next, true);
        now = next;
      }
    }
  });
}

test('inspection preserves the phase, slow replies cannot rewind, skips and pauses snap', () => {
  const clock = new PlaybackClock(2);
  const start = { t: 0 }, first = { t: 2 };
  clock.received(start, first, true);
  clock.accrue(1000 / 60, 60);
  assert.equal(clock.take(), 0);
  clock.received(first, { ...first, inspect: {} }, true);
  assert.equal(clock.previous, start);
  assert.ok(Math.abs(clock.pending - 1) < 1e-9);
  clock.accrue(1000 / 60, 60);
  assert.equal(clock.take(), 1);
  assert.equal(clock.previous, null, 'finish the previous tick while the worker is busy');
  clock.received(first, { t: 4 }, true);
  assert.equal(clock.previous, first);
  clock.received({ t: 4 }, { t: 6, trail: [] }, true);
  assert.equal(clock.previous, null);
  clock.received({ t: 6 }, { t: 8 }, false);
  assert.equal(clock.previous, null);
});
