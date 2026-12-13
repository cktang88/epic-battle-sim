// After scripts/build_web.sh: node --test web/tests/fidelity.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { runInNewContext } from 'node:vm';
import { connect } from '../engine.js';

const path = process.env.WASM_PATH || new URL('../battlesim.wasm', import.meta.url);
const skip = !process.env.WASM_PATH && !existsSync(path) && 'Build web/battlesim.wasm first';

async function loadFixture(checkpoints, { order = 'hold', grading } = {}) {
  const module = await WebAssembly.compile(await readFile(path));
  const { request } = await connect(module, true);
  const src = await readFile(new URL('../../scenarios/tests/hoplite_vs_sparabara.json', import.meta.url), 'utf8');
  const scenario = JSON.parse(src);
  scenario.duration_h = 0.02; // 72 seconds, enough for a live observation at 07:01
  scenario.oob[0].initial = { kind: order, immediate: true };
  scenario.grading = grading ?? { position: 1, disposition: 2, physical: 2 };
  const position = { kind: 'position', command: 'hop', at: '07:01', tol: 100 };
  scenario.checkpoints = checkpoints ?? [
    { ...position, id: 'exact', grade: 'A', pos: [1000, 1150] },
    { ...position, id: 'twice_tol', grade: 'B', pos: [1200, 1150] },
    { ...position, id: 'triple_tol', grade: 'C', pos: [1300, 1150] },
    { id: 'one_sigma', grade: 'A', kind: 'disposition', command: 'hop', at: '07:01', pos: [1100, 1150], pos_sd: 100 },
    { ...position, id: 'setup', grade: 'A', aspect: 'setup', at: '07:00', pos: [1000, 1150] },
  ];
  request({ load: { src: JSON.stringify(scenario), dem: new Uint8Array(), seed: 1, budget: 80000 } });
  return request;
}

async function fixture(checkpoints, options) {
  const request = await loadFixture(checkpoints, options);
  const live = request({ until: 60 });
  const end = request({ ticks: 10 }); // completion must deliver the summary even without a request
  return { live, end };
}

function near(actual, expected) {
  assert.ok(Math.abs(actual - expected) < 1e-5, `${actual} differs from ${expected}`);
}

test('completed WASM summaries allocate 100 points by evidence and grade', { skip }, async () => {
  const { live, end } = await fixture();
  assert.equal(live.ended, false);
  for (const field of ['fidelity', 'weighted_fidelity', 'outcome_checks', 'outcome_ceiling', 'scoring_version']) {
    assert.equal(live.summary[field], undefined);
  }
  assert.ok(live.summary.checks.every(c => !('weight_points' in c) && !('points_earned' in c) && !('closeness' in c)));
  assert.equal(end.ended, true);
  const { checks, fidelity, scoring_version } = end.summary;
  assert.equal(scoring_version, 'historical-v3.7');
  assert.deepEqual(end.summary.outcome_checks, []);
  assert.equal(end.summary.outcome_ceiling, 100);
  assert.equal(end.summary.weighted_fidelity, fidelity);
  // Six grade points give positions their full weight. A lone A gives
  // disposition half of two. Physical checks saturate at two, for 1:1:2.
  const expected = {
    exact: [25 / 2, 1],
    twice_tol: [25 / 3, 1 / 2],
    triple_tol: [25 / 6, 1 / 4],
    one_sigma: [25, Math.exp(-0.5)],
    setup: [0, 1],
  };
  for (const [id, [points, credit]] of Object.entries(expected)) {
    const check = checks.find(c => c.id === id);
    assert.ok(check, id);
    near(check.closeness, credit);
    near(check.weight_points, points);
    near(check.points_earned, points * credit);
  }
  assert.equal(checks.find(c => c.id === 'setup').pass, true);
  const sum = (rows, key) => rows.reduce((total, row) => total + row[key], 0);
  near(sum(checks.filter(c => c.aspect === 'physical'), 'points_earned'), 50);
  near(sum(checks, 'weight_points'), 100);
  near(sum(checks, 'points_earned'), fidelity);
  near(fidelity, 50 + 25 / 2 + 25 / 6 + 25 / 24 + 25 * Math.exp(-0.5));
});

test('legacy winner checks leave live and final rows, points and pass counts unchanged', { skip }, async () => {
  const before = { id: 'prisoners', grade: 'A', kind: 'losses', side: 'gr', count: 'captured', absolute: true, min: 900 };
  const after = { id: 'deaths', grade: 'C', kind: 'losses', side: 'gr', count: 'killed', absolute: true, min: 1 };
  const options = { order: 'surrender', grading: { losses: 1, physical: 0, objective: 100 } };
  const reference = await fixture([before, after], options);
  const checks = await panelRenderer();
  const sides = await panelRenderer('sides');
  // A matching and a mismatching expectation must both disappear. An
  // objective with a large weight would otherwise dominate the result.
  for (const side of ['pe', 'gr']) {
    const winner = { id: 'expected_victor', grade: 'A', kind: 'winner', side };
    const { live, end } = await fixture([before, winner, after], options);
    for (const [frame, base] of [[live, reference.live], [end, reference.end]]) {
      assert.deepEqual(frame.summary.checks, base.summary.checks);
      assert.equal(checks(frame.summary), checks(base.summary));
      assert.doesNotMatch(checks(frame.summary), /expected_victor|Winner|Persians/);
    }
    assert.doesNotMatch(sides(live.summary), /Winner/);
    assert.equal(end.summary.summary.winner, 'pe');
    assert.match(sides(end.summary), /Winner · Persians .*\(unscored\)/);
    near(end.summary.weighted_fidelity, 75);
    near(end.summary.fidelity, 75);
    const html = checks(end.summary);
    assert.match(html, /prisoners<\/td><td class="points">75\.00 \/ 75\.00</);
    assert.match(html, /deaths<\/td><td class="points">0\.00 \/ 25\.00</);
  }
});

test('outcome credit caps the final score without changing the point breakdown', { skip }, async () => {
  const ids = ['deaths', 'prisoners', 'all_losses'];
  const common = { kind: 'losses', side: 'gr', absolute: true };
  const { live, end } = await fixture([
    { ...common, id: 'prisoners', count: 'captured', grade: 'A', max: 450 },
    { ...common, id: 'all_losses', count: 'casualties', grade: 'B', max: 450 },
    { ...common, id: 'deaths', count: 'killed', grade: 'C', max: 0 },
  ], { order: 'surrender', grading: { losses: 1, physical: 0, outcome_checks: ids } });
  const render = await panelRenderer();
  assert.match(render(live.summary), /provisional/);
  assert.doesNotMatch(render(live.summary), /capped|outcome cap|weighted|Outcome ·/);
  // Of 900 men, all were captured and none were killed. The two
  // half-credit outcomes tie despite different weights and points.
  const r = end.summary;
  assert.deepEqual(r.outcome_checks, ids);
  near(r.weighted_fidelity, 100 * (3 * 0.5 + 2 * 0.5 + 1) / 6);
  near(r.checks.reduce((total, c) => total + c.points_earned, 0), r.weighted_fidelity);
  near(r.outcome_ceiling, 50);
  near(r.fidelity, 50);
  const html = render(r);
  const heading = html.split('</summary>')[0];
  assert.match(heading, /50\.0% capped/);
  assert.match(heading, /58\.3% weighted/);
  assert.match(heading, /outcome cap/);
  assert.match(heading, /prisoners/);
  assert.match(heading, /all_losses/);
  assert.doesNotMatch(heading, /deaths/);
  assert.match(html, /lowest outcome credit sets the ceiling/);
  assert.equal(html.match(/Outcome · 50\.0% credit/g)?.length, 2);
  assert.match(html, /Outcome · 100\.0% credit/);
  assert.ok(html.includes(`50.0% credit<br>${r.checks[0].measured}`));
});

test('only the named outcome can cap a score, including at zero', { skip }, async () => {
  const common = { kind: 'losses', side: 'gr', absolute: true, grade: 'A' };
  const checks = [
    { ...common, id: 'deaths', count: 'killed', min: 1 },
    { ...common, id: 'prisoners', count: 'captured', max: 450 },
  ];
  const render = await panelRenderer();
  for (const [id, ceiling] of [['deaths', 0], ['prisoners', 50]]) {
    const grading = { losses: 1, physical: 0, outcome_checks: [id] };
    const { end } = await fixture(checks, { order: 'surrender', grading });
    near(end.summary.weighted_fidelity, 25);
    near(end.summary.outcome_ceiling, ceiling);
    near(end.summary.fidelity, Math.min(25, ceiling));
    const html = render(end.summary);
    if (ceiling === 0) {
      assert.match(html, /0\.0% capped/);
      assert.match(html.split('</summary>')[0], /deaths/);
    } else {
      assert.match(html, /25\.0% weighted/);
      assert.doesNotMatch(html, /capped|outcome cap/);
      assert.match(html, /Outcome · 50\.0% credit/);
      assert.doesNotMatch(html, /Outcome · 0\.0% credit/);
    }
  }
});

test('WASM counts ordered surrender once and scores it independently of losses', { skip }, async () => {
  const { live, end } = await fixture([
    { id: 'yield', kind: 'losses', grade: 'A', command: 'hop', count: 'surrendered', absolute: true, min: 900, max: 900 },
    { id: 'deaths', kind: 'losses', grade: 'A', side: 'gr', count: 'killed', absolute: true, max: 0 },
  ], { order: 'surrender', grading: { surrender: 3, losses: 1, physical: 0 } });

  for (const { summary } of [live, end]) {
    const [greeks, persians] = summary.summary.sides;
    assert.equal(greeks.surrendered, 900);
    assert.equal(greeks.captured, 900);
    assert.equal(greeks.losses, 900);
    assert.equal(persians.surrendered, 0);
    const [yielded, deaths] = summary.checks;
    assert.equal(yielded.aspect, 'surrender');
    assert.equal(yielded.value, greeks.surrendered);
    assert.equal(yielded.pass, true);
    assert.equal(deaths.aspect, 'losses');
    assert.equal(deaths.value, 0);
  }
  // One grade A in each category gives them the same evidence factor.
  const [yielded, deaths] = end.summary.checks;
  near(yielded.weight_points, 75);
  near(yielded.points_earned, 75);
  near(deaths.weight_points, 25);
});

for (const figures of [true, false]) {
  test(`WASM removes all 900 surrendered figures on the first tick in ${figures ? 'close-up' : 'overview'}`, { skip }, async () => {
    const request = await loadFixture([], { order: 'surrender' });
    const view = { figures: true, fallenFrom: 0, selected: 0, summary: true };
    const before = request(view);
    assert.equal(before.E.filter(owner => owner === 0).length, 900);
    const first = request({ ...view, ticks: 1, figures });
    // Reveal the overview's figures without advancing another tick.
    const after = figures ? first : request(view);
    assert.equal(after.t, 2);
    assert.equal(after.inspect.data.men, 0);
    assert.equal(after.inspect.data.surrendered, 900);
    assert.equal(after.summary.summary.sides[0].surrendered, 900);
    const render = await panelRenderer('inspect');
    const panel = render(after.summary, after);
    assert.match(panel, /Of whom surrendered<\/span><b>900<\/b>/);
    assert.match(panel, /Killed<\/span><b>0<\/b>/);
    assert.doesNotMatch(panel, /Target|Action|undefined|NaN/);
    assert.equal(after.E.length, 1000);
    assert.ok(after.E.every(owner => owner === 1), 'only the Persians remain visible');
    assert.equal(after.D.length, 6 * after.E.length);
    assert.equal(after.includesFallen, true);
    assert.equal(after.fallen?.length ?? 0, 0);
  });
}

async function panelRenderer(section = 'checks') {
  // Run the private panel renderer without booting app.js's GPU and network setup.
  const app = await readFile(new URL('../app.js', import.meta.url), 'utf8');
  const panel = app.match(/^function updateSidePanel\(\) \{[\s\S]*?^\}/m);
  assert.ok(panel, 'viewer side panel renderer');
  const elements = { clock: {}, sides: {}, checks: { querySelector: () => ({ open: true }) }, inspect: {} };
  return (summary, snapshot) => {
    runInNewContext(`(${panel[0]})()`, {
      summary, snapshot, $: id => elements[id], selected: snapshot?.inspect?.index ?? -1, elCol: [{}],
      sideCol: summary.summary.sides.map(() => ({})), css: () => '',
    });
    return elements[section].innerHTML;
  };
}

function armyBar(html) {
  const bar = html.match(/<div class="sbar">(.+?)<\/div>/)[1];
  return Array.from(bar.matchAll(/flex:([^;]+);/g), m => Number(m[1]));
}

test('the viewer escapes the limiting check name and measurement in the heading', async () => {
  const render = await panelRenderer();
  const id = 'prisoners<&"';
  const check = {
    id, grade: 'A', desc: 'Prisoners', measured: '900 < 1,800 "minimum"',
    weight_points: 10, points_earned: 5, closeness: 0.5, pass: false,
  };
  const report = {
    summary: { sides: [] }, checks: [check], outcome_checks: [id],
    weighted_fidelity: 95, fidelity: 50, outcome_ceiling: 50,
  };
  const heading = render(report).split('</summary>')[0];
  assert.match(heading, /50\.0% capped/);
  assert.match(heading, /95\.0% weighted/);
  assert.match(heading, /title="900 &lt; 1,800 &quot;minimum&quot;">prisoners&lt;&amp;&quot;<\/b>/);
});

test('the army panel includes surrenders within captured losses and counts dispersed troops once', async () => {
  const render = await panelRenderer('sides');
  const side = { name: 'Army', men0: 10000, losses: 3500, killed: 500, wounded: 1000, captured: 2000, dispersed: 250 };
  const panel = fields => render({ summary: { sides: [{ ...side, ...fields }] } });
  const legacy = panel({});
  assert.doesNotMatch(legacy, /surrendered|NaN|undefined/);
  assert.equal(panel({ surrendered: 0 }), legacy);
  const current = panel({ surrendered: 1234 });
  assert.match(current, /Captured<\/span><b>2,000<\/b>/);
  assert.match(current, /Of those captured, <b>1,234<\/b> surrendered/);
  assert.match(current, /Losses<\/span><b>35\.0%<\/b>/);
  assert.deepEqual(armyBar(current), [6250, 500, 1000, 2000, 250]);
  assert.deepEqual(armyBar(current), armyBar(legacy));
});

test('depleted armies have no remaining segment even with rounding drift', async () => {
  const render = await panelRenderer('sides');
  const empty = { name: 'Army', men0: 0, losses: 0, killed: 0, wounded: 0, captured: 0, dispersed: 0 };
  const panel = fields => render({ summary: { sides: [{ ...empty, ...fields }] } });
  assert.deepEqual(armyBar(panel({})), [0, 0, 0, 0, 0]);
  // Summing fractional casualties per category can differ slightly from the aggregate.
  const depleted = panel({ men0: 300, losses: 200, killed: 100, wounded: 100.00001, dispersed: 100 });
  assert.deepEqual(armyBar(depleted), [0, 100, 100.00001, 0, 100]);
  assert.match(depleted, /Losses<\/span><b>66\.7%<\/b>/);
});

test('viewer scores relative positions independently of diagnostic map distances', { skip }, async () => {
  // The two stationary centres are 300 m apart. The first map point misses by
  // 300 m despite a satisfied relation. The second is exact but fails its range.
  const common = { command: 'hop', at: '07:01', grade: 'A' };
  const { live, end } = await fixture([
    { ...common, id: 'in_range', kind: 'position', tol: 100, pos: [1300, 1150],
      relation: { kind: 'near', reference: 'spa', within_m: 350 } },
    { ...common, id: 'out_of_range', kind: 'disposition', pos_sd: 100, pos: [1000, 1150],
      relation: { kind: 'near', reference: 'spa', within_m: 200 } },
  ]);
  for (const { summary } of [live, end]) {
    const [inside, outside] = summary.checks;
    assert.equal(inside.pass, true);
    assert.equal(outside.pass, false);
    assert.deepEqual(Object.fromEntries(inside.z), { map: 3, relation: 0 });
    assert.deepEqual(Object.fromEntries(outside.z), { map: 0, relation: 1 });
  }
  const [inside, outside] = end.summary.checks;
  near(inside.points_earned, inside.weight_points);
  near(outside.points_earned, outside.weight_points * Math.exp(-0.5));
  near(end.summary.fidelity, 100 * (2.5 + Math.exp(-0.5)) / 3.5);
  const render = await panelRenderer();
  assert.match(render(live.summary), /provisional/);
  assert.match(render(end.summary), /88\.8% weighted/);
});

test('viewer changes provisional raw counts to weighted points on completion', { skip }, async () => {
  const { live, end } = await fixture();
  const render = await panelRenderer();
  const raw = `${live.summary.checks.filter(c => c.pass).length} / ${live.summary.checks.length} passing`;
  const provisional = render(live.summary);
  assert.ok(provisional.includes(`Raw ${raw}`));
  assert.match(provisional, /provisional/);
  assert.match(provisional, /<th>Grade<\/th>/);
  assert.doesNotMatch(provisional, /weighted|Earned \/ max/);
  const final = render(end.summary);
  assert.match(final, /82\.9% weighted/);
  assert.ok(final.includes(`Raw count includes all checks, with ${raw}`));
  assert.match(final, /Earned \/ max/);
  assert.match(final, /relative weights of 3, 2 and 1/);
  assert.doesNotMatch(final, /ceiling|Outcome ·/);
  assert.match(final, /twice_tol<\/td><td class="points">4\.17 \/ 8\.33</);
  assert.match(final, /one_sigma<\/td><td class="points">15\.16 \/ 25\.00</);
  assert.match(final, /setup<\/td><td class="points">—</);
  assert.doesNotMatch(final, /provisional/);
});
