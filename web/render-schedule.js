// Keep the ticker running for input, hover, the minimap and delayed terrain
// detail. Submit the Pixi stage only when the canvas has something new to show.
export function createRenderSchedule(PIXI, app, { detailLayer, applyCam, isPulsing }) {
  let dirty = true, pending = false;
  function invalidate() { dirty = true; }
  function present() {
    if (!pending && !isPulsing()) return;
    pending = false;
    app.render();
  }

  // Replace Pixi's automatic low-priority render, after scene and UI updates.
  app.ticker.remove(app.render, app);
  app.ticker.add(present, null, PIXI.UPDATE_PRIORITY.LOW);

  // ResizePlugin queues its resize. Only the renderer event has the new size.
  app.renderer.on('resize', applyCam);
  app.canvas.addEventListener('webglcontextrestored', invalidate);
  app.canvas.ownerDocument.addEventListener('visibilitychange', invalidate);
  // The high-resolution terrain tile can appear after the camera settles.
  detailLayer.on('childAdded', () => { pending = true; });
  detailLayer.on('childRemoved', () => { pending = true; });

  return {
    get dirty() { return dirty; },
    invalidate,
    drawn() { dirty = false; pending = true; },
  };
}
