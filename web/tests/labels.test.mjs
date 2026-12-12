import test from 'node:test';
import assert from 'node:assert/strict';
import * as PIXI from '../vendor/pixi.min.mjs';
import { clearLabels } from '../labels.js';

for (const backend of ['WEBGPU', 'WEBGL']) {
  test(`${backend} releases labels and only WebGPU discards recycled text textures`, t => {
    t.after(() => PIXI.TexturePool.clear(true));
    const renderer = {
      type: PIXI.RendererType[backend], uid: 1,
      runners: { resolutionChange: { add() {} } },
      canvasText: new PIXI.CanvasTextSystem({}),
    };
    // Attach a real pooled texture without drawing text to a browser canvas.
    const label = new PIXI.Text({ text: 'Example' });
    const texture = PIXI.TexturePool.getOptimalTexture(128, 32);
    const { source } = texture;
    new PIXI.CanvasTextPipe(renderer).initGpuText(label).texture = texture;
    const labels = new Map([['unit', label]]);
    clearLabels(PIXI, renderer, labels);
    assert.equal(label.destroyed, true);
    assert.equal(labels.size, 0);
    assert.equal(source.destroyed, backend === 'WEBGPU');

    const next = PIXI.TexturePool.getOptimalTexture(128, 32);
    assert.equal(next === texture, backend === 'WEBGL');
    PIXI.TexturePool.returnTexture(next);
    clearLabels(PIXI, renderer, labels);
    assert.equal(next.source.destroyed, false, 'empty label pool leaves idle textures intact');
  });
}
