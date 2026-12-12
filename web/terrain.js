// Atlas-style terrain renderer (Canvas 2D). Rendering only: it reads the engine's height grid and the
// scenario's own map features (the shapes the engine paints its terrain grid from) and never touches the
// simulation. renderTerrain() draws any rectangle of the map at any resolution, so the viewer uses it once
// for the whole map and again, at higher resolution, for the area in view when zoomed in.

import { canopyPainter } from './canopy.js';

// ---------------------------------------------------------------- palette
const GROUND = {
  open: '#c8cd9c', grass: '#bcc993', plough: '#cdb88f', crops: '#d9cc8f', road: '#e9dfc2', sunken_road: '#d4c29a',
  open_woods: '#b8be8e', forest: '#6c8a55', light_woods: '#a9b986', orchard: '#b8c88e', town: '#ddd1b8', building: '#ddd1b8',
  wall: '#e2d8bf', high_wall: '#e2d8bf', fence: '#c8cd9c', hedge: '#bcc993', marsh: '#b7c6a6', stream: '#a7c7d6',
  river: '#a7c7d6', sea: '#9fc0d3', shallows: '#b5d0dc', cliff: '#a89a86', scree: '#c4b9a2', beach: '#e7d9ae',
  shingle: '#cfc8b6', beach_obstacles: '#d9c9a0', stakes: '#c8cd9c', rocky: '#bdb39f', earthworks: '#c9b48c',
  bunker: '#a6a29a', trench: '#b8a27c', at_ditch: '#a8916d', firm_sand: '#e1d2a2',
};
const WATER = '#a7c7d6', WATER_EDGE = '#6b93aa', WATER_DEEP = '#93b8cb';
const AREA_WATER = new Set(['river', 'sea', 'shallows', 'stream']);
const WOODS = { forest: { sp: 9, under: '#435938', dense: 1 },
  light_woods: { sp: 13, under: '#8c9b65', dense: 0.62 },
  open_woods: { sp: 20, under: '#acb381', dense: 0.54 } };
const LINEAR = new Set(['road', 'sunken_road', 'stream', 'river', 'hedge', 'wall', 'high_wall', 'fence', 'stakes', 'trench', 'earthworks', 'at_ditch', 'beach_obstacles']);

// ---------------------------------------------------------------- small helpers
function hash2(a, b, s = 0) {
  let h = (Math.imul(a | 0, 0x27d4eb2d) ^ Math.imul(b | 0, 0x165667b1) ^ Math.imul(s | 0, 0x9e3779b1)) >>> 0;
  h = Math.imul(h ^ (h >>> 15), 0x85ebca6b) >>> 0;
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35) >>> 0;
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
function rgb(hex) { const c = parseInt(hex.slice(1), 16); return [(c >> 16) & 255, (c >> 8) & 255, c & 255]; }
function shadeHex(hex, f) { const [r, g, b] = rgb(hex); const k = (v) => Math.max(0, Math.min(255, Math.round(f >= 1 ? v + (255 - v) * (f - 1) : v * f))); return `rgb(${k(r)},${k(g)},${k(b)})`; }
function pointInPoly(x, y, pts) {
  let ins = false;
  for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    const [xi, yi] = pts[i], [xj, yj] = pts[j];
    if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) ins = !ins;
  }
  return ins;
}
function distSeg(px, py, ax, ay, bx, by) {
  const dx = bx - ax, dy = by - ay, L = dx * dx + dy * dy;
  let t = L > 0 ? ((px - ax) * dx + (py - ay) * dy) / L : 0;
  t = Math.max(0, Math.min(1, t));
  return Math.hypot(px - ax - t * dx, py - ay - t * dy);
}
function inside(f, x, y) {
  switch (f.shape) {
    case 'rect': {
      const r = ((f.rot || 0) * Math.PI) / 180, s = Math.sin(r), c = Math.cos(r);
      const dx = x - f.c[0], dy = y - f.c[1];
      return Math.abs(dx * c + dy * s) <= f.size[0] / 2 && Math.abs(-dx * s + dy * c) <= f.size[1] / 2;
    }
    case 'circle': return Math.hypot(x - f.c[0], y - f.c[1]) <= f.r;
    case 'poly': return pointInPoly(x, y, f.pts);
    case 'line': for (let i = 0; i + 1 < f.pts.length; i++) if (distSeg(x, y, f.pts[i][0], f.pts[i][1], f.pts[i + 1][0], f.pts[i + 1][1]) <= f.width / 2) return true; return false;
  }
  return false;
}
function bbox(f) {
  let pts;
  if (f.shape === 'rect') { const r = Math.hypot(f.size[0], f.size[1]) / 2; pts = [[f.c[0] - r, f.c[1] - r], [f.c[0] + r, f.c[1] + r]]; }
  else if (f.shape === 'circle') pts = [[f.c[0] - f.r, f.c[1] - f.r], [f.c[0] + f.r, f.c[1] + f.r]];
  else if (f.shape === 'poly') pts = f.pts;
  else pts = f.pts.flatMap((p) => [[p[0] - f.width, p[1] - f.width], [p[0] + f.width, p[1] + f.width]]);
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  for (const [x, y] of pts) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
  return [x0, y0, x1, y1];
}
// a Path2D covering the shape (a `line` is buffered by half its width: segment quads plus round joints)
function shapePath(f, minW = 0) {
  const p = new Path2D();
  if (f.shape === 'rect') {
    const r = ((f.rot || 0) * Math.PI) / 180, c = Math.cos(r), s = Math.sin(r), hw = f.size[0] / 2, hh = f.size[1] / 2;
    const pt = (u, v) => [f.c[0] + u * c - v * s, f.c[1] + u * s + v * c];
    const q = [pt(-hw, -hh), pt(hw, -hh), pt(hw, hh), pt(-hw, hh)];
    p.moveTo(...q[0]); for (let i = 1; i < 4; i++) p.lineTo(...q[i]); p.closePath();
  } else if (f.shape === 'circle') p.arc(f.c[0], f.c[1], f.r, 0, Math.PI * 2);
  else if (f.shape === 'poly') { p.moveTo(...f.pts[0]); for (let i = 1; i < f.pts.length; i++) p.lineTo(...f.pts[i]); p.closePath(); }
  else {
    const hw = Math.max(f.width, minW) / 2;
    for (let i = 0; i + 1 < f.pts.length; i++) {
      const [ax, ay] = f.pts[i], [bx, by] = f.pts[i + 1], L = Math.hypot(bx - ax, by - ay) || 1, nx = (-(by - ay) / L) * hw, ny = ((bx - ax) / L) * hw;
      p.moveTo(ax + nx, ay + ny); p.lineTo(bx + nx, by + ny); p.lineTo(bx - nx, by - ny); p.lineTo(ax - nx, ay - ny); p.closePath();
    }
    for (const [x, y] of f.pts) { p.moveTo(x + hw, y); p.arc(x, y, hw, 0, Math.PI * 2); }
  }
  return p;
}
function rectCorners(f) {
  const r = ((f.rot || 0) * Math.PI) / 180, c = Math.cos(r), s = Math.sin(r), hw = f.size[0] / 2, hh = f.size[1] / 2;
  return [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]].map(([u, v]) => [f.c[0] + u * c - v * s, f.c[1] + u * s + v * c]);
}
// centripetal-ish Catmull-Rom through the points, sampled every `step` metres
function smoothLine(pts, step) {
  if (pts.length < 3) {
    const out = [];
    for (let i = 0; i + 1 < pts.length; i++) {
      const [ax, ay] = pts[i], [bx, by] = pts[i + 1], n = Math.max(1, Math.ceil(Math.hypot(bx - ax, by - ay) / step));
      for (let k = 0; k < n; k++) out.push([ax + ((bx - ax) * k) / n, ay + ((by - ay) * k) / n]);
    }
    out.push(pts[pts.length - 1]);
    return out;
  }
  const out = [];
  for (let i = 0; i + 1 < pts.length; i++) {
    const p0 = pts[Math.max(0, i - 1)], p1 = pts[i], p2 = pts[i + 1], p3 = pts[Math.min(pts.length - 1, i + 2)];
    const n = Math.max(2, Math.ceil(Math.hypot(p2[0] - p1[0], p2[1] - p1[1]) / step));
    for (let k = 0; k < n; k++) {
      const t = k / n, t2 = t * t, t3 = t2 * t;
      const f = (a, b, c, d) => 0.5 * (2 * b + (-a + c) * t + (2 * a - 5 * b + 4 * c - d) * t2 + (-a + 3 * b - 3 * c + d) * t3);
      out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
    }
  }
  out.push(pts[pts.length - 1]);
  return out;
}
// polygon of a centreline with a width per sample (tapered water)
function ribbon(pts, widths) {
  const L = [], Rr = [];
  for (let i = 0; i < pts.length; i++) {
    const a = pts[Math.max(0, i - 1)], b = pts[Math.min(pts.length - 1, i + 1)];
    const dx = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dx, dy) || 1, hw = widths[i] / 2;
    const nx = (-dy / l) * hw, ny = (dx / l) * hw;
    L.push([pts[i][0] + nx, pts[i][1] + ny]); Rr.push([pts[i][0] - nx, pts[i][1] - ny]);
  }
  const p = new Path2D();
  p.moveTo(...L[0]); for (let i = 1; i < L.length; i++) p.lineTo(...L[i]);
  for (let i = Rr.length - 1; i >= 0; i--) p.lineTo(...Rr[i]);
  p.closePath();
  const e = pts[pts.length - 1], s0 = pts[0];
  p.moveTo(e[0] + widths[widths.length - 1] / 2, e[1]); p.arc(e[0], e[1], widths[widths.length - 1] / 2, 0, Math.PI * 2);
  p.moveTo(s0[0] + widths[0] / 2, s0[1]); p.arc(s0[0], s0[1], widths[0] / 2, 0, Math.PI * 2);
  return p;
}
function polylinePath(pts) { const p = new Path2D(); p.moveTo(...pts[0]); for (let i = 1; i < pts.length; i++) p.lineTo(...pts[i]); return p; }
function overlaps(b, x0, y0, x1, y1) { return b[2] >= x0 && b[0] <= x1 && b[3] >= y0 && b[1] <= y1; }

let grainCanvas = null;
function grain() {
  if (grainCanvas) return grainCanvas;
  const c = document.createElement('canvas'); c.width = c.height = 192;
  const g = c.getContext('2d'), img = g.createImageData(192, 192);
  for (let i = 0; i < 192 * 192; i++) { const v = 200 + Math.floor(hash2(i, 7, 3) * 55); img.data[i * 4] = v; img.data[i * 4 + 1] = v - 3; img.data[i * 4 + 2] = v - 10; img.data[i * 4 + 3] = 255; }
  g.putImageData(img, 0, 0);
  return (grainCanvas = c);
}

// ---------------------------------------------------------------- preparation (once per scenario)
export function prepareTerrain(meta, elevView, mapSpec) {
  const gw = meta.gw, gh = meta.gh, c = meta.cell;
  const raw = Float32Array.from(elevView);
  // display-only smoothing (the engine's heights are untouched): three passes of a separable box blur, about a
  // gaussian of ~1/160 of the map. Scenario relief is built from gaussian hills and ridges swept along
  // polylines (capsules with round ends); smoothed, they shade as natural ground instead of a racetrack.
  // (the smoothing stays the same on a real DEM: the natural-map renderer, atlas.js, reads es, zex and rstd from here
  // and shades map.dem ground from the raw grid itself)
  const isDem = !!(mapSpec && mapSpec.dem);
  const sigma = Math.max(15, Math.min(70, Math.max(meta.width, meta.height) / 160));
  const rad = Math.max(1, Math.round(sigma / c));
  const blur = (src, rad) => {
    let cur = src;
    const tmp = new Float32Array(gw * gh);
    for (let pass = 0; pass < 3; pass++) {
      const out = new Float32Array(gw * gh);
      for (let y = 0; y < gh; y++) { // horizontal
        let acc = 0; const row = y * gw;
        for (let k = -rad; k <= rad; k++) acc += cur[row + Math.min(gw - 1, Math.max(0, k))];
        for (let x = 0; x < gw; x++) {
          tmp[row + x] = acc / (2 * rad + 1);
          acc += cur[row + Math.min(gw - 1, x + rad + 1)] - cur[row + Math.max(0, x - rad)];
        }
      }
      for (let x = 0; x < gw; x++) { // vertical
        let acc = 0;
        for (let k = -rad; k <= rad; k++) acc += tmp[Math.min(gh - 1, Math.max(0, k)) * gw + x];
        for (let y = 0; y < gh; y++) {
          out[y * gw + x] = acc / (2 * rad + 1);
          acc += tmp[Math.min(gh - 1, y + rad + 1) * gw + x] - tmp[Math.max(0, y - rad) * gw + x];
        }
      }
      cur = out;
    }
    return cur;
  };
  const es = blur(raw, rad);
  // ambient-occlusion-style term: height relative to the neighbourhood (a blur ~5x wider), normalised, so
  // crests lighten and hollows darken a little
  const ebig = blur(es, rad * 5), rel = new Float32Array(gw * gh);
  let rs = 0;
  for (let i = 0; i < gw * gh; i++) { rel[i] = es[i] - ebig[i]; rs += rel[i] * rel[i]; }
  const rstd = Math.sqrt(rs / (gw * gh)) || 1;
  for (let i = 0; i < gw * gh; i++) rel[i] = Math.max(-2, Math.min(2, rel[i] / rstd));
  const gx = new Float32Array(gw * gh), gy = new Float32Array(gw * gh);
  let emin = Infinity, emax = -Infinity;
  const slopes = [];
  for (let y = 0; y < gh; y++) for (let x = 0; x < gw; x++) {
    const i = y * gw + x;
    const xl = Math.max(0, x - 1), xr = Math.min(gw - 1, x + 1), yu = Math.max(0, y - 1), yd = Math.min(gh - 1, y + 1);
    gx[i] = (es[y * gw + xr] - es[y * gw + xl]) / ((xr - xl || 1) * c);
    gy[i] = (es[yd * gw + x] - es[yu * gw + x]) / ((yd - yu || 1) * c);
    emin = Math.min(emin, es[i]); emax = Math.max(emax, es[i]);
    if ((i & 7) === 0) { const m = Math.hypot(gx[i], gy[i]); if (m > 1e-4) slopes.push(m); }
  }
  slopes.sort((a, b) => a - b);
  const p97 = slopes.length ? slopes[Math.floor(slopes.length * 0.97)] : 0;
  // vertical exaggeration so gentle Napoleonic ridges still read, steep ground is not overdone
  const zex = p97 > 0 ? Math.max(1, Math.min(3.5, 0.16 / p97)) : 1;
  // low-frequency mottling (two octaves of value noise, in world space so tiles agree)
  const mottle = new Float32Array(gw * gh);
  const vnoise = (x, y, s, salt) => {
    const fx = x / s, fy = y / s, ix = Math.floor(fx), iy = Math.floor(fy), tx = fx - ix, ty = fy - iy;
    const sx = tx * tx * (3 - 2 * tx), sy = ty * ty * (3 - 2 * ty);
    const a = hash2(ix, iy, salt), b = hash2(ix + 1, iy, salt), cc = hash2(ix, iy + 1, salt), d = hash2(ix + 1, iy + 1, salt);
    return (a + (b - a) * sx + (cc - a) * sy + (a - b - cc + d) * sx * sy) * 2 - 1;
  };
  for (let y = 0; y < gh; y++) for (let x = 0; x < gw; x++) {
    const wx = (x + 0.5) * c, wy = (y + 0.5) * c;
    mottle[y * gw + x] = 0.6 * vnoise(wx, wy, 260, 11) + 0.4 * vnoise(wx, wy, 70, 12);
  }
  // contours by marching squares on cell centres. A plain that is only a uniform tilt gets none: its
  // contours would be ruler-straight lines across the map that say nothing about the ground.
  const relief = emax - emin;
  let sx = 0, sy = 0, sz = 0, sxx = 0, syy = 0, sxz = 0, syz = 0, nn = 0;
  for (let y = 0; y < gh; y += 4) for (let x = 0; x < gw; x += 4) { const z = es[y * gw + x]; sx += x; sy += y; sz += z; sxx += x * x; syy += y * y; sxz += x * z; syz += y * z; nn++; }
  const mx = sx / nn, my = sy / nn, mz = sz / nn;
  const ax = (sxz / nn - mx * mz) / Math.max(1e-9, sxx / nn - mx * mx), ay = (syz / nn - my * mz) / Math.max(1e-9, syy / nn - my * my);
  let rmin = Infinity, rmax = -Infinity;
  for (let y = 0; y < gh; y += 2) for (let x = 0; x < gw; x += 2) { const r = es[y * gw + x] - (mz + ax * (x - mx) + ay * (y - my)); rmin = Math.min(rmin, r); rmax = Math.max(rmax, r); }
  const shaped = rmax - rmin >= 1.5;
  const ivs = [1, 2, 2.5, 5, 10, 20, 25, 50, 100];
  const iv = ivs.find((v) => relief / v <= (isDem ? 24 : 6)) || 100;
  const minor = [], major = [], majorL = [];
  if (shaped && relief >= iv) {
    for (let y = 0; y + 1 < gh; y++) for (let x = 0; x + 1 < gw; x++) {
      const a = es[y * gw + x], b = es[y * gw + x + 1], d = es[(y + 1) * gw + x + 1], e = es[(y + 1) * gw + x];
      const lo = Math.min(a, b, d, e), hi = Math.max(a, b, d, e);
      let k = Math.ceil(lo / iv); if (k * iv === lo) k++;
      for (; k * iv <= hi; k++) {
        const L = k * iv, x0 = (x + 0.5) * c, y0 = (y + 0.5) * c;
        const pts = [];
        const edge = (va, vb, ax, ay, bx, by) => { if ((va < L) !== (vb < L)) { const t = (L - va) / (vb - va); pts.push(ax + (bx - ax) * t, ay + (by - ay) * t); } };
        edge(a, b, x0, y0, x0 + c, y0); edge(b, d, x0 + c, y0, x0 + c, y0 + c); edge(d, e, x0 + c, y0 + c, x0, y0 + c); edge(e, a, x0, y0 + c, x0, y0);
        const isMajor = Math.round(L / iv) % 5 === 0, arr = isMajor ? major : minor;
        for (let q = 0; q + 3 < pts.length; q += 4) { arr.push(pts[q], pts[q + 1], pts[q + 2], pts[q + 3]); if (isMajor) majorL.push(L); }
      }
    }
  }
  const feats = (mapSpec?.features || []).map((f, i) => ({ ...f, idx: i, bb: bbox(f) })).filter((f) => f.shape);
  return { isDem, majorL: Float32Array.from(majorL), gw, gh, c, es, gx, gy, mottle, rel, rstd, emin, emax, zex, iv, minor: Float32Array.from(minor), major: Float32Array.from(major),
    feats, base: mapSpec?.base || 'open', width: meta.width, height: meta.height };
}

// ---------------------------------------------------------------- render
export function renderTerrain(T, x0, y0, wm, hm, R, o = {}) {
  if (T.render) return T.render(T, x0, y0, wm, hm, R, o); // a prepared style with its own renderer (atlas.js)
  const W = Math.max(1, Math.ceil(wm * R)), H = Math.max(1, Math.ceil(hm * R));
  const cv = document.createElement('canvas'); cv.width = W; cv.height = H;
  const g = cv.getContext('2d', { willReadFrequently: true });
  const px = 1 / R; // one raster pixel in metres
  const toWorld = () => g.setTransform(R, 0, 0, R, -x0 * R, -y0 * R);
  const X1 = x0 + wm, Y1 = y0 + hm;
  const vis = (f, m = 0) => overlaps(f.bb, x0 - m, y0 - m, X1 + m, Y1 + m);
  toWorld();
  g.fillStyle = GROUND[T.base] || GROUND.open; g.fillRect(x0, y0, wm, hm);
  if (T.base === 'crops' || T.base === 'plough') {
    const all = { shape: 'rect', c: [T.width / 2, T.height / 2], size: [T.width, T.height], bb: [0, 0, T.width, T.height] };
    fields(g, all, shapePath(all), T.base, px, x0, y0, X1, Y1);
  }

  // ---- 1. ground areas, in scenario order (a later feature paints over an earlier one, as in the engine)
  for (const f of T.feats) {
    const t = f.terrain;
    if (!vis(f, 50) || AREA_WATER.has(t)) continue;
    if (f.shape === 'line' && LINEAR.has(t)) continue;
    if (t === 'building' || t === 'town' || t === 'wall' || t === 'high_wall' || t === 'hedge' || t === 'fence') continue; // drawn later
    const path = shapePath(f);
    if (t === 'forest' || t === 'light_woods') { if (t === 'light_woods') { g.fillStyle = 'rgba(150,170,110,0.35)'; g.fill(path); } continue; }
    if (t === 'crops' || t === 'plough') { fields(g, f, path, t, px, x0, y0, X1, Y1); continue; }
    g.fillStyle = GROUND[t] || GROUND.open; g.fill(path);
    if (t === 'marsh') marsh(g, f, path, px, x0, y0, X1, Y1);
    else if (t === 'rocky' || t === 'scree' || t === 'shingle' || t === 'cliff') speckle(g, f, path, px, t);
  }

  // ---- 2. hillshade, hypsometric tint and mottling over the painted ground
  if (o.shade !== false) {
    const img = g.getImageData(0, 0, W, H), D = img.data;
    const { gw, gh, c, es, gx, gy, mottle, rel, emin, emax, zex } = T;
    const er = Math.max(1, emax - emin);
    // relief reads a little stronger on the zoomed-out base map (o.relief 1) than on zoomed-in tiles
    const rk = o.relief ?? 0.5;
    const hyp = Math.min(0.32, (emax - emin) / 120 + 0.14 * rk * Math.min(1, (emax - emin) / 8)); // tint only where there is real relief
    const amp = 0.22 + 0.1 * rk, ao = T.rstd > 0.3 ? 0.035 + 0.03 * rk : 0;
    const alt = (42 * Math.PI) / 180, ca = Math.cos(alt), sa = Math.sin(alt), lx = -ca * Math.SQRT1_2, ly = -ca * Math.SQRT1_2;
    // multi-directional light (azimuths 315, 270, 0, 225 deg, weights 0.4/0.2/0.2/0.2), as in USGS
    // multidirectional hillshade: relief reads in every direction, with no flat-lit side
    const MD = [[315, 0.4], [270, 0.2], [0, 0.2], [225, 0.2]].map(([az, w]) => [ca * Math.sin((az * Math.PI) / 180), -ca * Math.cos((az * Math.PI) / 180), w]);
    const multi = T.isDem;
    const ixs = new Int32Array(W), txs = new Float32Array(W);
    for (let p = 0; p < W; p++) { let fx = (x0 + (p + 0.5) * px) / c - 0.5; fx = Math.max(0, Math.min(gw - 1.001, fx)); ixs[p] = fx | 0; txs[p] = fx - (fx | 0); }
    for (let q = 0; q < H; q++) {
      let fy = (y0 + (q + 0.5) * px) / c - 0.5; fy = Math.max(0, Math.min(gh - 1.001, fy));
      const iy = fy | 0, ty = fy - iy, iy1 = Math.min(gh - 1, iy + 1);
      let o4 = q * W * 4;
      for (let p = 0; p < W; p++, o4 += 4) {
        const ix = ixs[p], tx = txs[p], ix1 = Math.min(gw - 1, ix + 1);
        const i00 = iy * gw + ix, i10 = iy * gw + ix1, i01 = iy1 * gw + ix, i11 = iy1 * gw + ix1;
        const w00 = (1 - tx) * (1 - ty), w10 = tx * (1 - ty), w01 = (1 - tx) * ty, w11 = tx * ty;
        const dx = (gx[i00] * w00 + gx[i10] * w10 + gx[i01] * w01 + gx[i11] * w11) * zex;
        const dy = (gy[i00] * w00 + gy[i10] * w10 + gy[i01] * w01 + gy[i11] * w11) * zex;
        const e = es[i00] * w00 + es[i10] * w10 + es[i01] * w01 + es[i11] * w11;
        const m = mottle[i00] * w00 + mottle[i10] * w10 + mottle[i01] * w01 + mottle[i11] * w11;
        const ra = rel[i00] * w00 + rel[i10] * w10 + rel[i01] * w01 + rel[i11] * w11;
        const nz = 1 / Math.sqrt(dx * dx + dy * dy + 1);
        // half classic hillshade, half aspect shading (slopes across the light stay neutral, so a deep
        // notch does not turn into a black band); 1 on the flat
        let L;
        if (multi) { L = 0; for (let k = 0; k < 4; k++) L += MD[k][2] * (-dx * MD[k][0] - dy * MD[k][1] + sa) * nz / sa; }
        else L = 0.5 * (-dx * lx - dy * ly + sa) * nz / sa + 0.5 * (1 + (dx + dy) * Math.SQRT1_2 * nz * 0.9);
        const h = (e - emin) / er;
        // soft-clipped so steep scarps shade firmly without going black
        // soft-clipped directional light plus a gentle darkening with slope, so relief reads as shading
        // rather than a drawn ring
        const slope = Math.sqrt(dx * dx + dy * dy);
        let f = 1 + amp * Math.tanh((0.8 * (L - 1)) / amp) - 0.06 * Math.min(1, slope * 2.5);
        f *= (0.975 + 0.03 * m) * (1 + ao * ra);
        // hypsometric tint: high ground drifts toward a warm, pale ochre, low ground stays green
        const ht = hyp * h;
        let r = D[o4] + (226 - D[o4]) * ht, gg = D[o4 + 1] + (214 - D[o4 + 1]) * ht, bb = D[o4 + 2] + (170 - D[o4 + 2]) * ht;
        if (multi) { // steeper ground drifts toward bare earth
          const sk = Math.min(1, slope / zex / 0.12) * 0.22;
          r += (150 - r) * sk; gg += (132 - gg) * sk; bb += (98 - bb) * sk;
        }
        if (f <= 1) { r *= f; gg *= f; bb *= f; }
        else { const k = f - 1; r += (255 - r) * k * 0.9; gg += (252 - gg) * k * 0.9; bb += (235 - bb) * k * 0.7; }
        D[o4] = r; D[o4 + 1] = gg; D[o4 + 2] = bb;
      }
    }
    // Pixel buffers already use tile coordinates, including on native Canvas.
    g.save(); g.resetTransform(); g.putImageData(img, 0, 0); g.restore();
  }

  // ---- 3. contours
  if (o.contours !== false) {
    const lw = Math.max(px * (T.isDem ? 1.1 : 0.8), 0.6);
    const strokeSegs = (S, width, col) => {
      g.beginPath();
      for (let i = 0; i < S.length; i += 4) {
        const ax = S[i], ay = S[i + 1];
        if (ax < x0 - 20 || ax > X1 + 20 || ay < y0 - 20 || ay > Y1 + 20) continue;
        g.moveTo(ax, ay); g.lineTo(S[i + 2], S[i + 3]);
      }
      g.lineWidth = width; g.strokeStyle = col; g.lineCap = 'round'; g.stroke();
    };
    strokeSegs(T.minor, lw, T.isDem ? 'rgba(112,84,46,0.3)' : 'rgba(120,92,52,0.2)');
    strokeSegs(T.major, lw * 1.5, T.isDem ? 'rgba(100,70,38,0.5)' : 'rgba(110,80,44,0.34)');
    // height labels on the heavier contours, along the line, at most one per ~(9 label heights)^2 of map
    if (T.isDem && T.majorL.length) {
      const fs = o.labelPx || (o.relief ? 15 : 10.5 * Math.min(2, globalThis.devicePixelRatio || 1)), cellM = (fs * 22) / R, seen = new Set();
      g.font = `600 ${(fs / R).toFixed(3)}px Georgia, serif`; g.textAlign = 'center'; g.textBaseline = 'middle';
      g.lineJoin = 'round'; g.lineWidth = (fs * 0.28) / R; g.strokeStyle = 'rgba(244,238,215,0.85)'; g.fillStyle = 'rgba(100,72,40,0.85)';
      const S = T.major;
      for (let i = 0; i < S.length; i += 4) {
        const mx = (S[i] + S[i + 2]) / 2, my = (S[i + 1] + S[i + 3]) / 2;
        if (mx < x0 + cellM * 0.3 || mx > X1 - cellM * 0.3 || my < y0 + cellM * 0.3 || my > Y1 - cellM * 0.3) continue;
        const key = Math.floor(mx / cellM) + ',' + Math.floor(my / cellM) + ',' + T.majorL[i / 4];
        const cellKey = Math.floor(mx / cellM) + ',' + Math.floor(my / cellM);
        if (seen.has(cellKey) || seen.has(key)) continue;
        // only well-centred segments in their cell, so labels do not crowd the cell edges
        const fx = mx / cellM - Math.floor(mx / cellM), fy = my / cellM - Math.floor(my / cellM);
        if (Math.abs(fx - 0.5) > 0.2 || Math.abs(fy - 0.5) > 0.2) continue;
        seen.add(cellKey);
        let ang = Math.atan2(S[i + 3] - S[i + 1], S[i + 2] - S[i]);
        if (ang > Math.PI / 2) ang -= Math.PI; else if (ang < -Math.PI / 2) ang += Math.PI;
        const txt = String(Math.round(T.majorL[i / 4]));
        g.save(); g.translate(mx, my); g.rotate(ang); g.strokeText(txt, 0, 0); g.fillText(txt, 0, 0); g.restore();
      }
    }
  }

  // ---- 4. water areas (after shading: water lies flat)
  for (const f of T.feats) {
    if (!AREA_WATER.has(f.terrain) || f.shape === 'line' || !vis(f, 50)) continue;
    const path = shapePath(f);
    g.fillStyle = f.terrain === 'shallows' ? GROUND.shallows : WATER; g.fill(path);
    g.save(); g.clip(path);
    g.strokeStyle = 'rgba(80,125,150,0.18)'; g.lineWidth = Math.max(14, 10 * px); g.stroke(path);
    g.strokeStyle = 'rgba(80,125,150,0.22)'; g.lineWidth = Math.max(5, 4 * px); g.stroke(path);
    g.restore();
    g.strokeStyle = WATER_EDGE; g.lineWidth = Math.max(1, 0.9 * px); g.stroke(path);
  }

  // ---- 5. woods and orchards
  baseWoods(g, T, px, x0, y0, X1, Y1);
  for (const f of T.feats) {
    if (!vis(f, 30)) continue;
    if (WOODS[f.terrain]) woods(g, f, WOODS[f.terrain], px, x0, y0, X1, Y1);
    else if (f.terrain === 'orchard') orchard(g, f, px, x0, y0, X1, Y1);
  }

  // ---- 6. streams and rivers: smooth, tapered at the source end
  for (const f of T.feats) {
    if (f.shape !== 'line' || (f.terrain !== 'stream' && f.terrain !== 'river') || !vis(f, f.width + 40)) continue;
    const pts = smoothLine(f.pts, Math.max(4, 3 * px));
    const minW = f.terrain === 'river' ? 2.6 * px : 1.7 * px;
    const n = pts.length, ws = pts.map((_, i) => Math.max(minW, f.width * (f.terrain === 'stream' ? 0.55 + 0.45 * Math.min(1, i / (n * 0.35)) : 1)));
    g.fillStyle = WATER_EDGE; g.fill(ribbon(pts, ws.map((w) => w + Math.max(1.4 * px, 2))));
    g.fillStyle = WATER; g.fill(ribbon(pts, ws));
    if (ws[n - 1] > 6 * px) { g.strokeStyle = 'rgba(255,255,255,0.22)'; g.lineWidth = Math.max(px, ws[n - 1] * 0.12); g.stroke(polylinePath(pts)); }
  }

  // ---- 7. roads: all casings, then all fills, so junctions merge
  const roads = T.feats.filter((f) => (f.terrain === 'road' || f.terrain === 'sunken_road') && f.shape === 'line' && vis(f, 30))
    .map((f) => ({ f, path: polylinePath(smoothLine(f.pts, Math.max(4, 3 * px))), w: Math.max(f.width, 4.2 * px) }));
  g.lineJoin = 'round'; g.lineCap = 'round';
  for (const r of roads) { g.strokeStyle = r.f.terrain === 'sunken_road' ? 'rgba(104,86,60,0.8)' : 'rgba(128,110,80,0.75)'; g.lineWidth = r.w + Math.max(2.2 * px, 2.2) * (r.f.terrain === 'sunken_road' ? 1.5 : 1); g.stroke(r.path); }
  for (const r of roads) { g.strokeStyle = r.f.terrain === 'sunken_road' ? '#d8c79e' : '#f1e8cf'; g.lineWidth = r.w; g.stroke(r.path); }

  // ---- 8. enclosures, buildings and towns
  for (const f of T.feats) {
    if (!vis(f, 30)) continue;
    const t = f.terrain;
    if ((t === 'wall' || t === 'high_wall') && f.shape !== 'line') { const p = shapePath(f); g.fillStyle = '#dcd8bc'; g.fill(p); g.strokeStyle = t === 'high_wall' ? '#5e5146' : '#7d7466'; g.lineWidth = Math.max(1.0 * px, 1.2); g.stroke(p); }
    else if (t === 'town') town(g, f, px);
    else if (t === 'building') { if (f.shape === 'rect') building(g, f, px); else { const p = shapePath(f); g.fillStyle = '#a65d45'; g.fill(p); } }
  }

  // ---- 9. linear obstacles: hedges, walls, fences, stakes, earthworks
  for (const f of T.feats) {
    const t = f.terrain;
    if (!vis(f, 20)) continue;
    const lineLike = f.shape === 'line' ? f.pts : f.shape === 'rect' && (t === 'hedge' || t === 'fence' || t === 'stakes') ? [...rectCorners(f), rectCorners(f)[0]] : f.shape === 'poly' && (t === 'hedge' || t === 'fence' || t === 'stakes') ? [...f.pts, f.pts[0]] : null;
    if (!lineLike) continue;
    const path = polylinePath(lineLike);
    if (t === 'hedge') {
      g.strokeStyle = 'rgba(86,118,63,0.75)'; g.lineWidth = Math.max(Math.min(f.width || 3, 2.5), 1.1 * px); g.stroke(path);
      const step = Math.max(3.2, 2.4 * px), r = Math.max(1.5, 0.95 * px);
      g.fillStyle = '#58783f'; g.beginPath();
      for (let i = 0; i + 1 < lineLike.length; i++) { const [ax, ay] = lineLike[i], [bx, by] = lineLike[i + 1], L = Math.hypot(bx - ax, by - ay), n = Math.max(1, Math.floor(L / step)); for (let k = 0; k <= n; k++) { const x = ax + ((bx - ax) * k) / n, y = ay + ((by - ay) * k) / n; g.moveTo(x + r, y); g.arc(x, y, r * (0.8 + 0.4 * hash2(i, k, 5)), 0, Math.PI * 2); } }
      g.fill();
    } else if (t === 'wall' || t === 'high_wall') { g.lineCap = 'square'; g.strokeStyle = t === 'high_wall' ? '#5e5146' : '#7d7466'; g.lineWidth = Math.max(Math.min(f.width || 1.5, 2.2), (t === 'high_wall' ? 1.4 : 1.0) * px); g.stroke(path); g.lineCap = 'round'; }
    else if (t === 'fence') { g.setLineDash([Math.max(3, 3 * px), Math.max(2, 2 * px)]); g.strokeStyle = '#8b744f'; g.lineWidth = Math.max(0.8, 0.9 * px); g.stroke(path); g.setLineDash([]); }
    else if (t === 'stakes' || t === 'beach_obstacles') { g.setLineDash([Math.max(0.8, px), Math.max(1.6, 1.8 * px)]); g.strokeStyle = '#5b4630'; g.lineWidth = Math.max(f.width || 2, 1.6 * px); g.stroke(path); g.setLineDash([]); }
    else if (t === 'trench' || t === 'earthworks' || t === 'at_ditch') {
      g.strokeStyle = '#7d6644'; g.lineWidth = Math.max(f.width || 2, 1.4 * px); g.stroke(path);
      g.setLineDash([Math.max(1, px), Math.max(3, 3 * px)]); g.lineWidth = Math.max(f.width || 2, 1.4 * px) * 2.2; g.strokeStyle = 'rgba(93,72,44,0.55)'; g.stroke(path); g.setLineDash([]);
    }
  }

  // ---- 10. paper grain
  g.setTransform(1, 0, 0, 1, 0, 0);
  g.globalCompositeOperation = 'multiply'; g.globalAlpha = 0.16;
  g.fillStyle = g.createPattern(grain(), 'repeat'); g.fillRect(0, 0, W, H);
  g.globalCompositeOperation = 'source-over'; g.globalAlpha = 1;
  return cv;
}

// ---------------------------------------------------------------- area textures
// crops and plough as a patchwork of fields, each with its own tint and furrow direction
function fields(g, f, path, t, px, x0, y0, X1, Y1) {
  const tints = t === 'crops' ? ['#d8cc95', '#cfc489', '#c9c891', '#b9c48d', '#aebd86', '#c2c894', '#d6d0a0', '#b3c18f'] : ['#cbb994', '#c8b590', '#cdbc97', '#c6b38e'];
  const stripe = t === 'crops' ? 'rgba(140,125,70,0.09)' : 'rgba(115,88,55,0.14)';
  const [bx0, by0, bx1, by1] = f.bb;
  const ax0 = Math.max(bx0, x0 - 50), ay0 = Math.max(by0, y0 - 50), ax1 = Math.min(bx1, X1 + 50), ay1 = Math.min(by1, Y1 + 50);
  g.save(); g.clip(path);
  g.fillStyle = tints[0]; g.fill(path);
  const RH = 260, sp = Math.max(t === 'crops' ? 7 : 4.5, 2.3 * px);
  for (let r = Math.floor(ay0 / RH); r * RH < ay1; r++) {
    let cx = Math.floor(ax0 / 400) * 400 - 400 * hash2(r, 1, 77);
    for (let k = 0; cx < ax1; k++) {
      const wdt = 180 + 320 * hash2(r, k, 78), fy0 = r * RH, fx0 = cx;
      cx += wdt;
      if (cx < ax0) continue;
      const h = hash2(r, k, 79);
      g.fillStyle = tints[Math.floor(h * tints.length)];
      g.fillRect(fx0, fy0, wdt, RH);
      // furrows
      const ang = (hash2(r, k, 80) < 0.5 ? 0 : Math.PI / 2) + (hash2(r, k, 81) - 0.5) * 0.25;
      const ca = Math.cos(ang), sa = Math.sin(ang), mx = fx0 + wdt / 2, my = fy0 + RH / 2, ext = Math.hypot(wdt, RH) / 2;
      g.save(); g.beginPath(); g.rect(fx0, fy0, wdt, RH); g.clip();
      g.beginPath();
      for (let d = -ext; d <= ext; d += sp) { g.moveTo(mx + ca * -ext - sa * d, my + sa * -ext + ca * d); g.lineTo(mx + ca * ext - sa * d, my + sa * ext + ca * d); }
      g.strokeStyle = stripe; g.lineWidth = Math.max(sp * 0.3, 0.5 * px); g.stroke();
      g.restore();
      // field margin
      g.strokeStyle = 'rgba(246,240,214,0.22)'; g.lineWidth = Math.max(1.5, 0.7 * px); g.strokeRect(fx0, fy0, wdt, RH);
    }
  }
  g.restore();
}
function marsh(g, f, path, px, x0, y0, X1, Y1) {
  const sp = Math.max(22, 10 * px);
  const [bx0, by0, bx1, by1] = f.bb;
  g.save(); g.clip(path);
  g.beginPath();
  const pools = new Path2D();
  for (let j = Math.floor(Math.max(by0, y0 - sp) / sp); j * sp < Math.min(by1, Y1 + sp); j++) for (let i = Math.floor(Math.max(bx0, x0 - sp) / sp); i * sp < Math.min(bx1, X1 + sp); i++) {
    const x = (i + (j & 1) * 0.5 + 0.25 * hash2(i, j, 31)) * sp, y = (j + 0.3 * hash2(i, j, 32)) * sp, L = sp * 0.38;
    g.moveTo(x - L, y); g.lineTo(x + L, y);
    for (const dx of [-0.45, 0, 0.45]) { g.moveTo(x + dx * L, y); g.lineTo(x + dx * L * 1.3, y - L * (dx === 0 ? 0.7 : 0.5)); }
    if (hash2(i, j, 33) < 0.18) { pools.moveTo(x + sp * 0.3, y + sp * 0.35); pools.ellipse(x, y + sp * 0.35, sp * 0.3, sp * 0.14, 0, 0, Math.PI * 2); }
  }
  g.fillStyle = 'rgba(150,190,205,0.55)'; g.fill(pools);
  g.strokeStyle = 'rgba(70,105,80,0.65)'; g.lineWidth = Math.max(0.8, 0.8 * px); g.stroke();
  g.restore();
}
function speckle(g, f, path, px, t) {
  const [bx0, by0, bx1, by1] = f.bb, sp = Math.max(8, 4 * px);
  g.save(); g.clip(path); g.beginPath();
  for (let y = by0; y < by1; y += sp) for (let x = bx0; x < bx1; x += sp) {
    const h = hash2(Math.round(x), Math.round(y), 41); if (h > 0.55) continue;
    const r = Math.max(0.6 * px, sp * 0.18 * (0.5 + h));
    g.moveTo(x + r, y); g.arc(x + sp * hash2(x | 0, y | 0, 42), y + sp * hash2(x | 0, y | 0, 43), r, 0, Math.PI * 2);
  }
  g.fillStyle = t === 'cliff' ? 'rgba(80,65,50,0.5)' : 'rgba(110,100,85,0.45)'; g.fill(); g.restore();
}
// Stamp directly into the terrain tile. Spacing has a screen-space floor
// so a zoomed-out forest doesn't enumerate millions of sub-pixel trees.
function baseWoods(g, T, px, x0, y0, X1, Y1, contains = inside) {
  const W = WOODS[T.base];
  if (!W) return;
  // Base cover stops at explicit land uses and water. Roads and streams
  // are drawn later, on top of this layer.
  const areas = T.feats.filter(f => f.shape !== 'line' && overlaps(f.bb, x0 - 30, y0 - 30, X1 + 30, Y1 + 30));
  scatterWoods(g, W, px, x0, y0, X1, Y1, [0, 0, T.width, T.height],
    (x, y) => !areas.some(f => x >= f.bb[0] && x <= f.bb[2] && y >= f.bb[1] && y <= f.bb[3] && contains(f, x, y)));
}

function woods(g, f, W, px, x0, y0, X1, Y1) {
  scatterWoods(g, W, px, x0, y0, X1, Y1, f.bb, (x, y) => inside(f, x, y));
}

function scatterWoods(g, W, px, x0, y0, X1, Y1, bounds, isIn, density) {
  const sp = Math.max(W.sp, 4.2 * px), salt = Math.round(sp * 10);
  const [bx0, by0, bx1, by1] = bounds;
  const r = Math.min(sp, Math.max(10, 4.2 * px));
  const paint = canopyPainter(g, px, r * 0.66);
  for (let j = Math.floor(Math.max(by0, y0 - 2 * sp) / sp); j * sp <= Math.min(by1, Y1 + 2 * sp); j++)
    for (let i = Math.floor(Math.max(bx0, x0 - 2 * sp) / sp); i * sp <= Math.min(bx1, X1 + 2 * sp); i++) {
      const x = (i + 0.1 + 0.8 * hash2(i, j, salt + 2)) * sp, y = (j + 0.1 + 0.8 * hash2(i, j, salt + 3)) * sp;
      if (hash2(i, j, salt + 1) > W.dense * (density ? density(x, y) : 1) || !isIn(x, y)) continue;
      paint(x, y, r * (0.5 + 0.38 * hash2(i, j, salt + 4)), hash2(i, j, salt + 5));
    }
}
function orchard(g, f, px, x0, y0, X1, Y1) {
  const path = shapePath(f);
  g.fillStyle = GROUND.orchard; g.fill(path);
  const sp = Math.max(9, 4 * px), r = Math.max(2.6, 1.3 * px);
  const rot = f.shape === 'rect' ? ((f.rot || 0) * Math.PI) / 180 : 0, ca = Math.cos(rot), sa = Math.sin(rot);
  const [bx0, by0, bx1, by1] = f.bb, cx = (bx0 + bx1) / 2, cy = (by0 + by1) / 2, ext = Math.hypot(bx1 - bx0, by1 - by0) / 2;
  const paint = canopyPainter(g, px, r);
  const du = (x, y) => (x - cx) * ca + (y - cy) * sa;
  const dv = (x, y) => (y - cy) * ca - (x - cx) * sa;
  const corners = [[x0, y0], [X1, y0], [X1, Y1], [x0, Y1]];
  const first = fn => Math.max(0, Math.floor((Math.min(...corners.map(([x, y]) => fn(x, y))) + ext - 2 * r) / sp));
  const last = fn => Math.min(Math.floor(2 * ext / sp), Math.ceil((Math.max(...corners.map(([x, y]) => fn(x, y))) + ext + 2 * r) / sp));
  const i0 = first(du), i1 = last(du), j1 = last(dv);
  for (let j = first(dv); j <= j1; j++) for (let i = i0; i <= i1; i++) {
    const u = i * sp - ext, v = j * sp - ext;
    const x = cx + u * ca - v * sa, y = cy + u * sa + v * ca;
    if (inside(f, x, y)) paint(x, y, r * (0.9 + 0.25 * hash2(i, j, 31)), hash2(i, j, 32));
  }
  g.strokeStyle = 'rgba(90,110,60,0.4)'; g.lineWidth = Math.max(0.8, 0.8 * px); g.stroke(path);
}
function house(g, cx, cy, w, h, rot, px, hv) {
  const roofs = ['#a9583f', '#9c513d', '#b26b4b', '#8f5946', '#a8644a'];
  w = Math.max(w, 1.5 * px); h = Math.max(h, 1.5 * px);
  g.save(); g.translate(cx, cy); g.rotate(rot);
  const sh = Math.max(1.2, 0.9 * px);
  g.fillStyle = 'rgba(40,30,20,0.35)'; g.fillRect(-w / 2 + sh, -h / 2 + sh, w, h);
  g.fillStyle = roofs[Math.floor(hv * roofs.length)]; g.fillRect(-w / 2, -h / 2, w, h);
  // pitched roof: the lit half lighter, ridge along the long side
  g.fillStyle = 'rgba(255,235,210,0.22)';
  if (w >= h) g.fillRect(-w / 2, -h / 2, w, h / 2); else g.fillRect(-w / 2, -h / 2, w / 2, h);
  g.strokeStyle = 'rgba(60,35,25,0.75)'; g.lineWidth = Math.max(0.35, 0.6 * px); g.strokeRect(-w / 2, -h / 2, w, h);
  g.restore();
}
// a farm or château: a large footprint is a ring of ranges round a courtyard, a small one a single house
function building(g, f, px) {
  const rot = ((f.rot || 0) * Math.PI) / 180, [W, H] = f.size, hv = hash2(f.idx, 3, 9);
  if (Math.min(W, H) < 36) { house(g, f.c[0], f.c[1], W, H, rot, px, hv); return; }
  const ca = Math.cos(rot), sa = Math.sin(rot), d = Math.min(13, Math.min(W, H) * 0.22);
  const at = (u, v) => [f.c[0] + u * ca - v * sa, f.c[1] + u * sa + v * ca];
  g.fillStyle = '#e8dfca'; g.fill(shapePath(f));
  const ranges = [[0, -H / 2 + d / 2, W, d], [0, H / 2 - d / 2, W * 0.8, d], [-W / 2 + d / 2, 0, d, H - 2 * d], [W / 2 - d / 2, -H * 0.1, d, H * 0.5]];
  ranges.forEach(([u, v, w, h], k) => { const [x, y] = at(u, v); house(g, x, y, w, h, rot, px, hash2(f.idx, k, 10)); });
  // chapel / tower in the court
  const [cx, cy] = at(W * 0.1, H * 0.12); house(g, cx, cy, Math.min(14, W * 0.18), Math.min(9, H * 0.12), rot, px, 0.99);
}
function town(g, f, px) {
  const path = shapePath(f);
  g.fillStyle = GROUND.town; g.fill(path);
  g.strokeStyle = 'rgba(120,100,75,0.5)'; g.lineWidth = Math.max(0.8, 0.8 * px); g.stroke(path);
  const rot = f.shape === 'rect' ? ((f.rot || 0) * Math.PI) / 180 : 0, ca = Math.cos(rot), sa = Math.sin(rot);
  const [bx0, by0, bx1, by1] = f.bb;
  const cx = f.shape === 'rect' || f.shape === 'circle' ? f.c[0] : (bx0 + bx1) / 2, cy = f.shape === 'rect' || f.shape === 'circle' ? f.c[1] : (by0 + by1) / 2;
  const hu = f.shape === 'rect' ? f.size[0] / 2 : (bx1 - bx0) / 2, hv = f.shape === 'rect' ? f.size[1] / 2 : (by1 - by0) / 2;
  const PU = 24, PV = 20;
  // a street through the middle on the long axis
  const longU = hu >= hv;
  for (let v = -hv + PV / 2; v < hv; v += PV) for (let u = -hu + PU / 2; u < hu; u += PU) {
    const i = Math.round(u), j = Math.round(v);
    if (longU ? Math.abs(v) < 6 : Math.abs(u) < 6) continue;
    const h = hash2(i + f.idx * 131, j, 51);
    if (h > 0.78) continue;
    const bw = 9 + 7 * hash2(i, j, 52), bh = 7 + 4 * hash2(i, j, 53);
    const uu = u + (hash2(i, j, 54) - 0.5) * 4, vv = v + (hash2(i, j, 55) - 0.5) * 3;
    if (Math.abs(uu) + bw / 2 > hu || Math.abs(vv) + bh / 2 > hv) continue;
    const x = cx + uu * ca - vv * sa, y = cy + uu * sa + vv * ca;
    if (!inside(f, x, y)) continue;
    house(g, x, y, bw, bh, rot + (h < 0.08 ? Math.PI / 2 : 0), px, hash2(i, j, 56));
  }
}

// shared with the natural-map renderer (atlas.js)
export { baseWoods, scatterWoods, hash2, shapePath, inside, rectCorners, smoothLine, ribbon, polylinePath, overlaps, grain, marsh, speckle, orchard, building, town, GROUND, WATER, WATER_EDGE, AREA_WATER, WOODS, LINEAR };
