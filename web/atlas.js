// Atlas terrain renderer, second style (the default; Settings > "Natural map" off gives the first style in
// terrain.js). Rendering only: it reads the engine's height grid and the scenario's map features and never
// touches the simulation. What it changes, compared with terrain.js:
//  - feature outlines (woods, fields, marsh, rock, sand, water areas) are drawn as natural edges: the true
//    outline, densified, corners rounded and displaced along its normal by deterministic zero-mean noise, so a
//    surveyed rectangle reads as a wood or a field, not a box; the footprint stays where the scenario puts it;
//  - woods get a soft feathered margin, and tree crowns follow the same natural edge;
//  - crops and plough are a per-pixel patchwork of parcels: blocks of land (warped Voronoi cells) whose
//    strips run along the contour of the ground under them, each parcel with its own crop and furrow line;
//  - hillshade is multi-directional (USGS-style weighted azimuths), sampled bicubically, from the unblurred
//    grid on real elevation (map.dem) and from the smoothed, gently domain-warped grid on hand-built relief
//    (so a ridge swept along a straight line does not shade as a racetrack); contours follow the same field
//    and real-elevation maps get height labels;
//  - open ground carries fine, world-anchored grain and grass patches that fade in with zoom, so flat plains
//    are not a single flat fill at close range.
import {
  hash2, shapePath, inside, rectCorners, smoothLine, ribbon, polylinePath, overlaps, grain, marsh, speckle,
  orchard, building, town, GROUND, WATER, WATER_EDGE, AREA_WATER, WOODS, LINEAR,
} from './terrain.js';

// ---------------------------------------------------------------- noise (a 256^2 periodic lattice)
const NT = new Float32Array(256 * 256);
for (let i = 0; i < NT.length; i++) NT[i] = hash2(i & 255, i >> 8, 901) * 2 - 1;
function vn(x, y) {
  const ix = Math.floor(x), iy = Math.floor(y), tx = x - ix, ty = y - iy;
  const sx = tx * tx * (3 - 2 * tx), sy = ty * ty * (3 - 2 * ty);
  const x0 = ix & 255, x1 = (ix + 1) & 255, y0 = (iy & 255) << 8, y1 = ((iy + 1) & 255) << 8;
  const a = NT[y0 + x0], b = NT[y0 + x1], c = NT[y1 + x0], d = NT[y1 + x1];
  return a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy;
}
const fbm3 = (x, y, s) => 0.57 * vn(x / s, y / s) + 0.29 * vn(x / (s * 0.43) + 17.1, y / (s * 0.43) - 3.7) + 0.14 * vn(x / (s * 0.18) - 9.3, y / (s * 0.18) + 21.9);
const smooth = (a, b, x) => { const t = Math.max(0, Math.min(1, (x - a) / (b - a))); return t * t * (3 - 2 * t); };

// ---------------------------------------------------------------- natural outlines
const NATURAL = new Set(['forest', 'light_woods', 'crops', 'plough', 'grass', 'marsh', 'rocky', 'scree', 'shingle', 'beach', 'firm_sand',
  'sea', 'shallows', 'river', 'stream', 'open', 'orchard_free', 'cliff', 'earthworks_area']);
function ringOf(f) {
  if (f.shape === 'rect') return rectCorners(f);
  if (f.shape === 'poly') return f.pts.map((p) => [p[0], p[1]]);
  if (f.shape === 'circle') { const n = 48; return Array.from({ length: n }, (_, k) => [f.c[0] + f.r * Math.cos((k / n) * 2 * Math.PI), f.c[1] + f.r * Math.sin((k / n) * 2 * Math.PI)]); }
  return null;
}
// the feature's outline as a closed natural ring (cached on the feature: world-space, so every tile agrees)
function naturalRing(f) {
  if (f._ring !== undefined) return f._ring;
  if (ROUGH) return (f._ring = roughRing(f)); // stronger multi-octave edge (below); the rest of this body is superseded
  const base = NATURAL.has(f.terrain) && f.shape !== 'line' ? ringOf(f) : null;
  if (!base || base.length < 3) return (f._ring = null);
  let per = 0;
  for (let i = 0; i < base.length; i++) { const a = base[i], b = base[(i + 1) % base.length]; per += Math.hypot(b[0] - a[0], b[1] - a[1]); }
  const [bx0, by0, bx1, by1] = f.bb, ext = Math.min(bx1 - bx0, by1 - by0);
  // edge amplitude: a few percent of the feature's size, 4..40 m (a 200 m field wavers by ~13 m)
  const amp = Math.max(4, Math.min(40, ext * 0.065));
  const step = Math.max(2.5, Math.min(amp * 0.45, per / 1200));
  const pts = [];
  for (let i = 0; i < base.length; i++) {
    const a = base[i], b = base[(i + 1) % base.length], L = Math.hypot(b[0] - a[0], b[1] - a[1]), n = Math.max(1, Math.round(L / step));
    for (let k = 0; k < n; k++) pts.push([a[0] + ((b[0] - a[0]) * k) / n, a[1] + ((b[1] - a[1]) * k) / n]);
  }
  const N = pts.length;
  // round the corners: moving average over ~1.2 amplitudes of outline (a radius well inside the shape)
  const win = Math.max(1, Math.round((amp * 1.2) / step));
  let cur = pts;
  for (let pass = 0; pass < 2; pass++) {
    const out = new Array(N);
    for (let i = 0; i < N; i++) {
      let sx = 0, sy = 0;
      for (let k = -win; k <= win; k++) { const p = cur[(i + k + N) % N]; sx += p[0]; sy += p[1]; }
      out[i] = [sx / (2 * win + 1), sy / (2 * win + 1)];
    }
    cur = out;
  }
  // displace along the normal by zero-mean noise: the area is kept on average
  const salt = (f.idx || 0) * 37.3;
  const ring = new Array(N);
  for (let i = 0; i < N; i++) {
    const p = cur[i], a = cur[(i - 1 + N) % N], b = cur[(i + 1) % N];
    const dx = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dx, dy) || 1;
    const d = amp * (fbm3(p[0] + salt, p[1] - salt, amp * 5) + 0.35 * vn(p[0] / (amp * 0.6) + salt, p[1] / (amp * 0.6)));
    ring[i] = [p[0] + (dy / l) * d, p[1] - (dx / l) * d];
  }
  return (f._ring = ring);
}
function ringPath(ring) { const p = new Path2D(); p.moveTo(ring[0][0], ring[0][1]); for (let i = 1; i < ring.length; i++) p.lineTo(ring[i][0], ring[i][1]); p.closePath(); return p; }
function naturalPath(f) { const r = naturalRing(f); return r ? ringPath(r) : shapePath(f); }
// point-in-ring with the ring's edges bucketed by y (rings have hundreds of vertices, woods thousands of trees)
function ringTester(ring) {
  let y0 = Infinity, y1 = -Infinity;
  for (const p of ring) { y0 = Math.min(y0, p[1]); y1 = Math.max(y1, p[1]); }
  const nb = Math.max(1, Math.min(512, ring.length >> 2)), bh = (y1 - y0) / nb || 1, B = Array.from({ length: nb }, () => []);
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const a = ring[j], b = ring[i], lo = Math.min(a[1], b[1]), hi = Math.max(a[1], b[1]);
    for (let k = Math.max(0, Math.floor((lo - y0) / bh)); k <= Math.min(nb - 1, Math.floor((hi - y0) / bh)); k++) B[k].push(a[0], a[1], b[0], b[1]);
  }
  return (x, y) => {
    if (y < y0 || y > y1) return false;
    const E = B[Math.min(nb - 1, Math.floor((y - y0) / bh))];
    let ins = false;
    for (let q = 0; q < E.length; q += 4) { const xi = E[q + 2], yi = E[q + 3], xj = E[q], yj = E[q + 1]; if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) ins = !ins; }
    return ins;
  };
}
const bbGrow = (f) => { const r = naturalRing(f); if (!r) return f.bb; let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity; for (const [x, y] of r) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); } return [Math.min(x0, f.bb[0]), Math.min(y0, f.bb[1]), Math.max(x1, f.bb[2]), Math.max(y1, f.bb[3])]; };

// ---------------------------------------------------------------- preparation
function boxBlur(src, gw, gh, rad, passes) {
  let cur = src;
  const tmp = new Float32Array(gw * gh);
  for (let pass = 0; pass < passes; pass++) {
    const out = new Float32Array(gw * gh);
    for (let y = 0; y < gh; y++) {
      let acc = 0; const row = y * gw;
      for (let k = -rad; k <= rad; k++) acc += cur[row + Math.min(gw - 1, Math.max(0, k))];
      for (let x = 0; x < gw; x++) { tmp[row + x] = acc / (2 * rad + 1); acc += cur[row + Math.min(gw - 1, x + rad + 1)] - cur[row + Math.max(0, x - rad)]; }
    }
    for (let x = 0; x < gw; x++) {
      let acc = 0;
      for (let k = -rad; k <= rad; k++) acc += tmp[Math.min(gh - 1, Math.max(0, k)) * gw + x];
      for (let y = 0; y < gh; y++) { out[y * gw + x] = acc / (2 * rad + 1); acc += tmp[Math.min(gh - 1, y + rad + 1) * gw + x] - tmp[Math.max(0, y - rad) * gw + x]; }
    }
    cur = out;
  }
  return cur;
}
// Catmull-Rom bicubic sample of a grid at cell-centre coordinates (fx, fy in cells)
function bicubic(A, gw, gh, fx, fy) {
  fx = Math.max(0, Math.min(gw - 1, fx)); fy = Math.max(0, Math.min(gh - 1, fy));
  const ix = Math.floor(fx), iy = Math.floor(fy), tx = fx - ix, ty = fy - iy;
  const w = (t) => { const t2 = t * t, t3 = t2 * t; return [0.5 * (-t3 + 2 * t2 - t), 0.5 * (3 * t3 - 5 * t2 + 2), 0.5 * (-3 * t3 + 4 * t2 + t), 0.5 * (t3 - t2)]; };
  const wx = w(tx), wy = w(ty);
  let s = 0;
  for (let j = 0; j < 4; j++) {
    const yy = Math.max(0, Math.min(gh - 1, iy + j - 1)) * gw;
    let r = 0;
    for (let i = 0; i < 4; i++) r += wx[i] * A[yy + Math.max(0, Math.min(gw - 1, ix + i - 1))];
    s += wy[j] * r;
  }
  return s;
}
function marching(es, gw, gh, c, iv, warp) {
  const minor = [], major = [], majorL = [];
  for (let y = 0; y + 1 < gh; y++) for (let x = 0; x + 1 < gw; x++) {
    const a = es[y * gw + x], b = es[y * gw + x + 1], d = es[(y + 1) * gw + x + 1], e = es[(y + 1) * gw + x];
    const lo = Math.min(a, b, d, e), hi = Math.max(a, b, d, e);
    let k = Math.ceil(lo / iv); if (k * iv === lo) k++;
    for (; k * iv <= hi; k++) {
      const L = k * iv, x0 = (x + 0.5) * c, y0 = (y + 0.5) * c, pts = [];
      const edge = (va, vb, ax, ay, bx, by) => { if ((va < L) !== (vb < L)) { const t = (L - va) / (vb - va); pts.push(ax + (bx - ax) * t, ay + (by - ay) * t); } };
      edge(a, b, x0, y0, x0 + c, y0); edge(b, d, x0 + c, y0, x0 + c, y0 + c); edge(d, e, x0 + c, y0 + c, x0, y0 + c); edge(e, a, x0, y0 + c, x0, y0);
      const isMajor = Math.round(L / iv) % 5 === 0, arr = isMajor ? major : minor;
      for (let q = 0; q + 3 < pts.length; q += 4) {
        let p0x = pts[q], p0y = pts[q + 1], p1x = pts[q + 2], p1y = pts[q + 3];
        // contours of the warped field: a point q of the plain field shows at about q - warp(q)
        if (warp) { const w0 = warp(p0x, p0y), w1 = warp(p1x, p1y); p0x -= w0[0]; p0y -= w0[1]; p1x -= w1[0]; p1y -= w1[1]; }
        arr.push(p0x, p0y, p1x, p1y); if (isMajor) majorL.push(L);
      }
    }
  }
  return { minor: Float32Array.from(minor), major: Float32Array.from(major), majorL: Float32Array.from(majorL) };
}

// T is prepareTerrain's result; elevView the engine's raw height grid. Returns T extended for this renderer.
export function prepareAtlas(T, meta, elevView, mapSpec) {
  const { gw, gh, c } = T;
  const isDem = !!(mapSpec && mapSpec.dem);
  const raw = Float32Array.from(elevView);
  // real elevation is surveyed ground already smooth at the DEM's 30 m: shade it at full detail (one light
  // pass only takes the cell-scale stair off); hand-built relief keeps terrain.js's smoothing
  const hs = isDem ? boxBlur(raw, gw, gh, 1, 1) : T.es;
  // hand-built relief: a gentle domain warp (amplitude ~1/90 of the map, 15..60 m, wavelength ~10x) so the
  // straight sides and round ends of swept ridges wander like real ground; real elevation is never warped
  const wa = isDem ? 0 : Math.max(15, Math.min(60, Math.max(T.width, T.height) / 90)), wl = wa * 10;
  const warp = wa ? (x, y) => [wa * fbm3(x + 311, y - 97, wl), wa * fbm3(x - 523, y + 241, wl)] : null;
  // very smooth gradient for the lie of the land (field strips run along it)
  const big = boxBlur(T.es, gw, gh, Math.max(2, Math.round(160 / c)), 3);
  const bgx = new Float32Array(gw * gh), bgy = new Float32Array(gw * gh);
  for (let y = 0; y < gh; y++) for (let x = 0; x < gw; x++) {
    const i = y * gw + x, xl = Math.max(0, x - 1), xr = Math.min(gw - 1, x + 1), yu = Math.max(0, y - 1), yd = Math.min(gh - 1, y + 1);
    bgx[i] = (big[y * gw + xr] - big[y * gw + xl]) / ((xr - xl || 1) * c); bgy[i] = (big[yd * gw + x] - big[yu * gw + x]) / ((yd - yu || 1) * c);
  }
  let emin = Infinity, emax = -Infinity;
  for (let i = 0; i < gw * gh; i++) { emin = Math.min(emin, hs[i]); emax = Math.max(emax, hs[i]); }
  let { iv, minor, major } = T, majorL = new Float32Array(0);
  // contours from the same field the shading uses: real elevation at a finer interval (about 12 lines over
  // the relief), with heights on the heavier lines; hand-built relief keeps terrain.js's interval
  if (isDem && T.minor.length + T.major.length > 0) {
    const ivs = [1, 2, 2.5, 5, 10, 20, 25, 50, 100];
    iv = ivs.find((v) => (emax - emin) / v <= 14) || 100;
    ({ minor, major, majorL } = marching(hs, gw, gh, c, iv, null));
  } else if (warp && T.minor.length + T.major.length > 0) ({ minor, major } = marching(T.es, gw, gh, c, iv, warp));
  const feats = T.feats.map((f) => { const g = { ...f }; g.bb = bbGrow(g); return g; });
  const A = { ...T, isDem, hs, warp, bgx, bgy, emin, emax, iv, minor, major, majorL, feats, atlas: true };
  A.render = renderAtlas;
  return A;
}

// ---------------------------------------------------------------- field patchwork (per pixel)
const CROPS = [[216, 200, 140], [206, 190, 122], [196, 196, 136], [178, 192, 128], [164, 184, 120], [192, 198, 146], [222, 208, 156], [172, 190, 138], [204, 182, 128], [186, 178, 120]];
const PLOUGH = [[200, 180, 140], [192, 170, 132], [206, 188, 150], [186, 166, 128], [198, 176, 136]];
function makeFieldShader(T, px) {
  const B = 420, seeds = new Map();
  const seed = (i, j) => {
    const k = i * 65536 + j;
    let s = seeds.get(k);
    if (s) return s;
    const sx = (i + 0.18 + 0.64 * hash2(i, j, 601)) * B, sy = (j + 0.18 + 0.64 * hash2(i, j, 602)) * B;
    // strips run along the contour where the ground has a lie; on the flat, by district (a slow noise field)
    const gi = Math.max(0, Math.min(T.gh - 1, Math.floor(sy / T.c))) * T.gw + Math.max(0, Math.min(T.gw - 1, Math.floor(sx / T.c)));
    const gx = T.bgx[gi], gy = T.bgy[gi], m = Math.hypot(gx, gy);
    const flatA = Math.PI * (0.5 + 0.5 * vn(sx / 2600 + 3.3, sy / 2600 - 1.7)) + (hash2(i, j, 603) < 0.35 ? Math.PI / 2 : 0) + (hash2(i, j, 604) - 0.5) * 0.3;
    const slopeA = Math.atan2(gy, gx) + Math.PI / 2 + (hash2(i, j, 605) - 0.5) * 0.2;
    const t = smooth(0.004, 0.02, m), a = t > 0.5 ? slopeA : flatA;
    s = [sx, sy, Math.cos(a), Math.sin(a), 38 + 70 * hash2(i, j, 606), hash2(i, j, 607)];
    seeds.set(k, s);
    return s;
  };
  const mw = Math.max(0.9, 0.75 * px); // margin (balk, hedge foot) width
  const furrowVis = smooth(1.6, 3.5, 3.2 / px); // furrows only where they are 2+ px apart
  return (x, y, kind, out) => {
    // block (warped Voronoi): boundaries wander like lanes and old hedgerows
    const wx = x + 45 * vn(x / 230 + 7.7, y / 230), wy = y + 45 * vn(x / 230, y / 230 - 5.1);
    const ci = Math.floor(wx / B), cj = Math.floor(wy / B);
    let d1 = Infinity, d2 = Infinity, S = null, bi = 0, bj = 0;
    for (let j = cj - 1; j <= cj + 1; j++) for (let i = ci - 1; i <= ci + 1; i++) {
      const s = seed(i, j), d = Math.hypot(wx - s[0], wy - s[1]);
      if (d < d1) { d2 = d1; d1 = d; S = s; bi = i; bj = j; } else if (d < d2) d2 = d;
    }
    const edgeB = (d2 - d1) * 0.5;
    const ux = wx - S[0], uy = wy - S[1], u = ux * S[2] + uy * S[3], v = -ux * S[3] + uy * S[2];
    const sw = S[4], sidx = Math.floor(v / sw), fv = v / sw - sidx;
    const segL = 90 + 190 * hash2(bi * 31 + sidx, bj, 611), off = segL * hash2(bi, bj * 17 + sidx, 612);
    const kidx = Math.floor((u + off) / segL), fu = (u + off) / segL - kidx;
    const pid = hash2(bi * 977 + sidx, bj * 613 + kidx, 613);
    const edge = Math.min(edgeB, Math.min(fv, 1 - fv) * sw, Math.min(fu, 1 - fu) * segL);
    const P = kind === 2 ? PLOUGH : CROPS, col = P[Math.floor(pid * P.length)];
    const jit = 0.94 + 0.1 * hash2(bi + sidx, kidx, 614) + 0.03 * vn(x / 23, y / 23);
    let r = col[0] * jit, g = col[1] * jit, b = col[2] * jit;
    // furrows / drill rows along the strip (a few parcels across it)
    if (furrowVis > 0) {
      const across = hash2(bi, sidx * 7 + kidx, 615) < 0.2, fs = kind === 2 ? 3.2 : 4.2;
      const ph = (across ? u : v) / fs, sv = 0.5 + 0.5 * Math.cos(ph * 2 * Math.PI);
      const k = furrowVis * (kind === 2 ? 0.1 : 0.06) * sv;
      r *= 1 - k; g *= 1 - k; b *= 1 - k * 1.2;
    }
    // margins: a pale balk inside a block, a greener hedge foot on the block edge
    if (edge < mw * 2) {
      const t = 1 - smooth(mw * 0.6, mw * 2, edge);
      if (edgeB < mw * 2.2) { r += (150 - r) * t * 0.55; g += (168 - g) * t * 0.55; b += (112 - b) * t * 0.55; }
      else { r += (236 - r) * t * 0.35; g += (230 - g) * t * 0.35; b += (200 - b) * t * 0.35; }
    }
    out[0] = r; out[1] = g; out[2] = b;
  };
}

// ---------------------------------------------------------------- render
export function renderAtlas(T, x0, y0, wm, hm, R, o = {}) {
  const W = Math.max(1, Math.ceil(wm * R)), H = Math.max(1, Math.ceil(hm * R));
  const cv = document.createElement('canvas'); cv.width = W; cv.height = H;
  const g = cv.getContext('2d', { willReadFrequently: true });
  const mk = document.createElement('canvas'); mk.width = W; mk.height = H;
  const m = mk.getContext('2d', { willReadFrequently: true }); // field mask: red crops, green plough
  const px = 1 / R;
  const X1 = x0 + wm, Y1 = y0 + hm;
  const vis = (f, mg = 0) => overlaps(f.bb, x0 - mg, y0 - mg, X1 + mg, Y1 + mg);
  for (const c of [g, m]) c.setTransform(R, 0, 0, R, -x0 * R, -y0 * R);
  g.fillStyle = GROUND[T.base] || GROUND.open; g.fillRect(x0, y0, wm, hm);
  if (T.base === 'crops' || T.base === 'plough') { m.fillStyle = T.base === 'crops' ? '#f00' : '#0f0'; m.fillRect(x0, y0, wm, hm); }
  const fieldEdges = [];
  if (T.base !== 'crops' && T.base !== 'plough') faintTracks(g, T, px);

  // ---- 1. ground areas in scenario order; anything painted later clears the field mask under it
  for (const f of T.feats) {
    const t = f.terrain;
    if (!vis(f, 60)) continue;
    if (f.shape === 'line' && LINEAR.has(t)) continue;
    const path = naturalPath(f);
    if ((t === 'crops' || t === 'plough') && f.shape !== 'line') fieldEdges.push(f);
    if (t === 'crops' || t === 'plough') { m.fillStyle = t === 'crops' ? '#f00' : '#0f0'; m.fill(path); g.fillStyle = GROUND[t]; g.fill(path); continue; }
    m.fillStyle = '#000'; m.fill(path);
    if (AREA_WATER.has(t) || t === 'building' || t === 'town' || t === 'wall' || t === 'high_wall' || t === 'hedge' || t === 'fence') continue;
    if (t === 'forest' || t === 'light_woods') { g.fillStyle = t === 'light_woods' ? '#b5c28f' : '#8fa774'; g.fill(path); continue; }
    g.fillStyle = GROUND[t] || GROUND.open; g.fill(path);
    if (t === 'marsh') marsh(g, f, path, px, x0, y0, X1, Y1);
    else if (t === 'rocky' || t === 'scree' || t === 'shingle' || t === 'cliff') speckle(g, f, path, px, t);
  }

  // ---- 2. per pixel: fields, grain and grass patches, multi-directional hillshade, tint
  if (o.shade !== false) {
    const img = g.getImageData(0, 0, W, H), D = img.data, MK = m.getImageData(0, 0, W, H).data;
    const { gw, gh, c, hs, rel, emin, emax, warp } = T;
    const er = Math.max(1, emax - emin), rk = o.relief ?? 0.5;
    const hyp = Math.min(0.3, er / 120 + 0.14 * rk * Math.min(1, er / 8));
    const amp = 0.24 + 0.1 * rk, ao = T.rstd > 0.3 ? 0.03 + 0.03 * rk : 0;
    // vertical exaggeration: as terrain.js, a touch less on real ground, which has its own detail
    const zex = T.isDem ? Math.max(1, T.zex * 0.8) : T.zex;
    const alt = (40 * Math.PI) / 180, ca = Math.cos(alt), sa = Math.sin(alt);
    const MD = [[315, 0.45], [270, 0.2], [0, 0.2], [225, 0.15]].map(([az, w]) => [ca * Math.sin((az * Math.PI) / 180), -ca * Math.cos((az * Math.PI) / 180), w]);
    // light is computed on a lattice no finer than a quarter cell (the grid holds no detail below it) and
    // interpolated per pixel
    const step = Math.max(2, Math.floor(c / 4 / px)), LW = Math.ceil(W / step) + 2, LH = Math.ceil(H / step) + 2;
    const LF = new Float32Array(LW * LH), LT = new Float32Array(LW * LH), LS = new Float32Array(LW * LH), LA = new Float32Array(LW * LH);
    const dd = Math.max(c * 0.5, px * step);
    for (let j = 0; j < LH; j++) for (let i = 0; i < LW; i++) {
      let x = x0 + i * step * px, y = y0 + j * step * px;
      if (warp) { const w = warp(x, y); x += w[0]; y += w[1]; }
      const fx = x / c - 0.5, fy = y / c - 0.5, e = bicubic(hs, gw, gh, fx, fy);
      const dx = ((bicubic(hs, gw, gh, fx + dd / c, fy) - bicubic(hs, gw, gh, fx - dd / c, fy)) / (2 * dd)) * zex;
      const dy = ((bicubic(hs, gw, gh, fx, fy + dd / c) - bicubic(hs, gw, gh, fx, fy - dd / c)) / (2 * dd)) * zex;
      const nz = 1 / Math.sqrt(dx * dx + dy * dy + 1);
      let L = 0;
      for (let k = 0; k < 4; k++) L += MD[k][2] * ((-dx * MD[k][0] - dy * MD[k][1] + sa) * nz) / sa;
      const slope = Math.sqrt(dx * dx + dy * dy);
      const ia = Math.max(0, Math.min(gw - 1, Math.round(fx))), ja = Math.max(0, Math.min(gh - 1, Math.round(fy)));
      const q = j * LW + i;
      LF[q] = 1 + amp * Math.tanh((0.85 * (L - 1)) / amp) - 0.07 * Math.min(1, slope * 2.5);
      LT[q] = (e - emin) / er; LS[q] = slope / zex; LA[q] = rel[ja * gw + ia];
      LA[q] = bicubic(rel, gw, gh, fx, fy); // smooth relative-height term (the nearest-cell value above showed cell blocks)
    }
    const field = makeFieldShader(T, px), fc = [0, 0, 0];
    const hedge = makeHedgeShader(T, px), plainK = 1 - smooth(10, 40, er);
    const grainVis = smooth(0.5, 3, 2.5 / px), fineVis = smooth(1, 4, 0.8 / px);
    for (let q = 0; q < H; q++) {
      const ly = q / step, lj = Math.floor(ly), ty = ly - lj, y = y0 + (q + 0.5) * px;
      let o4 = q * W * 4;
      for (let p = 0; p < W; p++, o4 += 4) {
        const lx = p / step, li = Math.floor(lx), tx = lx - li, x = x0 + (p + 0.5) * px;
        const a00 = lj * LW + li, a10 = a00 + 1, a01 = a00 + LW, a11 = a01 + 1;
        const w00 = (1 - tx) * (1 - ty), w10 = tx * (1 - ty), w01 = (1 - tx) * ty, w11 = tx * ty;
        let f = LF[a00] * w00 + LF[a10] * w10 + LF[a01] * w01 + LF[a11] * w11;
        const h = LT[a00] * w00 + LT[a10] * w10 + LT[a01] * w01 + LT[a11] * w11;
        const sl = LS[a00] * w00 + LS[a10] * w10 + LS[a01] * w01 + LS[a11] * w11;
        const ra = LA[a00] * w00 + LA[a10] * w10 + LA[a01] * w01 + LA[a11] * w11;
        let r = D[o4], gg = D[o4 + 1], bb = D[o4 + 2];
        const kc = MK[o4] / 255, kp = MK[o4 + 1] / 255;
        if (kc + kp > 0.01) {
          field(x, y, kc >= kp ? 1 : 2, fc);
          if (kp > kc) { const hz = hedge(x, y); if (hz > 0) { fc[0] += (80 - fc[0]) * hz; fc[1] += (100 - fc[1]) * hz; fc[2] += (60 - fc[2]) * hz; } }
          const k = Math.min(1, kc + kp);
          r += (fc[0] - r) * k; gg += (fc[1] - gg) * k; bb += (fc[2] - bb) * k;
        } else {
          // grass: drier and lusher patches (~150 m), and lower, wetter ground a little greener
          const pt = 0.7 * vn(x / 150 + 5.5, y / 150) + 0.3 * vn(x / 45, y / 45 + 8.1), wet = 0.5 - h;
          const gk = 0.1 * pt + 0.03 * wet;
          r -= 10 * gk * 1.4; gg += 4 * gk; bb -= 6 * gk;
          // plains: broad patches of drier, sandier soil and lusher hollows, so open ground is not a blank sheet
          if (plainK > 0) {
            const so = 0.6 * vn(x / 520 + 1.3, y / 520 - 7.2) + 0.4 * vn(x / 170 - 4.4, y / 170 + 3.3);
            if (so > 0.12) { const t = Math.min(1, (so - 0.12) * 1.8) * 0.5 * plainK; r += (206 - r) * t; gg += (190 - gg) * t; bb += (144 - bb) * t; }
            else if (so < -0.28) { const t = Math.min(1, (-0.28 - so) * 1.8) * 0.32 * plainK; r += (140 - r) * t; gg += (174 - gg) * t; bb += (108 - bb) * t; }
          }
        }
        // world-anchored grain: tussocks (~6 m) and fine texture (~1.5 m), each fading in once it spans pixels
        let n = 0.02 * vn((0.5 * x + 0.866 * y) / 37, (-0.866 * x + 0.5 * y) / 37);
        // grain octaves on rotated, offset lattices (an axis-aligned value-noise lattice reads as pixel blocks)
        if (grainVis > 0) n += 0.03 * grainVis * vn((0.8 * x - 0.6 * y) / 6.3, (0.6 * x + 0.8 * y) / 6.3 + 17.3);
        if (fineVis > 0) n += 0.022 * fineVis * vn((0.28 * x + 0.96 * y) / 1.6 + 40, (-0.96 * x + 0.28 * y) / 1.6);
        f *= (1 + n) * (1 + ao * ra);
        // steep ground drifts toward bare earth, high ground toward a pale ochre
        const sk = Math.min(1, sl / 0.14) * 0.2;
        r += (150 - r) * sk; gg += (134 - gg) * sk; bb += (100 - bb) * sk;
        const ht = hyp * h;
        r += (226 - r) * ht; gg += (214 - gg) * ht; bb += (170 - bb) * ht;
        if (f <= 1) { r *= f; gg *= f; bb *= f; }
        else { const k = f - 1; r += (255 - r) * k * 0.9; gg += (252 - gg) * k * 0.9; bb += (235 - bb) * k * 0.7; }
        D[o4] = r; D[o4 + 1] = gg; D[o4 + 2] = bb;
      }
    }
    g.putImageData(img, 0, 0);
  }

  // ---- 2b. hedgerows round crop and plough features (uneven, with gaps and hedgerow trees)
  hedgerows(g, fieldEdges, px, x0, y0, X1, Y1);

  // ---- 3. contours (from the shaded field), with heights along the heavier lines on real elevation
  if (o.contours !== false) {
    const lw = Math.max(px * (T.isDem ? 1.0 : 0.8), 0.6);
    const strokeSegs = (S, width, col) => {
      g.beginPath();
      for (let i = 0; i < S.length; i += 4) { const ax = S[i], ay = S[i + 1]; if (ax < x0 - 20 || ax > X1 + 20 || ay < y0 - 20 || ay > Y1 + 20) continue; g.moveTo(ax, ay); g.lineTo(S[i + 2], S[i + 3]); }
      g.lineWidth = width; g.strokeStyle = col; g.lineCap = 'round'; g.stroke();
    };
    strokeSegs(T.minor, lw, T.isDem ? 'rgba(112,84,46,0.26)' : 'rgba(120,92,52,0.2)');
    strokeSegs(T.major, lw * 1.5, T.isDem ? 'rgba(100,70,38,0.45)' : 'rgba(110,80,44,0.34)');
    if (T.isDem && T.majorL.length) {
      const fs = o.labelPx || (o.relief ? 14 : 10.5 * Math.min(2, globalThis.devicePixelRatio || 1)), cellM = (fs * 22) / R, seen = new Set(), S = T.major;
      g.font = `600 ${(fs / R).toFixed(3)}px Georgia, serif`; g.textAlign = 'center'; g.textBaseline = 'middle';
      g.lineJoin = 'round'; g.lineWidth = (fs * 0.28) / R; g.strokeStyle = 'rgba(244,238,215,0.85)'; g.fillStyle = 'rgba(100,72,40,0.85)';
      for (let i = 0; i < S.length; i += 4) {
        const mx = (S[i] + S[i + 2]) / 2, my = (S[i + 1] + S[i + 3]) / 2;
        if (mx < x0 + cellM * 0.3 || mx > X1 - cellM * 0.3 || my < y0 + cellM * 0.3 || my > Y1 - cellM * 0.3) continue;
        const cx = Math.floor(mx / cellM), cy = Math.floor(my / cellM), key = cx + ',' + cy;
        const fx = mx / cellM - cx, fy = my / cellM - cy;
        if (seen.has(key) || Math.abs(fx - 0.5) > 0.2 || Math.abs(fy - 0.5) > 0.2) continue;
        seen.add(key);
        let ang = Math.atan2(S[i + 3] - S[i + 1], S[i + 2] - S[i]);
        if (ang > Math.PI / 2) ang -= Math.PI; else if (ang < -Math.PI / 2) ang += Math.PI;
        const txt = String(Math.round(T.majorL[i / 4]));
        g.save(); g.translate(mx, my); g.rotate(ang); g.strokeText(txt, 0, 0); g.fillText(txt, 0, 0); g.restore();
      }
    }
  }

  // ---- 4. water areas (flat, after shading), natural shorelines
  for (const f of T.feats) {
    if (!AREA_WATER.has(f.terrain) || f.shape === 'line' || !vis(f, 60)) continue;
    const path = naturalPath(f);
    g.fillStyle = f.terrain === 'shallows' ? GROUND.shallows : WATER; g.fill(path);
    g.save(); g.clip(path);
    g.strokeStyle = 'rgba(80,125,150,0.16)'; g.lineWidth = Math.max(18, 12 * px); g.stroke(path);
    g.strokeStyle = 'rgba(80,125,150,0.2)'; g.lineWidth = Math.max(6, 5 * px); g.stroke(path);
    g.restore();
    g.strokeStyle = WATER_EDGE; g.lineWidth = Math.max(1, 0.9 * px); g.stroke(path);
  }

  // ---- 5. woods (soft margin, crowns inside the natural edge) and orchards
  for (const f of T.feats) {
    if (!vis(f, 40)) continue;
    if (WOODS[f.terrain]) woodsOutliers(g, f, WOODS[f.terrain], px, x0, y0, X1, Y1);
    if (WOODS[f.terrain]) naturalWoods(g, f, WOODS[f.terrain], px, x0, y0, X1, Y1);
    else if (f.terrain === 'orchard') orchard(g, f, px, x0, y0, X1, Y1);
  }

  // ---- 6. streams and rivers: smooth, tapered at the source end
  for (const f of T.feats) {
    if (f.shape !== 'line' || (f.terrain !== 'stream' && f.terrain !== 'river') || !vis(f, f.width + 40)) continue;
    const pts = smoothLine(f.pts, Math.max(4, 3 * px));
    const minW = f.terrain === 'river' ? 2.6 * px : 1.7 * px;
    const n = pts.length, ws = pts.map((_, i) => Math.max(minW, f.width * (f.terrain === 'stream' ? 0.55 + 0.45 * Math.min(1, i / (n * 0.35)) : 1)));
    g.fillStyle = 'rgba(90,120,70,0.16)'; g.fill(ribbon(pts, ws.map((w) => w + Math.max(5 * px, 8)))); // damp, greener banks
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
      const st = Math.max(3.2, 2.4 * px), r = Math.max(1.5, 0.95 * px);
      g.fillStyle = '#58783f'; g.beginPath();
      for (let i = 0; i + 1 < lineLike.length; i++) { const [ax, ay] = lineLike[i], [bx, by] = lineLike[i + 1], L = Math.hypot(bx - ax, by - ay), n = Math.max(1, Math.floor(L / st)); for (let k = 0; k <= n; k++) { const x = ax + ((bx - ax) * k) / n, y = ay + ((by - ay) * k) / n; g.moveTo(x + r, y); g.arc(x, y, r * (0.8 + 0.4 * hash2(i, k, 5)), 0, Math.PI * 2); } }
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
  g.globalCompositeOperation = 'multiply'; g.globalAlpha = 0.12;
  g.fillStyle = g.createPattern(grain(), 'repeat'); g.fillRect(0, 0, W, H);
  g.globalCompositeOperation = 'source-over'; g.globalAlpha = 1;
  return cv;
}

function naturalWoods(g, f, W, px, x0, y0, X1, Y1) {
  const ring = naturalRing(f), path = ring ? ringPath(ring) : shapePath(f), isIn = ring ? ringTester(ring) : (x, y) => inside(f, x, y);
  // soft margin: scrub and shadow fading out a few metres beyond the edge, darker on the lee (south-east)
  g.save(); g.lineJoin = 'round';
  for (const [w, a] of [[16, 0.07], [9, 0.09], [4, 0.12]]) { g.strokeStyle = `rgba(60,82,44,${a})`; g.lineWidth = Math.max(w, w * 0.4 * px); g.stroke(path); }
  g.translate(Math.max(3, 1.5 * px), Math.max(3.5, 1.8 * px)); g.fillStyle = 'rgba(30,44,24,0.16)'; g.fill(path);
  g.restore();
  g.fillStyle = W.under; g.fill(path);
  const sp = Math.max(W.sp, 4.2 * px), salt = Math.round(sp * 10);
  const [bx0, by0, bx1, by1] = f.bb;
  const trees = [];
  // tree density thins toward clearings (slow noise), so a big wood is not one even carpet
  for (let j = Math.floor(Math.max(by0, y0 - 2 * sp) / sp); j * sp <= Math.min(by1, Y1 + 2 * sp); j++)
    for (let i = Math.floor(Math.max(bx0, x0 - 2 * sp) / sp); i * sp <= Math.min(bx1, X1 + 2 * sp); i++) {
      const x = (i + 0.1 + 0.8 * hash2(i, j, salt + 2)) * sp, y = (j + 0.1 + 0.8 * hash2(i, j, salt + 3)) * sp;
      const dens = W.dense * (0.82 + 0.3 * fbm3(x, y, 90));
      if (hash2(i, j, salt + 1) > dens) continue;
      if (!isIn(x, y)) continue;
      trees.push([x, y, sp * (0.52 + 0.3 * hash2(i, j, salt + 4)), hash2(i, j, salt + 5)]);
    }
  if (!trees.length) return;
  const circles = (k, dx, dy, filter) => { g.beginPath(); for (const t of trees) { if (filter && !filter(t)) continue; const r = t[2] * k; g.moveTo(t[0] + dx * t[2] + r, t[1] + dy * t[2]); g.arc(t[0] + dx * t[2], t[1] + dy * t[2], r, 0, Math.PI * 2); } };
  circles(1.0, 0.34, 0.38); g.fillStyle = 'rgba(28,44,22,0.36)'; g.fill();
  W.crowns.forEach((col, ci) => { circles(1.0, 0, 0, (t) => Math.floor(t[3] * 3) === ci); g.fillStyle = col; g.fill(); });
  circles(0.45, -0.28, -0.3); g.fillStyle = W.hi; g.globalAlpha = 0.5; g.fill(); g.globalAlpha = 1;
}


// ---------------------------------------------------------------- stronger natural edges, scattered trees, hedges, tracks
// (added after the first landing; they supersede the gentler outline above)
const ROUGH = true;
function shortSide(f, base) {
  if (f.shape === 'rect') return Math.min(f.size[0], f.size[1]);
  if (f.shape === 'circle') return 2 * f.r;
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  for (const [x, y] of base) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
  return Math.min(x1 - x0, y1 - y0);
}
// the true outline, densified, corners rounded, then displaced along its normal by four octaves of
// deterministic zero-mean noise: amplitude ~9% of the short side (water 4.5%), 6..80 m
function roughRing(f) {
  const base = NATURAL.has(f.terrain) && f.shape !== 'line' ? ringOf(f) : null;
  if (!base || base.length < 3) return null;
  const amp = Math.max(6, Math.min(80, shortSide(f, base) * (AREA_WATER.has(f.terrain) ? 0.045 : 0.09)));
  f._amp = amp;
  let per = 0;
  for (let i = 0; i < base.length; i++) { const a = base[i], b = base[(i + 1) % base.length]; per += Math.hypot(b[0] - a[0], b[1] - a[1]); }
  const step = Math.max(2, Math.min(amp * 0.2, per / 3000));
  const pts = [];
  for (let i = 0; i < base.length; i++) {
    const a = base[i], b = base[(i + 1) % base.length], L = Math.hypot(b[0] - a[0], b[1] - a[1]), n = Math.max(1, Math.round(L / step));
    for (let k = 0; k < n; k++) pts.push([a[0] + ((b[0] - a[0]) * k) / n, a[1] + ((b[1] - a[1]) * k) / n]);
  }
  const N = pts.length, win = Math.max(1, Math.round((amp * 0.9) / step));
  let cur = pts;
  for (let pass = 0; pass < 2; pass++) {
    const out = new Array(N);
    for (let i = 0; i < N; i++) { let sx = 0, sy = 0; for (let k = -win; k <= win; k++) { const p = cur[(i + k + N) % N]; sx += p[0]; sy += p[1]; } out[i] = [sx / (2 * win + 1), sy / (2 * win + 1)]; }
    cur = out;
  }
  const s = (f.idx || 0) * 53.7 + 11;
  const ring = new Array(N);
  for (let i = 0; i < N; i++) {
    const p = cur[i], a = cur[(i - 1 + N) % N], b = cur[(i + 1) % N], dx = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dx, dy) || 1, x = p[0], y = p[1];
    const n = 0.5 * vn(x / (amp * 6) + s, y / (amp * 6)) + 0.28 * vn(x / (amp * 2.4), y / (amp * 2.4) + s) + 0.15 * vn(x / amp - s, y / amp) + 0.07 * vn(x / (amp * 0.4), y / (amp * 0.4) - s);
    const d = 1.7 * amp * n;
    ring[i] = [x + (dy / l) * d, y - (dx / l) * d];
  }
  return ring;
}
function offsetRing(ring, D) {
  let A = 0; const N = ring.length;
  for (let i = 0; i < N; i++) { const a = ring[i], b = ring[(i + 1) % N]; A += a[0] * b[1] - b[0] * a[1]; }
  const sg = A > 0 ? 1 : -1;
  return ring.map((p, i) => { const a = ring[(i - 1 + N) % N], b = ring[(i + 1) % N], dx = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dx, dy) || 1; return [p[0] + (sg * dy / l) * D, p[1] - (sg * dx / l) * D]; });
}
// single trees and clumps scattered outside a wood's edge, thinning with distance
function woodsOutliers(g, f, W, px, x0, y0, X1, Y1) {
  const ring = naturalRing(f);
  if (!ring) return;
  const amp = f._amp || 10, D = Math.max(14, amp * 1.8);
  if (!f._outT) f._outT = [ringTester(ring), ringTester(offsetRing(ring, D * 0.45)), ringTester(offsetRing(ring, D))];
  const [inIn, inMid, inOut] = f._outT;
  const sp = Math.max(W.sp * 1.25, 5 * px), salt = Math.round(sp * 10) + 7;
  const bx0 = Math.max(f.bb[0] - D, x0 - 2 * sp), by0 = Math.max(f.bb[1] - D, y0 - 2 * sp), bx1 = Math.min(f.bb[2] + D, X1 + 2 * sp), by1 = Math.min(f.bb[3] + D, Y1 + 2 * sp);
  const trees = [];
  for (let j = Math.floor(by0 / sp); j * sp <= by1; j++) for (let i = Math.floor(bx0 / sp); i * sp <= bx1; i++) {
    const x = (i + 0.1 + 0.8 * hash2(i, j, salt)) * sp, y = (j + 0.1 + 0.8 * hash2(i, j, salt + 1)) * sp;
    if (!inOut(x, y) || inIn(x, y)) continue;
    const cl = 0.5 + 0.5 * vn(x / (amp * 1.1) + 3.1, y / (amp * 1.1) - 8.4);
    const dens = (inMid(x, y) ? 0.5 : 0.14) * (0.15 + 1.6 * cl * cl);
    if (hash2(i, j, salt + 2) > dens) continue;
    trees.push([x, y, sp * (0.42 + 0.34 * hash2(i, j, salt + 3)), hash2(i, j, salt + 4)]);
  }
  if (!trees.length) return;
  const circles = (k, dx, dy, filter) => { g.beginPath(); for (const t of trees) { if (filter && !filter(t)) continue; const r = t[2] * k; g.moveTo(t[0] + dx * t[2] + r, t[1] + dy * t[2]); g.arc(t[0] + dx * t[2], t[1] + dy * t[2], r, 0, Math.PI * 2); } };
  circles(1.0, 0.4, 0.45); g.fillStyle = 'rgba(28,44,22,0.3)'; g.fill();
  W.crowns.forEach((col, ci) => { circles(1.0, 0, 0, (t) => Math.floor(t[3] * 3) === ci); g.fillStyle = col; g.fill(); });
  circles(0.45, -0.28, -0.3); g.fillStyle = W.hi; g.globalAlpha = 0.5; g.fill(); g.globalAlpha = 1;
}
// block boundaries inside plough (same blocks as the patchwork): an uneven hedge with gaps, 0..1
function makeHedgeShader(T, px) {
  const B = 420, seeds = new Map();
  const seed = (i, j) => { const k = i * 65536 + j; let s = seeds.get(k); if (!s) { s = [(i + 0.18 + 0.64 * hash2(i, j, 601)) * B, (j + 0.18 + 0.64 * hash2(i, j, 602)) * B]; seeds.set(k, s); } return s; };
  return (x, y) => {
    const wx = x + 45 * vn(x / 230 + 7.7, y / 230), wy = y + 45 * vn(x / 230, y / 230 - 5.1);
    const ci = Math.floor(wx / B), cj = Math.floor(wy / B);
    let d1 = Infinity, d2 = Infinity;
    for (let j = cj - 1; j <= cj + 1; j++) for (let i = ci - 1; i <= ci + 1; i++) { const s = seed(i, j), d = Math.hypot(wx - s[0], wy - s[1]); if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) d2 = d; }
    const e = (d2 - d1) * 0.5;
    const hw = Math.max(1.2 + 1.6 * (0.5 + 0.5 * vn(x / 25, y / 25 + 2.2)), 0.7 * px);
    if (e > hw * 1.6) return 0;
    if (vn(x / 70 + 9.9, y / 70 - 1.1) < -0.45) return 0; // gaps
    return (1 - smooth(hw * 0.5, hw * 1.6, e)) * (0.6 + 0.3 * vn(x / 2.6, y / 2.6)) * 0.9;
  };
}
// hedgerows along the natural outline of crop and plough features: bushes in runs, gaps, the odd tree
function hedgerows(g, list, px, x0, y0, X1, Y1) {
  const st = Math.max(3, 2.2 * px), r0 = Math.max(1.5, 1.0 * px);
  for (const f of list) {
    if (!overlaps(f.bb, x0 - 30, y0 - 30, X1 + 30, Y1 + 30)) continue;
    const ring = naturalRing(f);
    if (!ring) continue;
    const bush = new Path2D(), trees = new Path2D(), shade = new Path2D();
    let acc = 0;
    for (let i = 0; i < ring.length; i++) {
      const a = ring[i], b = ring[(i + 1) % ring.length], L = Math.hypot(b[0] - a[0], b[1] - a[1]);
      for (acc += L; acc >= st; acc -= st) {
        const t = 1 - acc / Math.max(L, 1e-6), x = a[0] + (b[0] - a[0]) * Math.max(0, t), y = a[1] + (b[1] - a[1]) * Math.max(0, t);
        if (x < x0 - 20 || x > X1 + 20 || y < y0 - 20 || y > Y1 + 20) continue;
        if (vn(x / 60 + 4.4, y / 60 - 7.7) < -0.4) continue;
        const h = hash2(Math.round(x * 3), Math.round(y * 3), 77), r = r0 * (0.75 + 0.6 * h);
        shade.moveTo(x + r * 1.4, y + r * 0.5); shade.arc(x + r * 0.4, y + r * 0.5, r, 0, Math.PI * 2);
        bush.moveTo(x + r, y); bush.arc(x, y, r, 0, Math.PI * 2);
        if (h > 0.94) { const R = r * 2.3; trees.moveTo(x + R, y); trees.arc(x, y, R, 0, Math.PI * 2); }
      }
    }
    g.fillStyle = 'rgba(30,44,22,0.3)'; g.fill(shade);
    g.fillStyle = '#5c7c43'; g.fill(bush);
    g.fillStyle = '#56763f'; g.fill(trees);
  }
}
// faint tracks across open ground (visual only: worn paths, not roads; they carry no meaning in the sim)
function faintTracks(g, T, px) {
  const plainK = 1 - smooth(10, 40, T.emax - T.emin);
  if (plainK <= 0) return;
  if (!T._tracks) {
    const W = T.width, H = T.height, n = Math.max(2, Math.min(5, Math.round((W + H) / 3000))), out = [];
    for (let k = 0; k < n; k++) {
      const side = Math.floor(hash2(k, 1, 701) * 4), u = 0.15 + 0.7 * hash2(k, 2, 702);
      let x = side === 0 ? 0 : side === 1 ? W : u * W, y = side === 2 ? 0 : side === 3 ? H : u * H;
      let a = Math.atan2(H / 2 - y, W / 2 - x) + (hash2(k, 3, 703) - 0.5) * 1.2;
      const pts = [[x, y]];
      for (let s = 0; s < 2000; s++) {
        a += 0.18 * vn(x / 400 + k * 13.1, y / 400);
        x += 30 * Math.cos(a); y += 30 * Math.sin(a);
        pts.push([x, y]);
        if (x < -50 || y < -50 || x > W + 50 || y > H + 50) break;
      }
      out.push(polylinePath(smoothLine(pts, 12)));
    }
    T._tracks = out;
  }
  g.save(); g.lineCap = 'round'; g.lineJoin = 'round';
  for (const p of T._tracks) {
    g.strokeStyle = `rgba(184,170,124,${0.22 * plainK})`; g.lineWidth = Math.max(7, 2.6 * px); g.stroke(p);
    g.strokeStyle = `rgba(218,204,160,${0.6 * plainK})`; g.lineWidth = Math.max(2.2, 1.1 * px); g.stroke(p);
  }
  g.restore();
}
