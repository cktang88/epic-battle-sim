// After scripts/build_web.sh: node --test web/tests/engine.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { connect } from '../engine.js';
import { assertFlankOrder, legionScenario } from './second-front-fixture.mjs';

const path = process.env.WASM_PATH || new URL('../battlesim.wasm', import.meta.url);
const skip = !process.env.WASM_PATH && !existsSync(path) && 'Build web/battlesim.wasm first';

test('skips, direct ticks and paused zoom deliver independent snapshots', { skip }, async () => {
  const module = await WebAssembly.compile(await readFile(path));
  const src = await readFile(legionScenario, 'utf8');
  const load = { src, dem: new Uint8Array(), seed: 1, budget: 80000 };
  const { request: run, wasm } = await connect(module, true);
  const { request: direct } = await connect(module, true);
  const start = run({ load });
  assert.deepEqual(start, direct({ load }));
  assert.equal(start.elevation.length, start.meta.gw * start.meta.gh);
  assert.equal(start.R.length, start.meta.els.length * start.stride);
  assert.equal(start.summary.summary.t, 0);

  // A fractional last tick rounds forward. Trail samples exclude the destination.
  const jump = run({ skip: 539, selected: 0 });
  const stepped = direct({ ticks: 270, figures: true, selected: 0, summary: true });
  assert.equal(jump.t, 540);
  assert.deepEqual(jump.trail.map(s => s.t), [60, 120, 180, 240, 300, 360, 420, 480]);
  assertFlankOrder(jump.events);
  for (const key of ['t', 'R', 'L', 'events', 'summary', 'inspect']) {
    assert.deepEqual(jump[key], stepped[key], key);
  }
  assert.equal(jump.inspect.data.name, start.meta.els[0].name);
  assert.equal(jump.D, undefined);
  assert.equal(stepped.includesFallen, undefined);

  const zoom = run({ figures: true, fallenFrom: 0 });
  assert.equal(zoom.t, jump.t);
  assert.deepEqual(zoom.events, []);
  assert.equal(zoom.D.length, zoom.E.length * 6);
  assert.deepEqual(zoom.E, stepped.E);
  assert.ok(zoom.fallen.length > 0);
  const fallenFrom = zoom.fallen.length / 3;
  const unchanged = run({ figures: true, fallenFrom });
  assert.equal(unchanged.includesFallen, true);
  assert.equal(unchanged.fallen, undefined);

  // Old views into WASM detach on growth. Returned frames and every sample
  // in a trail must remain usable even after the next request overwrites buffers.
  const saved = structuredClone([start, jump, zoom]);
  wasm.memory.grow(1);
  const next = run({ until: 601, figures: true, fallenFrom });
  assert.equal(next.t, 602);
  assert.deepEqual(next.trail.map(s => s.t), [600]);
  assert.ok(next.fallen?.length > 0, 'new casualties since the paused zoom');
  const all = run({ until: 540, figures: true, fallenFrom: 0 });
  assert.equal(all.t, next.t);
  assert.deepEqual(all.events, []);
  assert.deepEqual(next.fallen, all.fallen.slice(fallenFrom * 3));
  assert.deepEqual([start, jump, zoom], saved);
});
