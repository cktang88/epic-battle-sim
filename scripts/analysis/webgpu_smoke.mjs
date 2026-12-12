// Optional WebGPU pixel check with Node 22.7+ and Dawn. Run from the repository root.
//
//   prefix=$(mktemp -d)
//   npm install --prefix "$prefix" --ignore-scripts --no-audit --no-fund webgpu@0.6.2
//   NODE_PATH="$prefix/node_modules" node scripts/analysis/webgpu_smoke.mjs
//
// For software Vulkan on Linux, prefix the last command with
//   VK_ICD_FILENAMES=/usr/lib/chromium/vk_swiftshader_icd.json
// when that ICD is installed. No browser, WASM build or display is required.
// This checks offscreen rendering. It cannot measure browser frame cadence.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import * as PIXI from '../../web/vendor/pixi.min.mjs';
import { updateParticles } from '../../web/ranks.js';

// ESM resolution ignores NODE_PATH. Resolve the optional package through Node's
// CommonJS resolver, then load its ESM entry point.
const require = createRequire(import.meta.url);
let path;
try {
  path = require.resolve('webgpu');
} catch {
  throw new Error('Optional webgpu package missing. Run the temporary npm install and set NODE_PATH as shown above.');
}
const { create, globals } = await import(pathToFileURL(path));
Object.assign(globalThis, globals);

// Pixi enumerates vertex and bind group slots as strings. Browser Web IDL
// converts those indices to numbers. Dawn's Node binding requires numbers.
for (const method of ['setVertexBuffer', 'setBindGroup']) {
  const original = GPURenderPassEncoder.prototype[method];
  GPURenderPassEncoder.prototype[method] = function (slot, ...args) {
    return original.call(this, Number(slot), ...args);
  };
}

// Pixi creates a root canvas and a DOM overlay on startup. All draws below
// target a real GPU texture, so neither placeholder needs a canvas context.
class Surface extends EventTarget {
  width = 8;
  height = 8;
  style = {};
  getContext() { return null; }
  remove() {}
}
const events = new EventTarget();
globalThis.addEventListener = events.addEventListener.bind(events);
globalThis.removeEventListener = events.removeEventListener.bind(events);
globalThis.document = Object.assign(new EventTarget(), { createElement: () => new Surface() });
globalThis.HTMLCanvasElement = Surface;
PIXI.Ticker.system.autoStart = false;
const previous = PIXI.DOMAdapter.get();
const gpu = create(process.platform === 'linux' ? ['backend=vulkan'] : []);
const requestAdapter = gpu.requestAdapter.bind(gpu);
gpu.requestAdapter = async options => {
  const adapter = await requestAdapter(options);
  assert.ok(adapter, 'No WebGPU device found. Check the selected Vulkan ICD on Linux.');
  return adapter;
};
PIXI.DOMAdapter.set({ ...previous, createCanvas: () => new Surface(), getNavigator: () => ({ gpu }) });

const renderer = new PIXI.WebGPURenderer();
const figures = { position: true, rotation: true, color: true, vertex: true, uvs: true };
const layouts = [
  ['figures', figures],
  ['cells and ranks', { ...figures, uvs: false }],
  ['smoke and dust', { ...figures, uvs: false, rotation: false }],
  ['fallen', { position: false, rotation: false, color: false }],
];

async function check(device, target, readback, label, dynamicProperties) {
  const root = new PIXI.Container();
  const particles = root.addChild(new PIXI.ParticleContainer({ dynamicProperties }));
  // Numeric Particle tint is 0xBBGGRR, matching web/app.js.
  const dot = new PIXI.Particle({
    texture: PIXI.Texture.WHITE, x: 4, y: 4, scaleX: 4, scaleY: 4,
    anchorX: 0.5, anchorY: 0.5, tint: 0xcc7744,
  });
  try {
    for (const count of [1, 0]) {
      device.pushErrorScope('validation');
      updateParticles(particles, [dot], count);
      renderer.render({ container: root, target, clear: true, clearColor: [0, 0, 0, 0] });
      const texture = renderer.texture.getGpuSource(target.source);
      assert.ok(['bgra8unorm', 'rgba8unorm'].includes(texture.format));
      const colored = texture.format === 'bgra8unorm' ? [204, 119, 68, 255] : [68, 119, 204, 255];
      const encoder = device.createCommandEncoder();
      encoder.copyTextureToBuffer({ texture }, { buffer: readback, bytesPerRow: 256 }, [8, 8]);
      device.queue.submit([encoder.finish()]);
      const error = await device.popErrorScope();
      assert.equal(error, null, error?.message);

      await readback.mapAsync(GPUMapMode.READ);
      const data = new Uint8Array(readback.getMappedRange());
      for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
        const offset = 256 * y + 4 * x;
        const inside = count && x >= 2 && x < 6 && y >= 2 && y < 6;
        assert.deepEqual([...data.subarray(offset, offset + 4)], inside ? colored : [0, 0, 0, 0],
          `${label} count ${count}, pixel (${x}, ${y})`);
      }
      readback.unmap();
    }
    console.log(`${label} passed both 8×8 frames`);
  } finally {
    root.destroy({ children: true });
  }
}

try {
  await renderer.init({
    width: 8, height: 8, resolution: 1, backgroundAlpha: 0, skipExtensionImports: true,
    eventMode: 'none', eventFeatures: { click: false, move: false, globalMove: false, wheel: false },
  });
  const { adapter, device } = renderer.gpu;
  console.log('Pixi', PIXI.VERSION, 'on', adapter.info.description || adapter.info.architecture);
  const target = PIXI.RenderTexture.create({ width: 8, height: 8, resolution: 1, antialias: true });
  const readback = device.createBuffer({ size: 256 * 8, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
  try {
    for (const layout of layouts) await check(device, target, readback, ...layout);
  } finally {
    readback.destroy();
    target.destroy(true);
    renderer.destroy();
    device.destroy();
  }
} finally {
  PIXI.DOMAdapter.set(previous);
}
