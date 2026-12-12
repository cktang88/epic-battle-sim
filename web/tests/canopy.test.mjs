import test from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { prepareTerrain, renderTerrain, scatterWoods, WOODS } from '../terrain.js';
import { prepareAtlas } from '../atlas.js';
import { canopyPainter } from '../canopy.js';

const require = createRequire(import.meta.url);
function canvasTest(name, run) {
  test(name, t => {
    try { require.resolve('@napi-rs/canvas'); } catch (error) {
      if (error.code !== 'MODULE_NOT_FOUND') throw error;
      return t.skip('Optional @napi-rs/canvas is unavailable');
    }
    const { createCanvas, Path2D } = require('@napi-rs/canvas');
    globalThis.document = { createElement: () => createCanvas(1, 1) };
    globalThis.Path2D = Path2D;
    t.after(() => { delete globalThis.document; delete globalThis.Path2D; });
    run(createCanvas);
  });
}

const pixels = cv => cv.getContext('2d').getImageData(0, 0, cv.width, cv.height).data;
// Isolate the canopy from contour labels and hillshade. Keep the real map features.
function styles(map) {
  const { width, height, cell } = map;
  const meta = { width, height, cell, gw: Math.ceil(width / cell), gh: Math.ceil(height / cell) };
  const z = new Float32Array(meta.gw * meta.gh);
  const base = prepareTerrain(meta, z, map);
  return [base, prepareAtlas(base, meta, z, map)];
}
const tile = (terrain, x, y, w, h, scale = 1) =>
  renderTerrain(terrain, x, y, w, h, scale, { shade: false, contours: false });

canvasTest('crowns repeat by seed and reuse the same sheets across zoom changes', createCanvas => {
  const cv = createCanvas(128, 128), g = cv.getContext('2d');
  const sheets = new Set();
  const target = { drawImage(source, ...args) { sheets.add(source); g.drawImage(source, ...args); } };
  function draw(px, seed) {
    g.clearRect(0, 0, cv.width, cv.height);
    const paint = canopyPainter(target, px, 6);
    paint(64, 64, 6 / px, seed);
    return pixels(cv);
  }
  const first = draw(0.2, 0.1);
  assert.ok(first.some((v, i) => i % 4 === 3 && v > 200), 'visible crown');
  assert.notDeepEqual(draw(0.2, 0.7), first, 'distinct tree variants');
  const far = draw(2, 0.1);
  assert.ok(sheets.size > 1, 'overview uses reduced artwork');
  const warm = sheets.size;
  assert.deepEqual(draw(0.2, 0.1), first);
  assert.deepEqual(draw(2, 0.1), far);
  assert.equal(sheets.size, warm, 'no new sheets after both scales have been used');
});

canvasTest('forest traversal is bounded by the visible tile and its pixel resolution', createCanvas => {
  // Count actual candidate visits instead of asserting a machine-dependent time.
  const world = [0, 0, 100000, 100000];
  for (const px of [0.25, 50]) {
    const g = createCanvas(128, 128).getContext('2d');
    g.setTransform(1 / px, 0, 0, 1 / px, -50000 / px, -50000 / px);
    let visits = 0;
    const end = 50000 + 128 * px;
    scatterWoods(g, WOODS.forest, px, 50000, 50000, end, end, world, () => true, () => {
      assert.ok(++visits <= 1600, 'a 128 px tile must not scan the entire wood');
      return 1;
    });
    assert.ok(visits > 0);
  }
});

canvasTest('dense, light and open woods give distinct amounts of canopy cover', createCanvas => {
  function coverage(wood) {
    const cv = createCanvas(200, 200), g = cv.getContext('2d');
    scatterWoods(g, wood, 1, 0, 0, 200, 200, [0, 0, 200, 200], () => true);
    const data = pixels(cv);
    let crowns = 0;
    // Count substantial alpha so cast shadows don't count as foliage.
    for (let i = 3; i < data.length; i += 4) if (data[i] > 150) crowns++;
    return crowns / (cv.width * cv.height);
  }
  const dense = coverage(WOODS.forest), light = coverage(WOODS.light_woods), open = coverage(WOODS.open_woods);
  assert.ok(dense > 0.5 && dense > light && light > open && open > 0.05, `coverage ${dense}, ${light}, ${open}`);
});

canvasTest('cropping through woodland keeps trees and shadows at all four tile edges', () => {
  const map = { width: 600, height: 400, cell: 10, base: 'grass',
    features: [{ terrain: 'forest', shape: 'rect', c: [300, 200], size: [400, 300] }] };
  for (const terrain of styles(map)) {
    const whole = tile(terrain, 210, 140, 120, 90, 2);
    const part = tile(terrain, 237, 159, 72, 54, 2);
    assert.ok(texture(part) > 0.02, 'visible foliage in the crop');
    const want = whole.getContext('2d').getImageData(54, 38, part.width, part.height).data;
    const got = pixels(part);
    let differing = 0, samples = 0;
    for (let y = 0; y < part.height; y++) for (let x = 0; x < part.width; x++) {
      if (Math.min(x, y, part.width - x - 1, part.height - y - 1) >= 8) continue;
      // Paper grain is screen-aligned and introduces small differences between crops.
      const i = (y * part.width + x) * 4;
      if (Math.abs(got[i + 1] - want[i + 1]) > 12) differing++;
      samples++;
    }
    assert.ok(differing < samples * 0.01, `${differing}/${samples} edge pixels changed`);
    assert.deepEqual(pixels(tile(terrain, 237, 159, 72, 54, 2)), got);
  }
});

canvasTest('Agincourt outlying trees persist on tiles beyond the woodland polygon', () => {
  const [, natural] = styles(require('../../scenarios/agincourt.json').map);
  // The western wood ends around x=683. Scattered crowns extend past the
  // old 40 m culling margin into this part of the ploughed field.
  const wide = tile(natural, 630, 550, 208, 180);
  const crop = tile(natural, 726, 550, 112, 180);
  const expected = wide.getContext('2d').getImageData(96, 0, crop.width, crop.height).data;
  const actual = pixels(crop);
  let changed = 0;
  for (let i = 1; i < actual.length; i += 4) if (Math.abs(actual[i] - expected[i]) > 12) changed++;
  assert.ok(changed < crop.width * crop.height * 0.005, `${changed} changed pixels on the field margin`);
  assert.ok(texture(crop) > 0.002, 'outlying crowns should still be visible');
});

// Count local foliage contrast. A flat ground tint or paper grain alone cannot pass.
function texture(cv) {
  const data = pixels(cv);
  let edges = 0;
  for (let i = 5; i < data.length; i += 4) {
    if ((i >> 2) % cv.width && Math.abs(data[i] - data[i - 4]) > 16) edges++;
  }
  return edges / (cv.width * cv.height);
}

canvasTest('Cowpens has scattered trees in its open_woods centre and denser wooded flanks', () => {
  const { map } = require('../../scenarios/cowpens.json');
  assert.equal(map.base, 'open_woods');
  for (const terrain of styles(map)) {
    const centre = texture(tile(terrain, 780, 1200, 240, 180));
    const flank = texture(tile(terrain, 100, 1200, 240, 180));
    assert.ok(centre > 0.02, `missing tree cover in the centre (${centre})`);
    assert.ok(flank > centre, `centre ${centre} should be more open than flank ${flank}`);
  }
});

canvasTest('Cowpens base trees follow the drawn edge of the western wood', () => {
  const [, natural] = styles(require('../../scenarios/cowpens.json').map);
  // This strip includes both inward and outward bends. Replacing the source
  // polygon with the already drawn ring must not change the base tree mask.
  const west = natural.feats.find(f => f.terrain === 'light_woods');
  const reference = { ...natural, feats: natural.feats.map(f => f === west ? { ...f, pts: f._ring } : f) };
  const strip = terrain => pixels(tile(terrain, 470, 1140, 120, 260));
  const actual = strip(natural), expected = strip(reference);
  assert.equal(actual.findIndex((value, i) => value !== expected[i]), -1, 'first changed colour channel');
});

canvasTest('base woodland leaves explicit clearings and water open', () => {
  const map = { width: 600, height: 300, cell: 10, base: 'open_woods', features: [
    { terrain: 'grass', shape: 'rect', c: [250, 150], size: [170, 220] },
    { terrain: 'river', shape: 'circle', c: [460, 150], r: 120 },
  ] };
  for (const terrain of styles(map)) {
    const woods = texture(tile(terrain, 20, 90, 104, 120));
    assert.ok(woods > 0.02);
    assert.ok(texture(tile(terrain, 200, 90, 104, 120)) < woods * 0.1, 'grass clearing');
    assert.ok(texture(tile(terrain, 408, 90, 104, 120)) < woods * 0.1, 'water');
  }
});
