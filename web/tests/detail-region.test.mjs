import test from 'node:test';
import assert from 'node:assert/strict';
import { detailRegion } from '../detail-region.js';

const cam = { x: 10000, y: 10000, s: 4 };
const map = { width: 20000, height: 20000 };
const small = { width: 800, height: 600 };
const want = cam.s * 2; // DPR 2

test('a stationary high-DPI view rasterizes one tile at the attainable resolution', () => {
  for (const [width, height] of [[2048, 1152], [3840, 2160], [12000, 256], [256, 12000]]) {
    const screen = { width, height };
    const tile = detailRegion(cam, screen, map, want);
    const w = Math.ceil((tile.x1 - tile.x0) * tile.R), h = Math.ceil((tile.y1 - tile.y0) * tile.R);
    assert.ok(tile.R < want * 0.7, 'exercise the former cache miss');
    assert.ok(w <= 8192 && h <= 8192 && w * h <= 8e6);
    assert.ok(Math.max(w, h) >= 8191 || w * h > 7.98e6, 'use the available detail');
    assert.equal(detailRegion(cam, screen, map, want, tile), null);
    assert.deepEqual(detailRegion(cam, screen, map, want, tile, true), tile);
  }
});

test('reuse the padded tile until a pan or resize exposes new ground or needs more detail', () => {
  const tile = detailRegion(cam, small, map, want);
  assert.equal(tile.R, want);
  assert.equal(detailRegion({ ...cam, x: cam.x + 40 }, small, map, want, tile), null);
  assert.ok(detailRegion({ ...cam, x: cam.x + 41 }, small, map, want, tile));
  const large = { width: 3840, height: 2160 };
  const expanded = detailRegion(cam, large, map, want, tile);
  assert.ok(expanded);
  assert.deepEqual(detailRegion(cam, small, map, want, expanded), tile);
  assert.equal(detailRegion(cam, small, map, want, { ...tile, R: 6 }), null);
  assert.equal(detailRegion({ ...cam, x: -100 }, small, map, want, tile, true), null);
  const edge = detailRegion({ ...cam, x: 0 }, small, map, want);
  assert.equal(edge.x0, 0);
  assert.equal(detailRegion({ ...cam, x: 0 }, small, map, want, edge), null);
});
