import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RendererType } from '../vendor/pixi.min.mjs';
import { createViewer, pixelRatio } from '../renderer.js';

function fixture({ secure = true, gpu = {}, gl = true, search = '', selected, reject } = {}) {
  const browser = { isSecureContext: secure, navigator: { gpu }, location: { search } };
  const calls = [], destroyed = [];
  class Application {
    stage = { destroy: () => destroyed.push(this) };
    async init(options) {
      calls.push(options);
      if (reject?.includes(options.preference)) throw new Error('device unavailable');
      this.renderer = { type: selected ?? RendererType[options.preference.toUpperCase()] };
    }
  }
  return { calls, destroyed, open: () => createViewer({ Application, RendererType, isWebGLSupported: () => gl }, browser, 2) };
}

test('secure GPU-capable viewers prefer WebGPU and report the actual Pixi backend', async () => {
  const f = fixture();
  assert.equal((await f.open()).backend, 'WebGPU');
  assert.equal(f.calls[0].preference, 'webgpu');
  assert.equal(f.calls[0].resolution, 2);
  assert.equal(f.calls[0].powerPreference, 'high-performance');
  const fallback = fixture({ selected: RendererType.WEBGL });
  assert.equal((await fallback.open()).backend, 'WebGL');
  assert.equal(fallback.calls.length, 1);
});

test('respect explicit WebGL, absent GPU and insecure pages', async () => {
  for (const options of [{ search: '?s=waterloo&renderer=webgl' }, { gpu: null }, { secure: false, search: '?renderer=webgpu' }]) {
    const f = fixture(options);
    assert.equal((await f.open()).backend, 'WebGL');
    assert.deepEqual(f.calls.map(c => c.preference), ['webgl']);
  }
});

test('a rejected device gets one fresh WebGL app and final errors propagate', async t => {
  t.mock.method(console, 'warn', () => {});
  const f = fixture({ reject: ['webgpu'] });
  const { backend, app } = await f.open();
  assert.equal(backend, 'WebGL');
  assert.deepEqual(f.calls.map(c => c.preference), ['webgpu', 'webgl']);
  assert.equal(f.destroyed.length, 1);
  assert.notEqual(f.destroyed[0], app);
  const bad = fixture({ reject: ['webgpu', 'webgl'] });
  await assert.rejects(bad.open, /device unavailable/);
  assert.equal(bad.calls.length, 2);
});

test('Retina scale allows a 1× override and caps backing resolution at 2×', () => {
  assert.equal(pixelRatio({ devicePixelRatio: 2 }, 1), 1);
  assert.equal(pixelRatio({ devicePixelRatio: 3 }, 2), 2);
  assert.equal(pixelRatio({ devicePixelRatio: 1.5 }, 2), 1.5);
  assert.equal(pixelRatio({}, 2), 1);
});

test('a WebGL override cannot silently retry the same failed WebGPU backend', async () => {
  const forced = fixture({ search: '?renderer=webgl', gl: false });
  await assert.rejects(forced.open, /WebGL was requested/);
  assert.equal(forced.calls.length, 0);
  const fallback = fixture({ gl: false, reject: ['webgpu'] });
  await assert.rejects(fallback.open, /device unavailable/);
  assert.equal(fallback.calls.length, 1);
});
