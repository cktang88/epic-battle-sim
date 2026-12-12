import test from 'node:test';
import assert from 'node:assert/strict';
import { Motion, PlaybackClock } from '../playback.js';

// One present unit moves east at 1 m/s. Its cell and figure both belong to
// element 1, and interpolation must keep the latest unit and figure flags.
const fireFlag = 26;
function frame(t, stride = fireFlag + 1) {
  const R = new Float32Array(2 * stride);
  R[stride] = t;
  R[stride + 11] = 1;
  if (stride > fireFlag) R[stride + fireFlag] = t % 4 ? 0 : 1;
  const L = Float32Array.of(t, 0, 0, 2, 2, 1, 0, 1);
  const D = Float32Array.of(t, 0, 0, 0, t % 4 ? 0x100 : 0x200, 1);
  return { t, R, L, D, E: Float32Array.of(1) };
}

function trace(speed, delayed, inspect, stride = fireFlag + 1) {
  const clock = new PlaybackClock(2), motion = new Motion();
  let current = frame(0, stride), reply, requests = 0;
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
    const view = motion.sample(clock.previous, current, clock.fraction(current.t), stride, 8);
    const x = view.R[stride];
    assert.equal(view.L[0], x);
    assert.equal(view.L[5], 1);
    assert.equal(view.L[7], 1);
    assert.equal(view.D[0], x);
    assert.equal(view.E[0], 1);
    assert.equal(view.D[4], current.D[4]);
    if (stride > fireFlag) assert.equal(view.R[stride + fireFlag], (current.D[4] >> 9) & 1);
    assert.ok(x <= current.t, 'never predict beyond the last reply');
    clock.accrue(1000 / 60, speed);
    const ticks = reply ? 0 : clock.take();
    if (ticks) {
      // Every seventh worker reply misses one display frame.
      requests++;
      const wait = delayed && requests % 7 === 0 ? 2 : 1;
      reply = { due: i + wait, frame: frame(current.t + ticks * clock.dt, stride) };
    }
    return x;
  });
}

for (const speed of [60, 100]) {
  test(`${speed}× delayed replies never reverse motion and inspection preserves the pose`, () => {
    const steady = trace(speed, false, false), delayed = trace(speed, true, false);
    assert.deepEqual(trace(speed, true, true), delayed);
    assert.deepEqual(trace(speed, true, true, fireFlag), delayed); // legacy rows
    for (const [i, x] of delayed.entries()) {
      const ideal = Math.max(0, i * speed / 60 - 2);
      assert.ok(Math.abs(steady[i] - ideal) < 1e-5, `uneven motion at frame ${i}`);
      if (i) assert.ok(x >= delayed[i - 1], `reversed at frame ${i}`);
      assert.ok(Math.abs(x - ideal) <= 2, `more than one tick out at frame ${i}`);
    }
    if (speed === 60) assert.deepEqual(delayed, steady);
  });
}

// Even a fast worker can receive two ticks at once near a refresh boundary.
// The 19/21 ms case at 100× used to alternate a four-second jump with a stop.
for (const [speed, hz] of [[60, 30], [100, 50], [100, 24], [300, 60]]) {
  test(`${speed}× at ${hz} Hz keeps one tick of visual delay across short batches`, () => {
    for (const sign of [-1, 1]) {
      const clock = new PlaybackClock(2), motion = new Motion();
      let current = frame(0), elapsed = 0;
      const stride = current.R.length / 2;
      for (let i = 0; i < 80; i++) {
        const view = motion.sample(clock.previous, current, clock.fraction(current.t), stride, 8);
        const expected = Math.max(0, elapsed * speed / 1000 - clock.dt);
        assert.ok(Math.abs(view.R[stride] - expected) < 0.00005, `frame ${i}, ${view.R[stride]} vs ${expected}`);
        assert.equal(view.D[0], view.R[stride]);
        assert.equal(view.L[0], view.R[stride]);
        const interval = 1000 / hz + (i % 2 ? sign : -sign);
        elapsed += interval;
        clock.accrue(interval, speed);
        const ticks = clock.take();
        if (!ticks) continue;
        const next = frame(current.t + ticks * clock.dt);
        clock.received(current, next, true);
        current = next;
      }
    }
  });
}

test('long stalls and explicit jumps snap, late short batches never extrapolate', () => {
  const clock = new PlaybackClock(2);
  clock.received(frame(0), frame(6), true);
  assert.ok(Math.abs(clock.fraction(6) - 2 / 3) < 1e-8);
  clock.accrue(85, 100);
  assert.equal(clock.fraction(6), 1);
  assert.equal(clock.take(), 4);
  clock.received(frame(6), frame(14), true);
  assert.equal(clock.previous, null);
  clock.received(frame(14), { ...frame(18), trail: [] }, true);
  assert.equal(clock.previous, null);
  assert.equal(clock.fraction(18), 1);
});
