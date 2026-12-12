// node scripts/analysis/playback.mjs [engine.wasm] [--contact | --scenario path/to/file.json]
// One virtual second at 60 Hz per row. Run requests back to back, with no
// sleep or browser. Idle display frames cost no worker round trip.
import { readFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { connect } from '../../web/engine.js';
import { PlaybackClock } from '../../web/playback.js';
import { NodeWorker } from '../../web/tests/node-worker.mjs';

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: { scenario: { type: 'string' }, contact: { type: 'boolean' }, help: { type: 'boolean' } },
});
if (values.help) {
  console.log(`node scripts/analysis/playback.mjs [engine.wasm] [--contact | --scenario path/to/file.json]
Default runs 80 synthetic elements starting 300 m apart at 60× and 100×.
--contact moves the same lines to 12 m apart to exercise melee and casualties.
--scenario loads a supplied scenario and its terrain without changing deployment.`);
  process.exit(0);
}
if (values.contact && values.scenario !== undefined) {
  console.error('--contact and --scenario cannot be combined');
  process.exit(1);
}
const wasm = positionals[0] || process.env.WASM_PATH || new URL('../../web/battlesim.wasm', import.meta.url);
const path = values.scenario || fileURLToPath(new URL('../../scenarios/tests/hoplite_vs_sparabara.json', import.meta.url));
const scene = JSON.parse(await readFile(path, 'utf8'));
if (!values.scenario) {
  // Same synthetic 80-element, 76,000-figure scene as wasm_boundary.mjs.
  scene.map.width = 10000;
  for (const [side, cmd] of scene.oob.entries()) {
    const y = values.contact ? [1006, 994][side] : cmd.units[0].at[1];
    cmd.units = Array.from({ length: 40 }, (_, i) => ({ ...cmd.units[0], at: [125 + i * 250, y] }));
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
  const stride = frame.stride;
  let fallen = 0, events = 0, nextSummary = 30, frames = 0;
  const latencies = [];
  let sim = 0;
  while (frames < 60 && !frame.ended) {
    frames++;
    clock.accrue(1000 / 60, speed);
    const ticks = clock.take();
    if (!ticks) continue;
    const begin = performance.now();
    frame = await worker.request({ ticks, figures, fallenFrom: figures ? fallen : undefined, summary: frames >= nextSummary, timing: true });
    latencies.push(performance.now() - begin);
    sim += frame.simMs;
    events += frame.events.length;
    if (frame.fallen) fallen += frame.fallen.length / 3;
    if (frame.summary) nextSummary += 30;
  }
  const elapsed = latencies.reduce((sum, ms) => sum + ms, 0);
  const perFrame = ms => frames ? +(ms / frames).toFixed(3) : null;
  // Current action at offset 12, Act::Melee = 4. Overview omits fallen markers.
  let melee = 0;
  for (let i = 12; i < frame.R.length; i += stride) if (frame.R[i] === 4) melee++;
  latencies.sort((a, b) => a - b);
  const p95 = latencies[Math.ceil(0.95 * latencies.length) - 1];
  return {
    speed, view: figures ? 'close' : 'overview', simSeconds: frame.t,
    requests: latencies.length, idle: frames - latencies.length, melee, events, fallen: figures ? fallen : '—',
    simMs: perFrame(sim), otherMs: perFrame(elapsed - sim), msPerFrame: perFrame(elapsed), p95RequestMs: p95?.toFixed(3),
    headroom: latencies.length ? (frames * 1000 / 60 / elapsed).toFixed(2) + '×' : 'n/a',
  };
}

try {
  const first = await worker.request({ load });
  await worker.request({ ticks: 5, figures: true });
  console.log(values.scenario || (values.contact ? 'Synthetic contact' : 'Synthetic scene'), first.meta.els.length, 'elements, dt', first.meta.dt);
  const rows = [];
  for (const speed of [60, 100]) {
    for (const figures of [false, true]) rows.push(await measure(speed, figures));
  }
  console.table(rows);
  console.log('Per virtual frame, simMs covers WASM ticks and otherMs covers the rest of the worker round trip. P95 is per request.');
  console.log('Headroom divides the display time budget by worker round-trip time, excluding rendering.');
  console.log('Peak process RSS including the worker', (process.resourceUsage().maxRSS / 1024).toFixed(1), 'MiB');
} finally {
  worker.close();
}
