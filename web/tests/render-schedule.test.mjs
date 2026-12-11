import test from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import * as PIXI from '../vendor/pixi.min.mjs';
import { createRenderSchedule } from '../render-schedule.js';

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
