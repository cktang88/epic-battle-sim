// After scripts/build_web.sh: node --test web/tests/overview.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';

const wasm = process.env.WASM_PATH || new URL('../battlesim.wasm', import.meta.url);
const skip = !process.env.WASM_PATH && !existsSync(wasm) && 'Build web/battlesim.wasm first';

test('switching figure detail preserves the battle, events, losses and dot owners', { skip }, async () => {
  const module = await WebAssembly.compile(await readFile(wasm));
  const scenario = await readFile(new URL('../../scenarios/tests/hoplite_vs_sparabara.json', import.meta.url));
  async function start() {
    const { exports: w } = await WebAssembly.instantiate(module);
    const ptr = w.input_alloc(scenario.length);
    new Uint8Array(w.memory.buffer, ptr, scenario.length).set(scenario);
    assert.equal(w.sim_load(1, 80000), 0);
    return w;
  }
  const [detail, mixed] = await Promise.all([start(), start()]);
  const copy = (w, ptr, n) => new Float32Array(w.memory.buffer, ptr, n).slice();
  const events = w => {
    const ptr = w.events_json();
    return new TextDecoder().decode(new Uint8Array(w.memory.buffer, ptr, w.text_len()));
  };
  const elements = w => copy(w, w.render_elements(), w.render_elements_len());
  const lattice = w => copy(w, w.render_lattice(), w.render_lattice_len());
  const owners = w => copy(w, w.render_dot_els(), w.render_dots_len() / 6);
  const dots = w => copy(w, w.render_dots(), w.render_dots_len());
  const initialY = elements(mixed)[1];
  let delivered = 0;

  // First zoom in while paused, then return to detail directly by advancing.
  for (const [count, figures, reveal] of [[2, true, true], [100, false, false], [40, false, true],
    [3, true, true], [45, false, false], [2, true, true]]) {
    assert.equal(mixed.sim_ticks(count, figures), detail.sim_ticks(count, true));
    const batch = events(mixed);
    assert.equal(batch, events(detail));
    delivered += JSON.parse(batch).length;
    assert.deepEqual(elements(mixed), elements(detail));
    assert.deepEqual(lattice(mixed), lattice(detail));
    assert.equal(mixed.render_fallen_len(), detail.render_fallen_len());
    if (!reveal) continue;
    // Only the visible locations may differ. Requesting dots without another
    // tick must place survivors at their current cells, not at the old zoom.
    const visible = dots(mixed);
    assert.deepEqual(owners(mixed), owners(detail));
    assert.deepEqual(dots(mixed), visible);
    if (!figures) {
      assert.ok(mixed.render_fallen_len() > 0, 'casualties during overview');
      const y = elements(mixed)[1];
      assert.ok(Math.abs(visible[1] - y) < Math.abs(visible[1] - initialY), 'stale survivor after zoom');
    }
  }
  assert.ok(delivered > 0, 'fixture emitted no events');
});
