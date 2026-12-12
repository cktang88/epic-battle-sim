import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlaybackStats, describeStats } from '../playback-stats.js';

test('measure actual sends, playback rate and presentation independently of ticker rate', () => {
  const meter = new PlaybackStats();
  meter.tick(5, 20);
  for (let i = 0; i < 100; i++) {
    if (i % 2 === 0) meter.delivered(8, 10 * i + 5, 10 * i + 16);
    if (i % 4 === 0) meter.prepared(4);
    meter.presented(i % 2 ? 1 : 3);
  }
  assert.equal(meter.tick(1004, 120), undefined);
  const sample = meter.tick(1255, 120);
  assert.deepEqual(sample, { fps: 80, speed: 80, simMs: 8, responseMs: 11, sceneMs: 4, submitMs: 2 });
  assert.match(describeStats(sample), /80 FPS · 80.0×/);
  const empty = meter.tick(2255, 120);
  assert.deepEqual(empty, { fps: 0, speed: 0, simMs: null, responseMs: null, sceneMs: null, submitMs: null });
  assert.doesNotMatch(describeStats(empty), /NaN|Infinity/);
});

test('reset excludes pauses, jumps and scenario switches', () => {
  const meter = new PlaybackStats();
  meter.tick(20, 20);
  meter.delivered(50, 30, 100);
  meter.reset();
  assert.equal(meter.tick(4000, 0), undefined);
  meter.delivered(900, 200, 4001); // delivered after resume, sent before reset
  meter.delivered(2, 4010, 4014);
  const sample = meter.tick(5000, 60);
  assert.equal(sample.speed, 60);
  assert.equal(sample.simMs, 2);
});

test('a normal reporting boundary keeps an in-flight response', () => {
  const meter = new PlaybackStats();
  meter.tick(0, 0);
  meter.tick(1000, 60);
  meter.delivered(7, 995, 1004);
  const sample = meter.tick(2000, 120);
  assert.equal(sample.responseMs, 9);
  assert.equal(sample.simMs, 7);
});
