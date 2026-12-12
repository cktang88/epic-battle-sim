import test from 'node:test';
import assert from 'node:assert/strict';
import * as PIXI from '../vendor/pixi.min.mjs';
import { createRanks, updateParticles } from '../ranks.js';

// Only the little tick texture needs a DOM canvas. Pixi owns the actual
// texture, particles and containers without starting a renderer.
function ranksFor(layer) {
  class Canvas {
    getContext(kind) {
      assert.equal(kind, '2d');
      return { beginPath() {}, ellipse() {}, fill() {} };
    }
  }
  globalThis.HTMLCanvasElement = Canvas;
  globalThis.document = { createElement: () => new Canvas() };
  try {
    return createRanks(PIXI, layer);
  } finally {
    delete globalThis.document;
    delete globalThis.HTMLCanvasElement;
  }
}

test('mid-zoom ranks keep the same soldiers while panning and hide stale particles', t => {
  const layer = new PIXI.Container();
  t.after(() => layer.destroy({ children: true }));
  const ranks = ranksFor(layer);
  const [pc] = layer.children;
  const repack = t.mock.method(pc, 'update');
  const colors = [{ rank: 0x11aa11, rankRouting: 0x225522 }, { rank: 0x338833, rankRouting: 0x447744 }];
  const owners = new Float32Array(13);
  owners[4] = 1;
  owners[12] = 2; // no palette
  const dots = new Float32Array(6 * owners.length);
  for (let i = 0; i < owners.length; i++) {
    const flags = i === 4 ? 0x103 : i === 8 ? 0x25 : 0;
    dots.set([i, i % 6 - 2, i / 8, 0, flags, 1], 6 * i);
  }
  function draw(left, right, top = -2, bottom = 2, zoom = 1) {
    ranks.update(true, dots, owners, owners.length, i => colors[i], zoom, { left, right, top, bottom });
    assert.equal(pc.visible, true);
    return pc.particleChildren.map(p => p.x);
  }

  assert.deepEqual(draw(0, 12), [0, 4, 8, 12]);
  const first = pc.particleChildren.slice();
  assert.deepEqual(first.map(p => p.tint), [0x11aa11, 0x447744, 0x225522, 0xdddddd]);
  assert.deepEqual(draw(1, 9), [4, 8]);
  assert.deepEqual(draw(5, 12), [8, 12]);
  assert.deepEqual(draw(0, 12, -1, 1), [8]);
  const [p] = pc.particleChildren;
  assert.equal(p, first[0]);
  assert.deepEqual([p.y, p.rotation, p.tint], [0, 1, 0x225522]);
  assert.deepEqual(draw(20, 30), []);
  assert.equal(repack.mock.callCount(), 1);
  assert.deepEqual(draw(0, 12, -2, 2, 0.8), [0, 6, 12]);
  assert.equal(repack.mock.callCount(), 2);
  for (const [i, particle] of pc.particleChildren.entries()) assert.equal(particle, first[i]);
  ranks.update(false);
  assert.equal(pc.visible, false);
  assert.deepEqual(draw(0, 0), [0]);
  ranks.update(true, dots, owners, 0);
  assert.equal(pc.visible, false);
});

test('particle updates publish the visible pool prefix even when the count is unchanged', t => {
  const pc = new PIXI.ParticleContainer();
  t.after(() => pc.destroy());
  const pool = Array.from({ length: 5 }, () => new PIXI.Particle({ texture: PIXI.Texture.WHITE }));
  const update = t.mock.method(pc, 'update');
  const counts = [2, 5, 3, 3, 0, 4];
  for (const count of counts) {
    updateParticles(pc, pool, count);
    assert.equal(pc.particleChildren.length, count);
    for (let i = 0; i < count; i++) assert.equal(pc.particleChildren[i], pool[i]);
  }
  assert.equal(update.mock.callCount(), counts.length);
});
