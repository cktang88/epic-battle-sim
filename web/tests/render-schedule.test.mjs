import test from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import * as PIXI from '../vendor/pixi.min.mjs';
import { PlaybackClock } from '../playback.js';
import { createRenderSchedule } from '../render-schedule.js';
import { createUI } from '../ui.js';

test('paused frames keep UI ticks but draw only changes and the selection pulse', () => {
  const order = [];
  const ticker = new PIXI.Ticker(), detailLayer = new PIXI.Container();
  const app = {
    ticker, renderer: new EventEmitter(),
    canvas: Object.assign(new EventTarget(), { ownerDocument: new EventTarget() }),
    render() { order.push('render'); },
  };
  ticker.add(app.render, app, PIXI.UPDATE_PRIORITY.LOW);
  let pulsing = false, now = 0;
  const frames = createRenderSchedule(PIXI, app, {
    detailLayer, applyCam: () => frames.invalidate(), isPulsing: () => pulsing,
  });
  ticker.add(() => { if (frames.dirty) { order.push('draw'); frames.drawn(); } });
  ticker.add(() => order.push('ui'));
  const tick = () => { order.length = 0; ticker.update(now += 20); return order.join(' '); };
  assert.equal(tick(), 'draw ui render');
  assert.equal(tick(), 'ui');
  frames.invalidate();
  frames.invalidate();
  assert.equal(tick(), 'draw ui render');
  frames.drawn(); // an explicit draw outside the ticker
  assert.equal(tick(), 'ui render');
  assert.equal(tick(), 'ui');
  detailLayer.addChild(new PIXI.Container());
  assert.equal(tick(), 'ui render');
  detailLayer.removeChildren();
  assert.equal(tick(), 'ui render');
  app.renderer.emit('resize');
  assert.equal(tick(), 'draw ui render');
  app.canvas.dispatchEvent(new Event('webglcontextrestored'));
  assert.equal(tick(), 'draw ui render');
  pulsing = true;
  assert.equal(tick(), 'ui render');
  assert.equal(tick(), 'ui render');
  pulsing = false;
  assert.equal(tick(), 'ui');
  ticker.destroy();
  detailLayer.destroy();
});

test('hidden ticks and the first visible interval leave the playback phase intact', t => {
  const doc = new EventTarget(), ticker = new PIXI.Ticker(), detailLayer = new PIXI.Container();
  t.after(() => { ticker.destroy(); detailLayer.destroy(); });
  const samples = [], clock = new PlaybackClock(2);
  let paints = 0;
  const frames = createRenderSchedule(PIXI, {
    ticker, renderer: new EventEmitter(), render() { paints++; },
    canvas: Object.assign(new EventTarget(), { ownerDocument: doc }),
  }, { detailLayer, applyCam() {}, isPulsing: () => true });
  const hide = hidden => { doc.hidden = hidden; doc.dispatchEvent(new Event('visibilitychange')); };
  ticker.lastTime = 0;
  ticker.add(tk => {
    const ms = frames.elapsed(tk.elapsedMS);
    if (ms === null) return;
    samples.push(ms);
    clock.accrue(ms, 60);
    if (frames.dirty) frames.drawn();
  });
  ticker.update(10);
  hide(true);
  ticker.update(30000);
  assert.equal(paints, 1);
  assert.deepEqual(samples, [10]);
  hide(false);
  assert.ok(frames.dirty);
  ticker.update(60000);
  assert.equal(clock.pending, 0.6);
  ticker.update(60010);
  hide(true); // A browser may also suspend the ticker entirely.
  hide(false);
  ticker.update(90000);
  assert.equal(clock.pending, 1.2);
  assert.deepEqual(samples, [10, 0, 10, 0]);
  assert.equal(paints, 4);
});

test('an old camera flight cannot overwrite a newly fitted scenario', t => {
  const element = () => Object.assign(new EventTarget(), { style: {} });
  globalThis.window = new EventTarget();
  globalThis.document = { body: { appendChild() {} }, createElement: element, getElementById: () => null };
  t.after(() => { delete globalThis.window; delete globalThis.document; });
  const cam = { x: 0, y: 0, s: 1 }, canvas = Object.assign(element(), { ownerDocument: document });
  let meta = {}, moves = 0;
  const ui = createUI({ Graphics: class {}, BlurFilter: class {} }, {
    app: { canvas }, world: { addChild() {} }, cam, getMeta: () => meta, applyCam() { moves++; },
  });
  ui.flyTo(10, 20, 3, 60000);
  ui.stepFly();
  assert.equal(moves, 1);
  document.hidden = true;
  ui.stepFly();
  ui.frame();
  assert.equal(moves, 1);
  meta = {};
  Object.assign(cam, { x: 100, y: 200, s: 0.5 });
  document.hidden = false;
  ui.stepFly();
  assert.equal(moves, 1);
  assert.deepEqual(cam, { x: 100, y: 200, s: 0.5 });
});
