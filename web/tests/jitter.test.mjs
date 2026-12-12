import test from 'node:test';
import assert from 'node:assert/strict';
import { Motion, PlaybackClock } from '../playback.js';

// One present unit moves east at 1 m/s. Its cell and figure both belong to
// element 1, and a change of action must keep the latest packed figure flags.
function frame(t) {
  const R = new Float32Array(52);
  R[26] = t;
  R[26 + 11] = 1;
  const L = Float32Array.of(t, 0, 0, 2, 2, 1, 0, 1);
  const D = Float32Array.of(t, 0, 0, 0, t % 4 ? 0x100 : 0x200, 1);
  return { t, R, L, D, E: Float32Array.of(1) };
}

function trace(speed, delayed, inspect) {
  const clock = new PlaybackClock(2), motion = new Motion();
  let current = frame(0), reply, requests = 0;
  const receive = next => {
    clock.received(current, next, true);
    current = next;
  };
  return Array.from({ length: 120 }, (_, i) => {
    if (reply?.due === i) {
      receive(reply.frame);
      reply = null;
    }
    if (inspect && !reply && i % 5 === 0) receive({ ...current, inspect: { index: 1 } });
    const view = motion.sample(clock.previous, current, clock.pending / clock.dt, 26, 8);
    const x = view.R[26];
    assert.equal(view.L[0], x);
    assert.equal(view.L[5], 1);
    assert.equal(view.L[7], 1);
    assert.equal(view.D[0], x);
    assert.equal(view.E[0], 1);
    assert.equal(view.D[4], current.D[4]);
    assert.ok(x <= current.t, 'never predict beyond the last reply');
    clock.accrue(1000 / 60, speed);
    const ticks = reply ? 0 : clock.take();
    if (ticks) {
      // Every seventh worker reply misses one display frame.
      requests++;
      const wait = delayed && requests % 7 === 0 ? 2 : 1;
      reply = { due: i + wait, frame: frame(current.t + ticks * clock.dt) };
    }
    return x;
  });
}

for (const speed of [60, 100]) {
  test(`${speed}× delayed replies never reverse motion and inspection preserves the pose`, () => {
    const steady = trace(speed, false, false), delayed = trace(speed, true, false);
    assert.deepEqual(trace(speed, true, true), delayed);
    for (const [i, x] of delayed.entries()) {
      const ideal = Math.max(0, i * speed / 60 - 2);
      assert.ok(Math.abs(steady[i] - ideal) < 1e-5, `uneven motion at frame ${i}`);
      if (i) assert.ok(x >= delayed[i - 1], `reversed at frame ${i}`);
      assert.ok(Math.abs(x - ideal) <= 2, `more than one tick out at frame ${i}`);
    }
    if (speed === 60) assert.deepEqual(delayed, steady);
  });
}
