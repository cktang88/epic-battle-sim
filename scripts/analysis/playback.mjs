// node scripts/analysis/playback.mjs [engine.wasm] [--scenario path/to/file.json]
// One virtual second at 60 Hz per row. Run requests back to back, with no
// sleep or browser. Idle display frames cost no worker round trip.
import { readFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { connect } from '../../web/engine.js';
import { PlaybackClock } from '../../web/playback.js';
import { NodeWorker } from '../../web/tests/node-worker.mjs';

const { positionals, values } = parseArgs({ allowPositionals: true, options: { scenario: { type: 'string' } } });
const wasm = positionals[0] || process.env.WASM_PATH || new URL('../../web/battlesim.wasm', import.meta.url);
const path = values.scenario || fileURLToPath(new URL('../../scenarios/tests/hoplite_vs_sparabara.json', import.meta.url));
const scene = JSON.parse(await readFile(path, 'utf8'));
if (!values.scenario) {
  // Same synthetic 80-element, 76,000-figure scene as wasm_boundary.mjs.
  scene.map.width = 10000;
  for (const cmd of scene.oob) {
    cmd.units = Array.from({ length: 40 }, (_, i) => ({ ...cmd.units[0], at: [125 + i * 250, cmd.units[0].at[1]] }));
    if (cmd.initial.target) cmd.initial.target[0] = scene.map.width / 2;
  }
}
const dem = scene.map.dem?.file ? await readFile(resolve(dirname(path), scene.map.dem.file)) : new Uint8Array();
const load = { src: JSON.stringify(scene), dem, seed: 1, budget: 80000 };
globalThis.Worker = NodeWorker;
const worker = await connect(await WebAssembly.compile(await readFile(wasm)));
if (worker.wasm) throw Error('Worker unavailable, refusing to time synchronous fallback');

async function measure(speed, figures) {
  let frame = await worker.request({ load });
  const clock = new PlaybackClock(frame.meta.dt);
  let fallen = 0, nextSummary = 30, frames = 0;
  const latencies = [];
  const start = performance.now();
  while (frames < 60 && !frame.ended) {
    frames++;
    clock.accrue(1000 / 60, speed);
    const ticks = clock.take();
    if (!ticks) continue;
    const begin = performance.now();
    frame = await worker.request({ ticks, figures, fallenFrom: figures ? fallen : undefined, summary: frames >= nextSummary });
    latencies.push(performance.now() - begin);
    if (frame.fallen) fallen += frame.fallen.length / 3;
    if (frame.summary) nextSummary += 30;
  }
  const elapsed = performance.now() - start;
  latencies.sort((a, b) => a - b);
  const p95 = latencies[Math.ceil(0.95 * latencies.length) - 1];
  return {
    speed, view: figures ? 'close' : 'overview', simSeconds: frame.t,
    requests: latencies.length, idle: frames - latencies.length,
    msPerFrame: +(elapsed / frames).toFixed(3), p95RequestMs: p95?.toFixed(3),
    headroom: latencies.length ? (frames * 1000 / 60 / elapsed).toFixed(2) + '×' : 'n/a',
  };
}

try {
  const first = await worker.request({ load });
  await worker.request({ ticks: 5, figures: true });
  console.log(values.scenario || 'Synthetic scene', first.meta.els.length, 'elements, dt', first.meta.dt);
  const rows = [];
  for (const speed of [60, 100]) {
    for (const figures of [false, true]) rows.push(await measure(speed, figures));
  }
  console.table(rows);
  console.log('Headroom divides the display time budget by worker round-trip time, excluding rendering.');
  console.log('Peak process RSS including the worker', (process.resourceUsage().maxRSS / 1024).toFixed(1), 'MiB');
} finally {
  worker.close();
}
