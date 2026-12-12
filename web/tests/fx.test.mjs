import test from 'node:test';
import assert from 'node:assert/strict';
import * as PIXI from '../vendor/pixi.min.mjs';
import { createFx, fireTarget } from '../fx.js';

const legacyStride = 26;
function canvasStubs(t) {
  class Canvas {
    getContext() {
      return {
        createRadialGradient: () => ({ addColorStop() {} }),
        fillRect() {}, clearRect() {}, beginPath() {}, moveTo() {}, lineTo() {}, stroke() {},
      };
    }
  }
  for (const [key, value] of Object.entries({
    HTMLCanvasElement: Canvas,
    document: { createElement: () => new Canvas() },
    GPUTextureUsage: { TEXTURE_BINDING: 4, COPY_DST: 2, COPY_SRC: 1, RENDER_ATTACHMENT: 16 },
  })) {
    const original = Object.getOwnPropertyDescriptor(globalThis, key);
    globalThis[key] = value;
    t.after(() => original ? Object.defineProperty(globalThis, key, original) : delete globalThis[key]);
  }
}

function scene(els, stride = legacyStride) {
  const layers = { below: new PIXI.Container(), above: new PIXI.Container() };
  const fx = createFx(PIXI, layers, { width: 9000, height: 6000 }, null, els);
  const [track, dust] = layers.below.children, [smoke] = layers.above.children;
  const R = new Float32Array(els.length * stride);
  for (let i = 0; i < els.length; i++) {
    const o = i * stride;
    R[o] = R[o + 1] = 100;
    R[o + 3] = 120;
    R[o + 4] = 20;
    R[o + 11] = 1;
  }
  function draw(time, on = true) { fx.update(R, els.length, stride, time, { s: 1 }, on); }
  return { layers, fx, track, smoke, dust, R, draw, stride };
}

test('fire cues and effects prefer the fire flag and fall back to action for legacy rows', t => {
  canvasStubs(t);
  for (const [stride, shooter, action, flag, target, expected] of [
    [legacyStride, 0, 2, null, 1, 1],
    [legacyStride, 0, 1, null, 1, -1],
    [legacyStride + 1, 1, 2, 0, 0, -1],
    [legacyStride + 1, 1, 1, 1, 0, 0],
    [legacyStride + 1, 1, 2, 1, -1, -1],
    [legacyStride + 2, 1, 1, 1, 0, 0],
  ]) {
    const { fx, R, draw } = scene([{ kind: 'Artillery' }, { kind: 'Artillery' }], stride);
    const o = shooter * stride;
    R[stride] = 1; // In legacy rows this neighbour's X must never be read as a fire flag.
    R[o + 12] = action;
    R[o + 25] = target;
    if (flag !== null) R[o + 26] = flag;
    assert.equal(fireTarget(R, o, stride), expected);
    draw(0); draw(4);
    assert.equal(fx.stats().smoke, expected >= 0 ? 2 : 0);
    assert.equal(R[o + 12], action);
    fx.destroy();
  }
});

test('reloading destroys the map texture and the shared puff texture exactly once', t => {
  canvasStubs(t);
  const from = t.mock.method(PIXI.Texture, 'from');
  const renderer = { renderableGC: { addManagedHash() {} } };
  const textures = renderer.texture = new PIXI.GpuTextureSystem(renderer);
  let freed = 0, uploads = 0;
  textures.contextChange({ device: {
    createTexture: d => ({ ...d.size, destroy() { freed++; } }),
    queue: { copyExternalImageToTexture() { uploads++; } },
  } });
  for (const emit of [true, false, true]) {
    const call = from.mock.callCount();
    const { layers, fx, track, smoke, dust, R, draw, stride } = scene([{ kind: 'Artillery' }, { kind: 'Infantry' }]);
    const puff = from.mock.calls[call].result;
    const ground = track.texture.source, cloud = puff.source;
    textures.getGpuSource(ground);
    if (emit) {
      R[12] = 2; R[25] = 1; R[stride + 12] = 4;
      draw(0); draw(4);
      assert.equal(smoke.particleChildren[0].texture, puff);
      assert.equal(dust.particleChildren[0].texture, puff);
      textures.getGpuSource(cloud);
    }
    fx.destroy();
    assert.ok(ground.destroyed && cloud.destroyed && puff.destroyed);
    assert.equal(layers.above.children.length + layers.below.children.length, 0);
    assert.equal(textures.managedTextures.length, 0);
    assert.equal(freed, uploads);
  }
  assert.equal(freed, 5);
});

test('reloading releases each uploaded particle index buffer once, even after the clouds empty', t => {
  canvasStubs(t);
  const adapter = PIXI.DOMAdapter.get();
  PIXI.DOMAdapter.set({ ...adapter, createCanvas: () => ({ getContext: () => null }) });
  t.after(() => PIXI.DOMAdapter.set(adapter));
  const renderer = {
    uid: 1, renderableGC: { addManagedHash() {} },
    globalUniforms: { globalUniformData: { projectionMatrix: new PIXI.Matrix(), resolution: 1 } },
    renderPipes: { uniformBatch: { getUniformBindGroup() { return {}; } } },
    texture: { getTextureBindGroup() { return {}; } },
    encoder: { draw({ geometry }) {
      for (const buffer of geometry.buffers) buffers.getGPUBuffer(buffer);
    } },
  };
  const buffers = new PIXI.GpuBufferSystem(renderer);
  const pipe = new PIXI.GpuParticleContainerPipe(renderer);
  t.after(() => { pipe.destroy(); buffers.destroy(); });
  let created = 0, freed = 0;
  buffers.contextChange({ device: { createBuffer({ size }) {
    created++;
    return { getMappedRange: () => new ArrayBuffer(size), unmap() {}, destroy() { freed++; } };
  } } });

  for (const [cycle, emit] of [true, false, true].entries()) {
    const { fx, smoke, dust, R, draw, stride } = scene([{ kind: 'Artillery' }, { kind: 'Infantry' }]);
    if (emit) {
      R[12] = 2; R[25] = 1; R[stride + 12] = 4;
      draw(0); draw(4);
    }
    pipe.execute(smoke); pipe.execute(dust);
    const indices = emit ? [smoke, dust].map(pc => pipe.getBuffers(pc).geometry.indexBuffer) : [];
    const destroy = indices.map(index => t.mock.method(index, 'destroy'));
    assert.equal(created - freed, emit ? 6 : 0); // two attribute buffers and one index per cloud
    if (cycle === 2) indices[0].destroy(); // one index already released before teardown
    fx.reset();
    fx.destroy();
    assert.equal(buffers._managedBuffers.length, 0);
    assert.equal(created, freed);
    for (const method of destroy) assert.equal(method.mock.callCount(), 1);
  }
});

test('moving smoke streams dynamic attributes without repacking UVs or rotation', t => {
  canvasStubs(t);
  const { fx, smoke, R, draw } = scene([{ kind: 'Artillery' }]);
  const adapter = PIXI.DOMAdapter.get();
  PIXI.DOMAdapter.set({ ...adapter, createCanvas: () => ({ getContext: () => null }) });
  t.after(() => PIXI.DOMAdapter.set(adapter));
  const draws = [];
  const pipe = new PIXI.GlParticleContainerPipe({
    uid: 1, globalUniforms: { globalUniformData: { projectionMatrix: new PIXI.Matrix(), resolution: 1 } },
    gl: { TRIANGLES: 4, UNSIGNED_SHORT: 5123, drawElements: (_, n) => draws.push(n) },
    shader: { bind() {} }, geometry: { bind() {} }, state: { set() {} },
  });
  t.after(() => pipe.destroy());
  R[12] = 2;
  draw(0); draw(4);
  pipe.execute(smoke);
  const { attributes: attr, indexBuffer } = pipe.getBuffers(smoke).geometry;
  const uv = attr.aUV.buffer, pos = attr.aPosition.buffer;
  const oldStatic = uv._updateID, oldDynamic = pos._updateID;
  const x = smoke.particleChildren[0].x;
  R[12] = 0;
  draw(6);
  pipe.execute(smoke);
  assert.ok(smoke.particleChildren[0].x > x);
  assert.ok(pos._updateID > oldDynamic);
  assert.equal(uv._updateID, oldStatic);
  // Draw halfway between the two expiry times, then after both expire.
  const [a, b] = smoke.particleChildren.map(p => p._d.life - p._d.age);
  draw(6 + (a + b) / 2);
  pipe.execute(smoke);
  assert.equal(uv._updateID, oldStatic);
  draw(120);
  pipe.execute(smoke);
  assert.deepEqual(draws, [12, 12, 6]);
  // A reload replaces effects while the renderer and its shader stay alive.
  fx.destroy();
  assert.ok(indexBuffer.destroyed);
  const next = scene([{ kind: 'Artillery' }]);
  t.after(() => next.fx.destroy());
  next.R[12] = 2;
  next.draw(0); next.draw(2);
  pipe.execute(next.smoke);
  assert.deepEqual(draws, [12, 12, 6, 6]);
});

test('capped pools recycle slots in draw order and stop submitting expired quads', t => {
  canvasStubs(t);
  const els = Array.from({ length: 501 }, (_, i) => ({ kind: i < 300 ? 'Artillery' : 'Infantry' }));
  const { fx, smoke, dust, R, draw, stride } = scene(els);
  t.after(() => fx.destroy());
  for (let i = 0; i < els.length; i++) R[i * stride + 12] = i < 300 ? 2 : 4;
  draw(0); draw(24);
  assert.deepEqual(fx.stats(), { smoke: 3500, dust: 1200 });
  const old = [...smoke.particleChildren, ...dust.particleChildren];
  assert.equal(new Set(old).size, 4700);
  draw(48);
  const current = [...smoke.particleChildren, ...dust.particleChildren];
  assert.equal(current.length, old.length);
  assert.ok(current.every((p, i) => p === old[i]));
  for (let i = 0; i < els.length; i++) R[i * stride + 12] = 0;
  draw(90);
  assert.equal(dust.particleChildren.length, 0);
  assert.equal(smoke.particleChildren.length, 3500);
  draw(165);
  assert.equal(smoke.particleChildren.length, 0);
  R[12] = 2;
  draw(169);
  assert.equal(smoke.particleChildren.length, 2);
  assert.ok(smoke.particleChildren.every(p => old.includes(p)));
});

test('cavalry tracks upload once after movement and reset clears pending effects', t => {
  canvasStubs(t);
  const { fx, track, dust, R, draw } = scene([{ kind: 'Cavalry' }]);
  t.after(() => fx.destroy());
  let uploads = 0;
  track.texture.source.on('update', () => uploads++);
  draw(0);
  R[0] += 40; draw(5);
  R[0] += 40; draw(10);
  assert.ok(dust.particleChildren.length > 0);
  for (let i = 0; i < 7; i++) draw(10);
  assert.equal(uploads, 1);
  for (let i = 0; i < 10; i++) draw(10);
  assert.equal(uploads, 1);
  R[0] += 40; draw(15);
  fx.reset();
  for (let i = 0; i < 10; i++) draw(0);
  assert.equal(uploads, 2);
  assert.equal(dust.particleChildren.length, 0);
});
