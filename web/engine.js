// The worker owns the world. Only independent snapshots cross to the viewer.
// Never retain a view of WASM memory across another allocating export.
export function engine(wasm) {
  const input = (ptr, bytes) => new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
  const text = ptr => new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, ptr, wasm.text_len()));
  const json = ptr => JSON.parse(text(ptr));
  const floats = (ptr, n) => new Float32Array(wasm.memory.buffer, ptr, n).slice();
  const elements = () => floats(wasm.render_elements(), wasm.render_elements_len());
  let dt;

  return function run({ load, ticks = 0, skip = 0, until, figures, fallenFrom, summary, selected, timing }) {
    const result = {};
    if (load) {
      const { src, dem, seed, budget } = load;
      const bytes = new TextEncoder().encode(src);
      input(wasm.dem_alloc(dem.length), dem);
      input(wasm.input_alloc(bytes.length), bytes);
      if (wasm.sim_load(seed, budget)) throw new Error(text(wasm.error_ptr()));
      const meta = result.meta = json(wasm.meta_json());
      dt = meta.dt;
      result.elevation = floats(wasm.terrain_elev(), meta.gw * meta.gh);
      result.menPerDot = wasm.men_per_dot();
      result.stride = wasm.render_stride();
      result.cellStride = wasm.lattice_stride();
    }
    if (until !== undefined) skip = Math.max(0, until - wasm.sim_time());
    if (skip) {
      // Keep a minute-spaced trail for dust, trampling and movement arrows.
      // Integrate the world exactly, and re-seat figures only at the destination.
      result.trail = [];
      const chunk = Math.ceil(60 / dt);
      for (let left = Math.ceil(skip / dt); left > 0 && !wasm.sim_ended(); left -= chunk) {
        wasm.sim_ticks(Math.min(left, chunk), false);
        if (left > chunk && !wasm.sim_ended()) result.trail.push({ t: wasm.sim_time(), R: elements() });
      }
    }
    if (ticks) {
      const start = timing && performance.now();
      wasm.sim_ticks(ticks, figures);
      if (timing) result.simMs = performance.now() - start;
    }
    result.t = wasm.sim_time();
    result.ended = !!wasm.sim_ended();
    result.R = elements();
    result.L = floats(wasm.render_lattice(), wasm.render_lattice_len());
    if (figures) {
      result.D = floats(wasm.render_dots(), wasm.render_dots_len());
      result.E = floats(wasm.render_dot_els(), result.D.length / 6);
      if (fallenFrom !== undefined) {
        result.includesFallen = true;
        const n = wasm.render_fallen_len() - fallenFrom * 3;
        if (n > 0) result.fallen = floats(wasm.render_fallen() + fallenFrom * 12, n);
      }
    }
    result.events = json(wasm.events_json());
    if (summary || result.ended || load || skip) result.summary = json(wasm.summary_json());
    if (selected >= 0) result.inspect = { index: selected, data: json(wasm.element_json(selected)) };
    return result;
  };
}

// One pending request keeps a slow engine from accumulating obsolete frames.
// A scenario change cancels the old worker, including a long jump in progress.
export async function connect(module, synchronous = false) {
  if (!synchronous && typeof Worker !== 'undefined') {
    let worker;
    let pending;
    try {
      worker = new Worker(new URL('./sim-worker.js', import.meta.url), { type: 'module' });
      const request = message => new Promise((resolve, reject) => {
        if (pending) throw new Error('Simulation request already in flight');
        pending = { resolve, reject };
        worker.postMessage(message);
      });
      const fail = error => { pending?.reject(error); pending = null; };
      worker.onerror = e => fail(new Error(e.message || 'Simulation worker failed'));
      worker.onmessageerror = () => fail(new Error('Could not read simulation snapshot'));
      worker.onmessage = ({ data }) => {
        if (data.error) fail(new Error(data.error));
        else { pending?.resolve(data); pending = null; }
      };
      await request({ module });
      return { request, close() { worker.terminate(); fail(new Error('Scenario replaced')); } };
    } catch (error) {
      worker?.terminate();
      console.warn('Using the local simulation engine', error);
    }
  }
  // Module workers are optional. ?sync=1 also exposes the raw exports for
  // local debugging and deterministic, synchronous screenshot scripts.
  const { exports: wasm } = await WebAssembly.instantiate(module);
  return { wasm, request: engine(wasm), close() {} };
}
