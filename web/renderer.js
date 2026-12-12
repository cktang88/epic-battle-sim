// Pixi 8.10 probes the preferred backend and can select WebGL if no adapter
// exists. A failure later in device or canvas creation needs a fresh app.
export async function createViewer(PIXI, browser, resolution) {
  const preferred = new URLSearchParams(browser.location.search).get('renderer');
  const tryGPU = preferred !== 'webgl' && browser.isSecureContext && !!browser.navigator.gpu;
  async function start(preference) {
    const app = new PIXI.Application();
    try {
      await app.init({
        resizeTo: browser, background: '#1a1c20', backgroundAlpha: 1, antialias: true,
        resolution, autoDensity: true, preference, powerPreference: 'high-performance',
        // The viewer picks units in world coordinates with native pointer events.
        eventMode: 'none', eventFeatures: { move: false, globalMove: false, click: false, wheel: false },
      });
    } catch (error) {
      // Application.init only attaches the renderer once its systems are ready.
      if (app.renderer) app.destroy(true);
      else app.stage.destroy();
      throw error;
    }
    const backend = app.renderer.type === PIXI.RendererType.WEBGPU ? 'WebGPU' : 'WebGL';
    return { app, backend };
  }
  if (tryGPU) {
    try { return await start('webgpu'); } catch (error) {
      // Pixi can retry WebGPU for preference 'webgl' when GL is absent.
      if (!PIXI.isWebGLSupported()) throw error;
      console.warn('WebGPU initialization failed. Retrying with WebGL.', error);
    }
  }
  if (preferred === 'webgl' && !PIXI.isWebGLSupported()) {
    throw new Error('WebGL was requested but is unavailable. Remove the renderer override to try WebGPU.');
  }
  return start('webgl');
}

export function pixelRatio(browser, option) {
  return option === 2 ? Math.min(2, browser.devicePixelRatio || 1) : 1;
}
