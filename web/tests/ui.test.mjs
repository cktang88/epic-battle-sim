import test from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import * as PIXI from '../vendor/pixi.min.mjs';
import { createUI, firedLastTickLabel } from '../ui.js';
import { createRenderSchedule } from '../render-schedule.js';

function fixture(t, stride = 12) {
  let now = 0;
  t.mock.method(performance, 'now', () => now);
  const state = { selected: -1, meta: { width: 1000, height: 500 } };
  const markers = [], views = [], sources = [];
  const ctx = {
    setTransform() {}, save() {}, rotate() {}, restore() {}, fillRect() {},
    drawImage(src) { sources.push(src); }, translate(x, y) { markers.push([x, y]); },
    strokeRect(...rect) { views.push(rect); },
  };
  globalThis.window = new EventTarget();
  globalThis.document = Object.assign(new EventTarget(), {
    body: { appendChild(el) { if (el.id === 'minimap') state.map = el; if (el.id === 'tip') state.tip = el; } },
    getElementById: () => null,
    createElement: () => Object.assign(new EventTarget(), { style: {}, getContext: kind => kind === '2d' ? ctx : null }),
  });
  const world = new PIXI.Container();
  t.after(() => { world.destroy({ children: true }); delete globalThis.window; delete globalThis.document; });
  const cam = { x: 200, y: 100, s: 1 }, screen = { width: 800, height: 400 };
  const canvas = Object.assign(new EventTarget(), { ownerDocument: document });
  const terrainLayer = { children: [] };
  const R = new Float32Array(stride);
  R.set([200, 100, 0, 40, 20, 0, 0, 0, 0, 0, 0, 1]);
  const ui = createUI(PIXI, {
    app: { screen, canvas }, world, cam, terrainLayer, getMeta: () => state.meta,
    getSelected: () => state.selected, getCol: () => ({ fill: 0x123456 }),
    render: () => ({ R, n: 1, stride }),
  });
  const frame = (ms = 200) => { now += ms; ui.frame(); };
  return { ui, canvas, frame, state, glow: world.children[0], R, cam, screen, terrainLayer, markers, views, sources };
}

test('last-tick fire uses the selected row and cannot be inferred from legacy data', () => {
  const R = new Float32Array(54);
  R[12] = 2; R[26] = 1; // In a legacy row +26 is the next unit's X.
  assert.equal(firedLastTickLabel(R, 0, 26), 'Unavailable');
  assert.equal(firedLastTickLabel(R, 0, 27), 'Yes');
  assert.equal(firedLastTickLabel(R, 27, 27), 'No');
});

test('hover shows the last fire phase separately from the current action and target', t => {
  const { state, canvas, R, frame } = fixture(t, 27);
  state.meta.els = [{ name: 'Unit', type: 'Infantry', cmd: 0, men0: 100 }];
  state.meta.cmds = [{ name: 'Wing' }];
  canvas.getBoundingClientRect = () => ({ left: 0, top: 0 });
  canvas.dispatchEvent(Object.assign(new Event('pointermove'), { clientX: 200, clientY: 100 }));
  R[12] = 2; R[25] = 1; R[26] = 0;
  frame();
  assert.match(state.tip.innerHTML, /Firing[\s\S]*Fired last tick<\/span><b>No/);
  R[12] = 0; R[25] = -1; R[26] = 1;
  frame();
  assert.match(state.tip.innerHTML, /Idle[\s\S]*Fired last tick<\/span><b>Yes/);
});

test('selection blur hides when unused and a stationary pulse reuses the outline', t => {
  const { frame, state, glow, R, cam, screen } = fixture(t);
  const clear = t.mock.method(glow, 'clear');
  frame();
  assert.equal(glow.visible, false);
  assert.equal(clear.mock.callCount(), 0);
  state.selected = 0;
  frame();
  assert.ok(glow.visible && glow.filters[0] instanceof PIXI.BlurFilter);
  const alpha = glow.alpha;
  frame();
  assert.notEqual(glow.alpha, alpha);
  assert.equal(clear.mock.callCount(), 1);
  R[0] += 5; frame();
  cam.s = 2; frame();
  assert.equal(clear.mock.callCount(), 3);
  cam.x = 500; frame();
  assert.equal(glow.visible, false);
  screen.width = 1400; frame();
  assert.equal(glow.visible, true);
  R[11] = 0; frame();
  assert.equal(glow.visible, false);
  R[11] = 1; R[6] = 6; frame();
  assert.equal(glow.visible, false);
  R[6] = 0; frame();
  assert.equal(glow.visible, true);
  state.selected = -1; frame();
  assert.equal(glow.visible, false);
});

test('a paused pan clears the old glow once and resumes pulsing only when visible', t => {
  const { ui, canvas, state, cam, frame } = fixture(t);
  const ticker = new PIXI.Ticker(), paints = [];
  t.after(() => ticker.destroy());
  const schedule = createRenderSchedule(PIXI, {
    canvas, ticker, renderer: new EventEmitter(), render() { paints.push(ui.isPulsing()); },
  }, { detailLayer: new EventEmitter(), applyCam() {}, isPulsing: ui.isPulsing });
  ticker.add(() => { if (schedule.dirty) schedule.drawn(); });
  ticker.add(() => frame(20));
  state.selected = 0;
  ticker.update(20); ticker.update(40);
  assert.deepEqual(paints, [true, true]);
  cam.x = 800; schedule.invalidate();
  ticker.update(60); ticker.update(80); ticker.update(100);
  assert.deepEqual(paints, [true, true, false]);
  cam.x = 200; schedule.invalidate();
  ticker.update(120); ticker.update(140);
  assert.deepEqual(paints, [true, true, false, true, true]);
  document.hidden = true;
  assert.equal(ui.isPulsing(), false);
  document.hidden = false;
  state.selected = -1; schedule.drawn();
  ticker.update(160); ticker.update(180);
  assert.deepEqual(paints, [true, true, false, true, true, false]);
});

test('idle minimap skips painting and tracks reused motion buffers, viewport and terrain', t => {
  const { frame, state, R, cam, screen, terrainLayer, markers, views, sources } = fixture(t);
  frame(1);
  for (let i = 0; i < 10; i++) frame();
  assert.deepEqual(markers, [[200, 100]]);
  assert.equal(sources.length, 1);
  R[0] = 250; frame(100);
  assert.equal(markers.length, 1);
  frame(100);
  assert.deepEqual(markers.at(-1), [250, 100]);
  cam.x = 300; frame();
  assert.deepEqual(views.at(-2), [-100, -100, 800, 400]);
  screen.width = 1000; frame();
  assert.deepEqual(views.at(-2), [-200, -100, 1000, 400]);
  cam.s = 2; frame();
  assert.deepEqual(views.at(-2), [50, 0, 500, 200]);
  R[11] = 0; frame();
  assert.equal(views.length, 12);
  assert.equal(markers.length, 5);
  const src = {};
  terrainLayer.children[0] = { texture: { source: { resource: src } } };
  frame(1);
  assert.equal(sources.at(-2), src);
  window.devicePixelRatio = 2; frame(1);
  assert.equal(state.map.width, 440);
  state.meta = null; frame(1);
  assert.equal(state.map.hidden, true);
  state.meta = { width: 500, height: 1000 }; frame(1);
  assert.equal(state.map.hidden, false);
  assert.equal(state.map.width, 160);
});
