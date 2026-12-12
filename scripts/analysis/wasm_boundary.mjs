// node scripts/analysis/wasm_boundary.mjs [candidate.wasm] [reference.wasm]
// Run after scripts/build_web.sh. Optional reference should use the same engine
// with the original bridge. Node 18+, synthetic fixture only, no browser or GPU.
// For matched total time and peak process RSS in separate Node processes:
// node scripts/analysis/wasm_boundary.mjs --matched candidate.wasm reference.wasm
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const root = new URL('../../', import.meta.url);
const micro = JSON.parse(await readFile(new URL('scenarios/tests/hoplite_vs_sparabara.json', root)));
const open = async path => (await WebAssembly.instantiate(await readFile(path))).instance.exports;
const text = (w, ptr) => new TextDecoder().decode(new Uint8Array(w.memory.buffer, ptr, w.text_len()));

function load(w, scenario, budget) {
  const bytes = new TextEncoder().encode(JSON.stringify(scenario));
  const ptr = w.input_alloc(bytes.length);
  new Uint8Array(w.memory.buffer, ptr, bytes.length).set(bytes);
  w.dem_alloc(0);
  if (w.sim_load(1, budget)) throw Error(text(w, w.error_ptr()));
}

// Copy views immediately. Any subsequent WASM call can grow and detach memory.
function snapshot(w, checkLengths) {
  const lengths = () => [w.render_elements_len(), w.render_lattice_len(), w.render_dots_len(), w.render_fallen_len()];
  const before = checkLengths && lengths();
  const copy = (ptr, count) => new Float32Array(w.memory.buffer, ptr, count).slice();
  const elements = copy(w.render_elements(), w.render_elements_len());
  const lattice = copy(w.render_lattice(), w.render_lattice_len());
  const dots = copy(w.render_dots(), w.render_dots_len());
  const owners = copy(w.render_dot_els(), dots.length / 6);
  const fallen = copy(w.render_fallen(), w.render_fallen_len());
  if (checkLengths) assert.deepEqual(lengths(), before, 'lengths must be correct before the first draw');
  for (let i = 0; i < owners.length; ++i) {
    assert.equal(dots[6 * i + 3], elements[w.render_stride() * owners[i] + 5], 'dot side and owner');
  }
  return { elements, lattice, dots, owners, fallen };
}

function verify(w, candidate) {
  const results = [];
  for (const budget of [80000, 0, 300]) {
    load(w, micro, budget);
    const meta = text(w, w.meta_json());
    assert.equal(JSON.parse(meta).els.length, 2);
    let changed = false, casualties = false, events = 0;
    for (const seconds of [null, 2, 0, 60, 120, 240, 480, 3600, 0]) {
      if (seconds !== null) w.sim_advance(seconds);
      const frame = snapshot(w, candidate);
      assert.equal(frame.elements.length, 2 * w.render_stride());
      if (seconds === null) assert.equal(frame.owners.length, budget ? Math.min(1900, Math.round(900 / w.men_per_dot()) + Math.round(1000 / w.men_per_dot())) : 0);
      if (seconds === 2) w.memory.grow(1);
      const delivered = text(w, w.events_json());
      events += JSON.parse(delivered).length;
      const summary = text(w, w.summary_json());
      assert.equal(text(w, w.events_json()), '[]', 'events must only be delivered once');
      assert.deepEqual(snapshot(w, false), frame, 'redrawing changed a frame');
      if (seconds !== null && frame.elements[1] !== results.at(-1).frame.elements[1]) changed = true;
      casualties ||= frame.fallen.length > 0;
      results.push({ frame, delivered, summary, meta });
    }
    assert.ok(changed && events > 0);
    assert.equal(casualties, budget > 0);
  }
  return results;
}

// Exercise the same close-zoom payload calls as a 60 Hz viewer using whole dt
// ticks. These CPU timings exclude JS drawing, DOM work and frame scheduling.
const scene = structuredClone(micro);
scene.map.width = 10000;
for (const cmd of scene.oob) {
  cmd.units = Array.from({ length: 40 }, (_, i) => ({ ...cmd.units[0], at: [125 + i * 250, cmd.units[0].at[1]] }));
  if (cmd.initial.target) cmd.initial.target[0] = scene.map.width / 2;
}

function sample(w, speed, matched = false) {
  load(w, scene, 80000);
  let phase = 0, advance = 0, json = 0, packing = 0;
  const events = [], checks = [];
  const cpuStart = matched && process.threadCpuUsage?.();
  const wallStart = performance.now();
  for (let frame = 1; frame <= 60; ++frame) {
    phase += speed;
    if (phase >= 60 * scene.dt) {
      phase -= 60 * scene.dt;
      const start = performance.now();
      w.sim_advance(scene.dt);
      const end = performance.now();
      advance += end - start;
      events.push(JSON.parse(text(w, w.events_json())));
      json += performance.now() - end;
    }
    const start = performance.now();
    w.render_lattice();
    w.render_elements(); // main draw
    w.render_elements(); // close-up figures
    w.render_dots();
    w.render_dot_els();
    w.render_elements(); // effects
    packing += performance.now() - start;
    if (frame % 30 === 0) {
      const begin = performance.now();
      checks.push(JSON.parse(text(w, w.summary_json())));
      json += performance.now() - begin;
    }
  }
  const wall = performance.now() - wallStart;
  const cpu = cpuStart && process.threadCpuUsage(cpuStart);
  assert.equal(w.sim_time(), speed);
  if (!matched) return { advance, packing, json, boundary: packing + json };

  // Digest the final buffers and every event batch and summary outside the timer.
  const hash = createHash('sha256');
  for (const name of ['elements', 'lattice', 'dots', 'dot_els', 'fallen']) {
    const ptr = w[`render_${name}`]();
    const count = name === 'dot_els' ? w.render_dots_len() / 6 : w[`render_${name}_len`]();
    hash.update(new Uint8Array(w.memory.buffer, ptr, count * 4));
  }
  hash.update(JSON.stringify({ events, checks }));
  return { speed, wall, cpu: cpu && (cpu.user + cpu.system) / 1000, digest: hash.digest('hex') };
}

// Warm up each speed once and reverse the timed order between repetitions.
async function isolated(path) {
  const w = await open(path);
  for (const speed of [60, 100]) sample(w, speed, true);
  const samples = [100, 60, 60, 100].map(speed => sample(w, speed, true));
  return { samples, peakMiB: process.resourceUsage().maxRSS / 1024, linearMiB: w.memory.buffer.byteLength / 2 ** 20 };
}

function compare(paths) {
  assert.equal(paths.length, 2, 'Usage: wasm_boundary.mjs --matched candidate.wasm reference.wasm');
  const script = fileURLToPath(import.meta.url);
  // Separate processes isolate JIT and memory peaks. Balance run-order effects.
  const runs = [1, 0, 0, 1].map(index => {
    const result = execFileSync(process.execPath, [script, '--isolated', paths[index]], { encoding: 'utf8' });
    return { build: index ? 'reference' : 'candidate', ...JSON.parse(result) };
  });
  const rows = [];
  for (const speed of [60, 100]) {
    const trials = runs.flatMap(run => run.samples.filter(s => s.speed === speed).map(s => ({ ...s, build: run.build })));
    assert.equal(new Set(trials.map(t => t.digest)).size, 1, `Output mismatch at ${speed}×`);
    console.log(`${speed}× matched SHA-256 ${trials[0].digest}`);
    for (const metric of ['wall', 'cpu']) {
      if (trials[0][metric] == null) continue; // threadCpuUsage needs recent Node.
      const median = build => {
        const times = trials.filter(t => t.build === build).map(t => t[metric]).sort((a, b) => a - b);
        return (times[1] + times[2]) / 2;
      };
      const reference = median('reference'), candidate = median('candidate');
      rows.push({ speed, metric, referenceMs: +reference.toFixed(2), candidateMs: +candidate.toFixed(2), throughput: (reference / candidate).toFixed(2) + '×' });
    }
  }
  console.log('Direct WASM, 80 elements and 76,000 dots. Median of four 60-frame runs, excluding worker and rendering.');
  console.table(rows);
  console.log('Peak Node process RSS and final WASM linear memory in MiB');
  console.table(runs.map(({ build, peakMiB, linearMiB }) => ({ build, peakMiB: +peakMiB.toFixed(2), linearMiB })));
}

const [mode, ...args] = process.argv.slice(2);
if (mode === '--matched') {
  compare(args);
} else if (mode === '--isolated') {
  console.log(JSON.stringify(await isolated(args[0])));
} else {
  const modules = await Promise.all([mode ?? new URL('web/battlesim.wasm', root), args[0]].filter(Boolean).map(open));
  boundary(modules);
}

function boundary(modules) {
  const frames = verify(modules[0], true);
  if (modules[1]) assert.deepEqual(frames, verify(modules[1], false), 'reference output mismatch');
  console.log(`Verified ${frames.length} snapshots, reloads, memory growth, lengths and event delivery${modules[1] ? ' against reference' : ''}.`);
  console.log('80 elements, 76,000 initial dots. Median milliseconds per 60 frames after warm-up.');
  const rows = [];
  for (const speed of [60, 100]) {
    const trials = modules.map(() => []);
    for (let rep = 0; rep <= 3; ++rep) {
      modules.forEach((w, i) => {
        const timing = sample(w, speed);
        if (rep) trials[i].push(timing);
      });
    }
    trials.forEach((samples, i) => {
      const row = { speed, build: i ? 'reference' : 'candidate' };
      for (const key of Object.keys(samples[0])) row[key] = +samples.map(s => s[key]).sort((a, b) => a - b)[1].toFixed(2);
      rows.push(row);
    });
  }
  console.table(rows);
}
