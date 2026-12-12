// Keep the ticker running for input, hover, the minimap and delayed terrain
// detail. Submit the Pixi stage only when the canvas has something new to show.
export function createRenderSchedule(PIXI, app, { detailLayer, applyCam, isPulsing, stats }) {
  const doc = app.canvas.ownerDocument;
  let dirty = true, pending = false, resuming = doc.hidden;
  function invalidate() { dirty = true; }
  function present() {
    if (doc.hidden || (!pending && !isPulsing())) return;
    pending = false;
    const meter = stats?.();
    const start = meter && performance.now();
    app.render();
    if (meter) meter.presented(performance.now() - start);
  }

  // Replace Pixi's automatic low-priority render, after scene and UI updates.
  app.ticker.remove(app.render, app);
  app.ticker.add(present, null, PIXI.UPDATE_PRIORITY.LOW);

  // ResizePlugin queues its resize. Only the renderer event has the new size.
  app.renderer.on('resize', applyCam);
  app.canvas.addEventListener('webglcontextrestored', invalidate);
  doc.addEventListener('visibilitychange', () => { resuming = true; invalidate(); });
  // The high-resolution terrain tile can appear after the camera settles.
  detailLayer.on('childAdded', () => { pending = true; });
  detailLayer.on('childRemoved', () => { pending = true; });

  return {
    get dirty() { return dirty; },
    // Pixi's first elapsedMS after a suspended ticker includes time offscreen.
    elapsed(ms) {
      if (doc.hidden) return null;
      if (resuming) { resuming = false; return 0; }
      return ms;
    },
    invalidate,
    drawn() { dirty = false; pending = true; },
  };
}
