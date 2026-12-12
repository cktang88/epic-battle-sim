import test from 'node:test';
import assert from 'node:assert/strict';
import { cellGeometry, fallbackGeometry, BLOB_CORE, BLOB_SIZE } from '../cell-geometry.js';

const near = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1e-9, `${actual} ≠ ${expected}`);

test('deployment boxes keep distant lines legible and match their cells in detail', () => {
  const box = {};
  for (const [w, d] of [[40, 2], [1, 1], [12, 30]]) {
    for (const [zoom, fade] of [[0.2, 1], [0.42, 1], [0.86, 0.5], [1.3, 0], [2, 0], [8, 0]]) {
      const size = fallbackGeometry(zoom)(w, d, box);
      assert.equal(size, box);
      const minDepth = w * zoom >= 14 ? 6.5 : 4.2;
      near(box.widthPx, w * zoom + fade * Math.max(0, 4 - w * zoom));
      near(box.depthPx, d * zoom + fade * Math.max(0, minDepth - d * zoom));
      assert.ok(box.boundsDepth >= box.depthPx && box.boundsWidth >= box.widthPx);
      if (!fade) {
        const cell = cellGeometry(zoom)(w, d);
        near(box.depthPx / (2 * zoom), cell.front);
        near(box.widthPx, cell.scaleX * BLOB_CORE * zoom);
      }
    }
  }
});

test('overview preserves the thin-line screen size and physical front', () => {
  for (const zoom of [0.05, 0.2, 0.42]) {
    const { scaleX, scaleY, front } = cellGeometry(zoom)(20, 1);
    near(scaleX * BLOB_CORE * zoom, 20 * zoom + 3);
    near(scaleY * BLOB_CORE * zoom, 5.5);
    near(front, 0.5);
  }
});

test('padding fades to the recorded cell dimensions without moving the front', () => {
  for (const depth of [1, 2, 12]) {
    let width = Infinity, height = Infinity;
    for (const zoom of [0.42, 0.6, 0.86, 1, 1.2, 1.3, 4, 12]) {
      const { scaleX, scaleY, front } = cellGeometry(zoom)(25, depth);
      near(front, depth / 2);
      assert.ok(scaleX <= width && scaleY <= height);
      width = scaleX; height = scaleY;
      if (zoom === 0.86) {
        near(width * BLOB_CORE, 25 + 1.5 / zoom);
        near(height * BLOB_CORE, depth + 1.5 / zoom + Math.max(0, 2.5 / zoom - depth) / 2);
      }
      if (zoom >= 1.3) {
        near(width * BLOB_CORE, 25);
        near(height * BLOB_CORE, depth);
      }
    }
  }
});

test('the culling radius contains the full rotated texture including its halo', () => {
  for (const zoom of [0.06, 0.8, 1.3, 6]) {
    for (const [w, d] of [[40, 1], [4, 4], [1, 30]]) {
      const { radius, scaleX, scaleY } = cellGeometry(zoom)(w, d);
      assert.ok(radius >= BLOB_SIZE / 2 * Math.hypot(scaleX, scaleY));
    }
  }
});
