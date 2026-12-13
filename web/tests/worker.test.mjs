// No browser or server. This uses the real worker, transferred buffers and WASM.
import { readFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import assert from 'node:assert/strict';
import test from 'node:test';
import { NodeWorker } from './node-worker.mjs';
import { assertFlankOrder, legionScenario } from './second-front-fixture.mjs';
import { connect } from '../engine.js';
import { PlaybackClock } from '../playback.js';

const path = process.env.WASM_PATH || new URL('../battlesim.wasm', import.meta.url);
const skip = !process.env.WASM_PATH && !existsSync(path) && 'Build web/battlesim.wasm first';

test('module worker delivers the same ticks and zoom snapshots as local WASM', { skip }, async t => {
  const original = globalThis.Worker;
  globalThis.Worker = NodeWorker;
  t.after(() => { globalThis.Worker = original; });
  const module = await WebAssembly.compile(await readFile(path));
  const worker = await connect(module);
  t.after(() => worker.close());
  assert.ok(!worker.wasm, 'test requires an actual worker');
  const local = await connect(module, true);
  const src = await readFile(legionScenario, 'utf8');
  const load = { src, dem: new Uint8Array(), seed: 1, budget: 80000 };
  const start = await worker.request({ load });
  assert.deepEqual(start, local.request({ load }));
  const clock = new PlaybackClock(start.meta.dt);
  let time = 0;
  for (const speed of [60, 100]) {
    for (let i = 0; i < 60; i++) {
      clock.accrue(1000 / 60, speed);
      const ticks = clock.take();
      if (ticks) {
        const command = { ticks, figures: i >= 50 };
        assert.deepEqual(await worker.request(command), local.request(command));
      }
    }
    time += speed;
    assert.equal((await worker.request({})).t, time);
  }

  const skipCommand = { skip: 600, summary: true, selected: 0, figures: true, fallenFrom: 0 };
  const jumped = await worker.request(skipCommand);
  assert.deepEqual(jumped, local.request(skipCommand));
  assertFlankOrder(jumped.events);
  assert.equal(jumped.t, time + 600);
  const paused = await worker.request({ figures: true, fallenFrom: jumped.fallen.length / 3 });
  assert.deepEqual(paused.events, []);
  assert.equal(paused.fallen, undefined);
  assert.deepEqual(jumped.D, paused.D);
  assert.ok(start.R.byteLength > 0);

  const { simMs, ...measured } = await worker.request({ ticks: 1, timing: true });
  assert.ok(Number.isFinite(simMs) && simMs >= 0);
  assert.deepEqual(measured, local.request({ ticks: 1 }));

  // A new scenario can supersede a jump without applying its late result.
  const pending = worker.request({ skip: 3600 });
  await assert.rejects(worker.request({ ticks: 1 }), /in flight/);
  worker.close();
  await assert.rejects(pending, /replaced/);
});
