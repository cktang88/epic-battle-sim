import test from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { prepareTerrain, renderTerrain } from '../terrain.js';
import { prepareAtlas } from '../atlas.js';

test('classic and natural terrain show a river across shaded ground', t => {
  const require = createRequire(import.meta.url);
  try { require.resolve('@napi-rs/canvas'); } catch (error) {
    if (error.code !== 'MODULE_NOT_FOUND') throw error;
    return t.skip('Optional @napi-rs/canvas is unavailable');
  }
  const { createCanvas, Path2D } = require('@napi-rs/canvas');
  globalThis.document = { createElement: () => createCanvas(1, 1) };
  globalThis.Path2D = Path2D;
  t.after(() => { delete globalThis.document; delete globalThis.Path2D; });

  const meta = { width: 240, height: 160, gw: 24, gh: 16, cell: 10 };
  const heights = Float32Array.from({ length: meta.gw * meta.gh }, (_, i) =>
    Math.max(0, 30 - 4 * Math.hypot(i % meta.gw - 12, Math.floor(i / meta.gw) - 5)));
  const map = { features: [{ terrain: 'river', shape: 'line', width: 28, pts: [[0, 80], [240, 80]] }] };
  const base = prepareTerrain(meta, heights, map);
  for (const terrain of [base, prepareAtlas(base, meta, heights, map)]) {
    const canvas = renderTerrain(terrain, 0, 0, meta.width, meta.height, 0.5, { relief: 1 });
    assert.deepEqual([canvas.width, canvas.height], [120, 80]);
    const ctx = canvas.getContext('2d');
    const land = ctx.getImageData(0, 0, 120, 30).data;
    const red = land.filter((_, i) => i % 4 === 0);
    assert.ok(Math.max(...red) - Math.min(...red) > 30, 'the hillside has visible relief');
    for (const [y, water] of [[20, false], [40, true], [60, false]]) {
      const [r, , b, a] = ctx.getImageData(60, y, 1, 1).data;
      assert.equal(a, 255);
      assert.ok(water ? b > r + 20 : r > b + 20, `unexpected terrain at row ${y}`);
    }
  }
});
