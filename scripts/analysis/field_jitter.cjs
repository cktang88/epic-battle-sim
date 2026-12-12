#!/usr/bin/env node
'use strict';
// Compare two directories of .snap files recorded every 30 seconds.
// Use the same seed and scenario in both directories. Older recordings
// omit the seed, so verify it in the accompanying run reports when present.
const fs = require('node:fs');
const path = require('node:path');
const readline = require('node:readline');
const assert = require('node:assert/strict');

const tenths = x => Math.round(10*x);
const pct = (n, d) => d ? (100*n/d).toFixed(5) : '';
const meters = (u, v) => Math.hypot(u.x-v.x, u.y-v.y);
const squaredDm = (u, v) => (tenths(u.x)-tenths(v.x))**2 + (tenths(u.y)-tenths(v.y))**2;
const turn = (u, v) => Math.abs((tenths(u.f)-tenths(v.f)+5400)%3600-1800);
const eligible = u => u.a === 'Moving' && !u.k.length &&
  Math.hypot(u.x-u.gx, u.y-u.gy) > Math.max(20, Math.hypot(u.w, u.d)/2);

async function* snapshots(file) {
  const input = fs.createReadStream(file,{highWaterMark: 1024*1024});
  const lines = readline.createInterface({input, crlfDelay: Infinity});
  let expected = 0, ended = false;
  try {
    for await (const line of lines) {
      assert(!ended, file+' contains data after end');
      const rec = JSON.parse(line);
      if (rec.type === 'event') continue;
      if (rec.type === 'end') {
        assert.equal(rec.t, expected-30, file+' has an unexpected duration');
        ended = true;
        continue;
      }
      assert.equal(rec.type, 'snap');
      assert.equal(rec.t, expected, file+' needs a complete 30-second cadence starting at zero');
      expected += 30;
      yield rec;
    }
    assert(ended && expected > 0, file+' is incomplete');
  } finally {
    lines.close();
    input.destroy();
  }
}

function emptyRow() {
  return {
    active_intervals:0, near_intervals_le_1m:0, near_heading_changes_gt_165deg:0,
    heading_pct_of_near:0, heading_units:0, heading_runs_ge_3:0,
    longest_heading_run_intervals:0, matched_near_intervals:0, matched_heading_changes:0,
    eligible_moving_240s_windows:0, moving_path_le_4m_windows:0, slow_pct_of_eligible_moving:0,
    slow_episodes:0, slow_units:0, slow_union_unit_seconds:0, longest_slow_episode_s:0,
    matched_moving_240s_windows:0, matched_slow_windows:0
  };
}

class Run {
  constructor() {
    this.count = emptyRow();
    this.prev = new Map();
    this.headingUnits = new Set();
    this.lastSlow = new Map();
  }
  read(frame) {
    const c = this.count, next = new Map();
    for (const u of frame.els) {
      if (u.m <= 0 || !['Steady','Shaken'].includes(u.st)) continue;
      assert(Number.isInteger(u.i) && [u.x,u.y,u.f,u.m].every(Number.isFinite), 'invalid active sample');
      if (u.a === 'Moving') assert([u.gx,u.gy,u.w,u.d].every(Number.isFinite) && Array.isArray(u.k), 'invalid moving sample');
      assert(!next.has(u.i), 'duplicate unit ID');
      const p = this.prev.get(u.i);
      const e = {u,run:0,near:false,slow:false,window:false};
      next.set(u.i,e);
      if (p) {
        assert(p.u.s === u.s && p.u.n === u.n, 'unit identity changed');
        c.active_intervals++;
        e.near = squaredDm(p.u,u) <= 100;
        if (e.near) c.near_intervals_le_1m++;
        if (e.near && turn(p.u,u) > 1650) {
          c.near_heading_changes_gt_165deg++;
          this.headingUnits.add(u.i);
          e.run = p.run+1;
          if (e.run === 3) c.heading_runs_ge_3++;
          c.longest_heading_run_intervals = Math.max(c.longest_heading_run_intervals,e.run);
        }
      }
      if (!eligible(u)) continue;
      // The current step and previous seven steps describe nine consecutive samples.
      e.steps = p?.steps && p.u.gx === u.gx && p.u.gy === u.gy
        ? [...p.steps.slice(-7), meters(p.u,u)] : [];
      if (e.steps.length < 8) continue;
      e.window = true;
      c.eligible_moving_240s_windows++;
      if (e.steps.reduce((a,b) => a+b,0) > 4) continue;
      e.slow = true;
      c.moving_path_le_4m_windows++;
      // Count the union of overlapping windows separately for each unit.
      const last = this.lastSlow.get(u.i), start = frame.t-240;
      if (!last || last.end < start) {
        c.slow_episodes++;
        c.slow_union_unit_seconds += 240;
        this.lastSlow.set(u.i,{start,end:frame.t});
      } else {
        c.slow_union_unit_seconds += frame.t-last.end;
        last.end = frame.t;
      }
      c.longest_slow_episode_s = Math.max(c.longest_slow_episode_s,frame.t-this.lastSlow.get(u.i).start);
    }
    this.prev = next;
    c.heading_units = this.headingUnits.size;
    c.slow_units = this.lastSlow.size;
  }
}

async function compare(dirs, name, seed) {
  for (const dir of dirs) {
    const report = path.join(dir,name+'.json');
    if (fs.existsSync(report)) {
      const {battles} = JSON.parse(fs.readFileSync(report,'utf8'));
      assert(Array.isArray(battles) && battles.length === 1 && battles[0].scenario === name &&
        battles[0].runs === 1 && battles[0].seed0 === seed-1,name+' requires matching single-seed reports');
    }
  }
  const inputs = dirs.map(d => snapshots(path.join(d,name+'.snap')));
  const runs = [new Run(),new Run()];
  try {
    while (true) {
      const pair = await Promise.all(inputs.map(src => src.next()));
      assert.equal(pair[0].done,pair[1].done,name+' durations differ');
      if (pair[0].done) break;
      assert.equal(pair[0].value.clock,pair[1].value.clock,name+' clocks differ');
      runs.forEach((run,i) => run.read(pair[i].value));
      for (const [id,a] of runs[0].prev) {
        const b = runs[1].prev.get(id);
        if (!b) continue;
        assert(a.u.n === b.u.n && a.u.s === b.u.s,name+' has mismatched unit IDs');
        if (a.near && b.near) {
          for (const run of runs) {
            run.count.matched_near_intervals++;
            if (run.prev.get(id).run) run.count.matched_heading_changes++;
          }
        }
        if (a.window && b.window) {
          for (const run of runs) {
            run.count.matched_moving_240s_windows++;
            if (run.prev.get(id).slow) run.count.matched_slow_windows++;
          }
        }
      }
    }
    return runs.map(r => r.count);
  } finally {
    await Promise.all(inputs.map(src => src.return()));
  }
}

function csv(results, seed) {
  const keys = Object.keys(emptyRow());
  const rows = [['scenario','run','seed','sample_interval_s',...keys]];
  const totals = [emptyRow(),emptyRow()];
  for (const [name,pair] of [...results,['ALL',totals]]) {
    pair.forEach((r,i) => {
      if (name !== 'ALL') for (const key of keys) {
        totals[i][key] = key.startsWith('longest') ? Math.max(totals[i][key],r[key]) : totals[i][key]+r[key];
      }
      r.heading_pct_of_near = pct(r.near_heading_changes_gt_165deg,r.near_intervals_le_1m);
      r.slow_pct_of_eligible_moving = pct(r.moving_path_le_4m_windows,r.eligible_moving_240s_windows);
      rows.push([name,i ? 'final' : 'baseline',seed,30,...keys.map(k => r[k])]);
    });
  }
  return rows.map(r => r.join(',')+'\r\n').join('');
}

async function main([base,final,out,seedArg,...names]) {
  const seed = Number(seedArg);
  assert(base && final && out?.endsWith('.csv') && Number.isSafeInteger(seed) && seed > 0,
    'Usage: node field_jitter.cjs BASE_DIR FINAL_DIR OUTPUT.csv SEED [scenario ...]');
  if (!names.length) {
    const list = dir => fs.readdirSync(dir).filter(n=>n.endsWith('.snap')).map(n=>n.slice(0,-5)).sort();
    names = list(base);
    assert.deepEqual(names,list(final),'baseline and final scenario sets differ');
  }
  assert(names.length && names.length === new Set(names).size,'empty or repeated scenarios');
  const results = [];
  for (const n of names.sort()) {
    assert(/^[a-z0-9][a-z0-9_-]*$/.test(n),'invalid scenario stem');
    results.push([n,await compare([base,final],n,seed)]);
    console.error(n+' checked');
  }
  fs.writeFileSync(out,csv(results,seed));
}

if (require.main === module) main(process.argv.slice(2)).catch(e => {console.error(e);process.exitCode=1;});
module.exports = {compare,csv};
