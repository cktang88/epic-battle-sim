import test from 'node:test';
import assert from 'node:assert/strict';
import * as PIXI from '../vendor/pixi.min.mjs';
import { createUnitCues } from '../unit-cues.js';

const red = { edge: 0, light: 0xff9999 }, blue = { edge: 0x111166, fill: 0x8888ff };

// Compare the actual Pixi triangles, colours and opacity. Rebase each
// primitive's indices so two disjoint shapes may change submission order.
function primitives(g) {
  const gpu = new PIXI.GpuGraphicsContext();
  PIXI.buildContextBatches(g.context, gpu);
  const { vertices, indices } = gpu.geometryData;
  return gpu.batches.map(b => {
    const v = b.attributeOffset, i = b.indexOffset;
    return JSON.stringify([b.baseColor, b.alpha,
      vertices.slice(2 * v, 2 * (v + b.attributeSize)),
      indices.slice(i, i + b.indexSize).map(n => n - v)]);
  });
}

// Original one-at-a-time drawing calls.
function singleStandard(g, colors, x, y, angle, px) {
  const sin = Math.sin(angle), cos = Math.cos(angle);
  const point = (u, v) => [x + cos * u + sin * v, y + sin * u - cos * v];
  const tip = point(0, 7 * px);
  g.moveTo(x, y).lineTo(...tip).stroke({ width: px, color: colors.edge, alpha: 0.9 });
  g.poly([...tip, ...point(4.5 * px, 5.5 * px), ...point(0, 4 * px)])
    .fill({ color: colors.light ?? colors.fill, alpha: 0.95 })
    .stroke({ width: 0.6 * px, color: colors.edge, alpha: 0.9 });
}

test('fronts keep their order, widths and palette across adjacent segments', () => {
  for (const close of [false, true]) {
    const px = 2.5, g = new PIXI.Graphics(), original = new PIXI.Graphics();
    const cues = createUnitCues(g, null, px, close);
    for (const [i, color] of [0, 0, blue.edge, blue.edge, 0].entries()) {
      const line = [3 * i, i, 3 * i + 3, i + 1];
      cues.front(color, ...line);
      original.moveTo(line[0], line[1]).lineTo(line[2], line[3])
        .stroke({ width: (close ? 0.8 : 1.4) * px, color, alpha: 0.85 });
    }
    cues.flush();
    assert.equal(g.context.instructions.length, 3);
    assert.deepEqual(primitives(g), primitives(original));
  }
});

test('disjoint standards share paths up to a bounded group size', () => {
  const px = 0.75, g = new PIXI.Graphics(), original = new PIXI.Graphics();
  const cues = createUnitCues(null, g, px, false);
  for (let i = 0; i < 65; i++) {
    const a = i * 0.3;
    cues.standard(red, 30 * i, 10, Math.sin(a), Math.cos(a));
    singleStandard(original, red, 30 * i, 10, a, px);
  }
  cues.flush();
  assert.equal(g.context.instructions.length, 6);
  assert.deepEqual(primitives(g).sort(), primitives(original).sort());
});

test('a nearby standard preserves painter order even across a rotation or colour change', () => {
  for (const px of [0.4, 5]) {
    const g = new PIXI.Graphics(), original = new PIXI.Graphics();
    const cues = createUnitCues(null, g, px, false);
    // The second pole grazes the first pennant's padded edge. The third
    // faces back into the second. The fourth changes palette in open space.
    for (const [color, x, a] of [[red, 0, 0], [red, 8, 0], [red, 10, -Math.PI / 2], [blue, 50, 0]]) {
      cues.standard(color, x * px, 10, Math.sin(a), Math.cos(a));
      singleStandard(original, color, x * px, 10, a, px);
    }
    cues.flush();
    assert.deepEqual(primitives(g), primitives(original));
  }
});

test('a standard that overlaps the first pole closes the whole pending group', () => {
  const g = new PIXI.Graphics(), original = new PIXI.Graphics();
  const cues = createUnitCues(null, g, 1, false);
  for (const x of [1, 50, 2]) {
    cues.standard(red, x, 10, 0, 1);
    singleStandard(original, red, x, 10, 0, 1);
  }
  cues.flush();
  const actual = primitives(g), expected = primitives(original);
  assert.equal(g.context.instructions.length, 6);
  assert.deepEqual(actual.slice(0, 6).sort(), expected.slice(0, 6).sort());
  assert.deepEqual(actual.slice(6), expected.slice(6));
});

test('fallback boxes and symbols stay between the preceding and following cues', () => {
  const u = new PIXI.Graphics(), s = new PIXI.Graphics();
  const boxes = new PIXI.Graphics(), flags = new PIXI.Graphics();
  const cues = createUnitCues(u, s, 1, false);
  for (const x of [2, 40]) {
    cues.front(red.edge, x, 0, x + 5, 0);
    cues.standard(red, x, 5, 0, 1);
    boxes.moveTo(x, 0).lineTo(x + 5, 0).stroke({ width: 1.4, color: red.edge, alpha: 0.85 });
    singleStandard(flags, red, x, 5, 0, 1);
    if (x === 2) {
      cues.flush();
      for (const g of [boxes, u]) g.rect(1, 2, 4, 6).fill(blue.fill);
      for (const g of [flags, s]) g.moveTo(1, 2).lineTo(5, 8).stroke({ width: 2, color: blue.edge });
    }
  }
  cues.flush();
  cues.flush();
  assert.deepEqual(primitives(u), primitives(boxes));
  assert.deepEqual(primitives(s), primitives(flags));
});
