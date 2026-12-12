export function clearLabels(PIXI, renderer, labelPool) {
  if (!labelPool.size) return;
  for (const label of labelPool.values()) label.destroy();
  labelPool.clear();
  // Pixi 8.10.2 can reuse a WebGPU binding to an earlier label when a
  // same-size text texture is recycled. Drop idle textures after teardown.
  if (renderer.type === PIXI.RendererType.WEBGPU) PIXI.TexturePool.clear(true);
}
