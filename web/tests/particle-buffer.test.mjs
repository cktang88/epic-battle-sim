import test from 'node:test';
import assert from 'node:assert/strict';
import * as PIXI from '../vendor/pixi.min.mjs';
import { updateParticles } from '../ranks.js';

// Match the dynamic attributes in app.js, ranks.js and fx.js. Every layout
// still supplies all five vertex inputs, split across dynamic and static buffers.
const figures = { position: true, rotation: true, color: true, vertex: true, uvs: true };
for (const [name, Pipe, properties] of [
  ['WebGL figures', PIXI.GlParticleContainerPipe, figures],
  ['WebGPU figures', PIXI.GpuParticleContainerPipe, figures],
  ['WebGPU cells and ranks', PIXI.GpuParticleContainerPipe, { ...figures, uvs: false }],
  ['WebGPU smoke and dust', PIXI.GpuParticleContainerPipe, { ...figures, uvs: false, rotation: false }],
  ['WebGPU fallen', PIXI.GpuParticleContainerPipe, { position: false, rotation: false, color: false }],
]) {
  test(`${name} refresh packed attributes and draw only visible quads`, t => exercise(t, Pipe, properties));
}

for (const [name, Pipe] of [['WebGL', PIXI.GlParticleContainerPipe], ['WebGPU', PIXI.GpuParticleContainerPipe]]) {
  test(`${name} cells and ranks reuse UVs as the visible prefix moves or shrinks`,
    t => exercise(t, Pipe, { ...figures, uvs: false }, true));
}

function exercise(t, Pipe, dynamicProperties, fixedUVs = false) {
  const atlas = new PIXI.TextureSource({ width: 16, height: 8 });
  const textures = [0, 8].map(x => new PIXI.Texture({ source: atlas, frame: new PIXI.Rectangle(x, 0, 8, 8) }));
  const pool = Array.from({ length: 5 }, () => new PIXI.Particle({ texture: textures[0], anchorX: 0.5 }));
  const pc = new PIXI.ParticleContainer({ dynamicProperties });
  const draws = [], uniforms = {}, texture = {};
  // Run Pixi's actual packing, shader metadata and adaptor logic. Stop at
  // renderer bindings and draw submission, before hardware shader compilation.
  const renderer = {
    uid: 1,
    globalUniforms: { globalUniformData: { projectionMatrix: new PIXI.Matrix(), resolution: 1 } },
    gl: { TRIANGLES: 4, UNSIGNED_SHORT: 5123, UNSIGNED_INT: 5125, drawElements: (_, n) => draws.push(n) },
    shader: { bind() {} }, geometry: { bind() {} }, state: { set() {} },
    renderPipes: { uniformBatch: { getUniformBindGroup(group) {
      assert.equal(group, pipe.localUniforms);
      return uniforms;
    } } },
    texture: { getTextureBindGroup(frame) {
      assert.equal(frame.source, atlas);
      return texture;
    } },
    encoder: { draw({ geometry, shader, state, size }) {
      assert.equal(geometry, packed.geometry);
      assert.equal(shader, pipe.defaultShader);
      assert.equal(shader.groups[0], uniforms);
      assert.equal(shader.groups[1], texture);
      assert.equal(state, pipe.state);
      draws.push(size);
    } },
  };
  // Pixi probes optional WebGL precision even when building a WebGPU shader.
  const adapter = PIXI.DOMAdapter.get();
  let pipe;
  try {
    PIXI.DOMAdapter.set({ ...adapter, createCanvas: () => ({ getContext: () => null }) });
    pipe = new Pipe(renderer);
  } finally {
    PIXI.DOMAdapter.set(adapter);
  }
  const packed = pipe.getBuffers(pc);
  t.after(() => {
    pipe.destroy();
    pc.destroy();
    textures.forEach(texture => texture.destroy());
    atlas.destroy();
  });

  // WebGPU normalizes the four packed color bytes to the shader's vec4<f32>.
  for (const [name, input] of Object.entries(pipe.defaultShader.gpuProgram.attributeData)) {
    const { format } = packed.geometry.attributes[name];
    assert.equal(format === 'unorm8x4' ? 'float32x4' : format, input.format, name);
  }
  function attribute(name, vertex) {
    const { buffer, stride, offset } = packed.geometry.attributes[name];
    const view = name === 'aColor' ? new Uint32Array(buffer.data.buffer, buffer.data.byteOffset) : buffer.data;
    return view[(offset + vertex * stride) / 4];
  }

  // Pan with an unchanged count, grow past capacity, shrink, hide and return.
  for (const [frame, count] of [2, 2, 5, 1, 0, 3].entries()) {
    for (let i = 0; i < count; i++) {
      const p = pool[i];
      p.texture = textures[fixedUVs ? 1 : (i + frame) % 2];
      p.x = frame * 10 + i;
      p.scaleX = frame + 1;
      p.rotation = (frame + i) / 8;
      p.tint = frame % 2 ? 0x112233 : 0x8899aa;
    }
    const before = pc.particleChildren.length;
    const uv = packed.geometry.attributes.aUV.buffer, previousUpload = uv._updateID;
    updateParticles(pc, pool, count, fixedUVs);
    pipe.execute(pc);
    if (fixedUVs) assert.equal(uv._updateID !== previousUpload, count > before, `UV upload at frame ${frame}`);
    for (let i = 0; i < count; i++) {
      const first = 4 * i;
      assert.equal(attribute('aPosition', first), pool[i].x);
      assert.equal(attribute('aRotation', first), pool[i].rotation);
      assert.equal(attribute('aVertex', first), -4 * pool[i].scaleX);
      assert.equal(attribute('aUV', first), fixedUVs ? 0.5 : ((i + frame) % 2) / 2);
      assert.equal(attribute('aColor', first), pool[i].color >>> 0);
    }
  }
  assert.deepEqual(draws, [12, 12, 30, 6, 18]);
}
