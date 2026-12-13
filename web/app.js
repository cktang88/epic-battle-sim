// PixiJS reads snapshots from the simulation worker.
import { detailRegion } from './detail-region.js';
import { createRenderSchedule } from './render-schedule.js';
import { createUnitCues } from './unit-cues.js';
import { cellGeometry, fallbackGeometry, Z_MID, Z_CLOSE, BLOB_SIZE, BLOB_CORE } from './cell-geometry.js';
import { PlaybackStats, describeStats } from './playback-stats.js';
import { clearLabels } from './labels.js';
import { createViewer, pixelRatio } from './renderer.js';
import { connect } from './engine.js';
import * as PIXI from './vendor/pixi.min.mjs';
import { prepareTerrain, renderTerrain } from './terrain.js';
import { prepareAtlas } from './atlas.js';
import { createFx, fireTarget } from './fx.js';
import { Motion, PlaybackClock } from './playback.js';
import { createUI, firedLastTickLabel } from './ui.js';
import { createRanks, rankStep, updateParticles } from './ranks.js';

const $ = (id) => document.getElementById(id);
const ACT = { Idle: 0, Moving: 1, Firing: 2, Charging: 3, Melee: 4, Pursuing: 5, Evading: 6, Milling: 7, Fleeing: 8, Lull: 9, Rampage: 10 };

const opts = { dots: true, ticks: true, fire: true, fallen: true, labels: true, arrows: true, shade: true, contours: true, budget: 80000, res: 2, seed: 1 };
try { Object.assign(opts, JSON.parse(localStorage.getItem('bsim-opts') || '{}')); } catch (e) {}
if (opts.natural === undefined) opts.natural = true; // natural map style (atlas.js)
if (opts.fx === undefined) opts.fx = true; // battlefield effects (smoke, flashes, volleys, dust, trampled ground)
const saveOpts = () => { try { localStorage.setItem('bsim-opts', JSON.stringify(opts)); } catch (e) {} };

// Simulation state. A request belongs to one scenario for its entire life.
let module, client, snapshot, elevation, stride, cellStride, summary, generation = 0;
let inFlight = null, jumping = false, shown = null;
const motion = new Motion();
const synchronous = new URLSearchParams(location.search).get('sync') === '1';
const wantFigures = () => opts.dots && cam.s >= 0.6;
const wantFallen = () => opts.fallen && opts.dots && cam.s >= Z_CLOSE;

// ---------------- colour helpers
function mix(a, b, t) {
  const ar = (a >> 16) & 255, ag = (a >> 8) & 255, ab = a & 255, br = (b >> 16) & 255, bg = (b >> 8) & 255, bb = b & 255;
  return (Math.round(ar + (br - ar) * t) << 16) | (Math.round(ag + (bg - ag) * t) << 8) | Math.round(ab + (bb - ab) * t);
}
const lum = (c) => (0.299 * ((c >> 16) & 255) + 0.587 * ((c >> 8) & 255) + 0.114 * (c & 255)) / 255;
const grey = (c) => { const l = Math.round(lum(c) * 255); return (l << 16) | (l << 8) | l; };
// a Particle's numeric tint is read as 0xBBGGRR
const bgr = (c) => ((c & 255) << 16) | (c & 0xff00) | ((c >> 16) & 255);
const css = (c) => '#' + (c >>> 0).toString(16).padStart(6, '0');

// period palettes (fill; edge, symbol and label ink are derived unless given)
const PAL = {
  france: { fill: 0x2c56c8, name: 'French' }, britain: { fill: 0xd42c22, name: 'Anglo-Allied' }, prussia: { fill: 0x1f2d4e, name: 'Prussian' },
  austria: { fill: 0xf1ecdc, edge: 0x4d4a42, sym: 0x2e2c28, name: 'Austrian' }, russia: { fill: 0x1f7a45, name: 'Russian' },
  rome: { fill: 0xd2261d, name: 'Roman' }, carthage: { fill: 0x6c2fb8, name: 'Carthaginian' }, macedon: { fill: 0x2a5fcc, name: 'Macedonian' },
  persia: { fill: 0xe0701c, name: 'Persian' }, england: { fill: 0xd22c24, name: 'English' }, france_med: { fill: 0x2b52c6, name: 'French' },
  norman: { fill: 0x2a50b8, name: 'Norman' }, saxon: { fill: 0xcc2e26, name: 'English' }, theban: { fill: 0x1f6fa8, name: 'Theban' },
  sparta: { fill: 0xc0281f, name: 'Spartan' }, india: { fill: 0x1f9a62, name: 'Indian' },
};
const SIDE_RULES = [
  [/^French \(Napoleon\)/i, 'france'], [/Anglo|Wellington|British|Tarleton/i, 'britain'], [/Russo|Kutuzov|Russian/i, 'russia'],
  [/^Romans|Caesarians|^Roman/i, 'rome'], [/Carthag/i, 'carthage'], [/Macedon/i, 'macedon'], [/Persia/i, 'persia'],
  [/^English \(Henry/i, 'england'], [/^French \(d'Albret/i, 'france_med'], [/^English \(Harold/i, 'saxon'], [/Norman/i, 'norman'],
  [/Theban/i, 'theban'], [/Lacedaemon/i, 'sparta'], [/Indians/i, 'india'],
];
// Dot flags encode sixteen possible states and a melee bit. These colours
// depend on the unit palette, so mix them once when the scenario loads.
function figureTints(fill) {
  return Uint32Array.from({ length: 32 }, (_, i) => {
    const st = i & 15;
    let col = fill;
    if (st === 3 || st === 5) col = mix(grey(col), 0xd8402c, 0.25);
    else if (st === 1 || st === 2) col = mix(col, 0xf0b429, 0.3);
    else if (st === 4) col = mix(col, 0x3fae5a, 0.35);
    return bgr(i >= 16 ? mix(col, 0xffffff, 0.15) : col);
  });
}
const defaultTints = figureTints(0x888888);
function makeColor(base, p = {}) {
  const fill = p.fill ?? base;
  const edge = p.edge ?? mix(fill, 0x000000, 0.5);
  const light = lum(fill) > 0.62;
  return { fill, edge, sym: p.sym ?? (light ? 0x2e2c28 : 0xfbf7ec), ink: light ? 0x3d3a33 : mix(fill, 0x000000, 0.35), light: mix(fill, 0xffffff, 0.55), name: p.name,
    figures: figureTints(fill), rank: bgr(mix(fill, 0xffffff, 0.78)), rankRouting: bgr(mix(fill, 0xffffff, 0.35)) };
}

// ---------------- PIXI setup
const { app, backend } = await createViewer(PIXI, window, pixelRatio(window, opts.res)).catch(error => {
  $('err').style.display = 'block';
  $('err').textContent = 'Could not start graphics. Check WebGL or WebGPU availability. ' + error.message;
  throw error;
});
$('backend').textContent = backend;
$('stage').appendChild(app.canvas);
const world = new PIXI.Container();
app.stage.addChild(world);
const frameG = new PIXI.Graphics();
const terrainLayer = new PIXI.Container();
const detailLayer = new PIXI.Container();
const edgeLayer = new PIXI.Container();
const fallenPC = new PIXI.ParticleContainer({ dynamicProperties: { position: false, rotation: false, color: false } });
const blobPC = new PIXI.ParticleContainer({ dynamicProperties: { position: true, rotation: true, color: true, vertex: true } });
const unitG = new PIXI.Graphics();
const fxG = new PIXI.Graphics();
const dotsPC = new PIXI.ParticleContainer({ dynamicProperties: { position: true, rotation: true, color: true, vertex: true, uvs: true } });
const symG = new PIXI.Graphics();
const arrowG = new PIXI.Graphics();
const selG = new PIXI.Graphics();
const labels = new PIXI.Container();
world.addChild(frameG, terrainLayer, detailLayer, edgeLayer, fallenPC, unitG, fxG, dotsPC, symG, arrowG, selG);
app.stage.addChild(labels); // labels in screen space
world.addChildAt(blobPC, world.getChildIndex(unitG)); // the cells' blobs and shadows, under the front cues and the men
// effects: trampled ground and dust under the units, smoke and flashes over them
const fxBelow = new PIXI.Container(), fxAbove = new PIXI.Container();
world.addChildAt(fxBelow, world.getChildIndex(fallenPC));
world.addChildAt(fxAbove, world.getChildIndex(arrowG));
const ranksLayer = new PIXI.Container();
world.addChildAt(ranksLayer, world.getChildIndex(symG));
const ranks = createRanks(PIXI, ranksLayer);
let fx = null, scenWeather = null;
function fxUpdate(frame = snapshot) {
  if (fx && frame) fx.update(frame.R, meta.els.length, stride, frame.t, cam, !!opts.fx);
}

// ---------------- soldier textures: one atlas (a ParticleContainer draws from a single texture source),
// white shapes tinted per unit, drawn pointing "up" (north), PPM px per metre
const PPM = 16;
const TEX = {};
function buildTextures() {
  const defs = [];
  const add = (name, w, h, draw) => defs.push({ name, w: Math.ceil(w * PPM), h: Math.ceil(h * PPM), draw });
  const body = (g) => {
    g.fillStyle = '#ffffff'; g.strokeStyle = '#6e6e6e'; g.lineWidth = 0.07;
    g.beginPath(); g.ellipse(0, 0.04, 0.3, 0.17, 0, 0, Math.PI * 2); g.fill(); g.stroke();
    g.fillStyle = '#e8e8e8'; g.beginPath(); g.arc(0, 0.02, 0.11, 0, Math.PI * 2); g.fill(); g.stroke();
  };
  const man = (reach) => (g) => {
    if (reach > 0) { g.strokeStyle = '#3b3b3b'; g.lineWidth = 0.07; g.beginPath(); g.moveTo(0.2, 0.05); g.lineTo(0.2, -reach); g.stroke(); }
    body(g);
  };
  for (const [k, r] of [['man0', 0], ['man1', 0.9], ['man2', 1.8], ['man3', 2.6], ['man6', 5.5]]) add(k, 0.8, r * 2 + 0.8, man(r));
  add('horse', 1.0, 5.0, (g) => {
    g.fillStyle = '#ffffff'; g.strokeStyle = '#666'; g.lineWidth = 0.08;
    g.beginPath(); g.ellipse(0, 0.15, 0.32, 1.0, 0, 0, Math.PI * 2); g.fill(); g.stroke();
    g.beginPath(); g.ellipse(0, -0.95, 0.14, 0.32, 0, 0, Math.PI * 2); g.fill(); g.stroke();
    g.fillStyle = '#dcdcdc'; g.beginPath(); g.arc(0, 0.05, 0.2, 0, Math.PI * 2); g.fill(); g.stroke();
    g.strokeStyle = '#3b3b3b'; g.lineWidth = 0.08; g.beginPath(); g.moveTo(0.24, 0.1); g.lineTo(0.24, -2.4); g.stroke();
  });
  add('eleph', 3.2, 7.0, (g) => {
    g.fillStyle = '#ffffff'; g.strokeStyle = '#555'; g.lineWidth = 0.12;
    g.beginPath(); g.ellipse(0, 0.3, 1.2, 2.0, 0, 0, Math.PI * 2); g.fill(); g.stroke();
    g.beginPath(); g.ellipse(-1.0, -1.2, 0.5, 0.7, -0.4, 0, Math.PI * 2); g.ellipse(1.0, -1.2, 0.5, 0.7, 0.4, 0, Math.PI * 2); g.fill(); g.stroke();
    g.lineWidth = 0.3; g.strokeStyle = '#444'; g.beginPath(); g.moveTo(0, -1.6); g.quadraticCurveTo(0.1, -2.6, 0.4, -3.0); g.stroke();
  });
  add('gun', 2.2, 4.4, (g) => {
    g.fillStyle = '#ffffff'; g.strokeStyle = '#555'; g.lineWidth = 0.08;
    g.fillRect(-0.55, -0.2, 1.1, 1.5); g.strokeRect(-0.55, -0.2, 1.1, 1.5);
    g.fillStyle = '#3c3c3c'; g.fillRect(-0.95, 0.1, 0.32, 0.9); g.fillRect(0.63, 0.1, 0.32, 0.9);
    g.fillRect(-0.16, -1.9, 0.32, 2.0);
  });
  add('chariot', 2.8, 5.4, (g) => {
    g.fillStyle = '#ffffff'; g.strokeStyle = '#555'; g.lineWidth = 0.1;
    g.fillRect(-0.9, 0.4, 1.8, 1.2); g.strokeRect(-0.9, 0.4, 1.8, 1.2);
    g.fillStyle = '#3c3c3c'; g.fillRect(-1.25, 0.5, 0.3, 1.0); g.fillRect(0.95, 0.5, 0.3, 1.0);
    g.fillStyle = '#ffffff'; g.beginPath(); g.ellipse(-0.45, -1.3, 0.3, 1.0, 0, 0, Math.PI * 2); g.ellipse(0.45, -1.3, 0.3, 1.0, 0, 0, Math.PI * 2); g.fill(); g.stroke();
  });
  // (lattice) a man seen from above: shoulders, a darker head, a small shield or weapon hand toward the front
  add('fig', 0.7, 0.7, (g) => {
    g.fillStyle = '#ffffff'; g.strokeStyle = '#6a6a6a'; g.lineWidth = 0.05;
    g.beginPath(); g.ellipse(0, 0.03, 0.23, 0.15, 0, 0, Math.PI * 2); g.fill(); g.stroke();
    g.fillStyle = '#9a9a9a'; g.beginPath(); g.arc(0, 0.0, 0.085, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#d0d0d0'; g.beginPath(); g.ellipse(-0.1, -0.12, 0.09, 0.05, 0, 0, Math.PI * 2); g.fill();
  });
  add('fallen', 1.1, 1.1, (g) => {
    const gr = g.createRadialGradient(0, 0, 0, 0, 0, 0.55);
    gr.addColorStop(0, 'rgba(255,255,255,0.8)'); gr.addColorStop(0.6, 'rgba(255,255,255,0.55)'); gr.addColorStop(1, 'rgba(255,255,255,0)');
    g.fillStyle = gr; g.beginPath(); g.ellipse(0, 0, 0.55, 0.38, 0.6, 0, Math.PI * 2); g.fill();
  });
  const W = defs.reduce((a, d) => a + d.w + 4, 4), H = Math.max(...defs.map((d) => d.h)) + 8;
  const c = document.createElement('canvas'); c.width = W; c.height = H;
  const g = c.getContext('2d');
  let x = 4;
  for (const d of defs) { g.save(); g.translate(x + d.w / 2, 4 + d.h / 2); g.scale(PPM, PPM); d.draw(g); g.restore(); d.x = x; x += d.w + 4; }
  const src = new PIXI.CanvasSource({ resource: c, scaleMode: 'linear', autoGenerateMipmaps: true });
  for (const d of defs) TEX[d.name] = new PIXI.Texture({ source: src, frame: new PIXI.Rectangle(d.x, 4, d.w, d.h) });
}
buildTextures();
const figureRadius = Math.max(...Object.values(TEX).map(t => Math.hypot(t.width, t.height) / 2));
let latticeFig = false; // (lattice) foot drawn as figures from above, not as rank dashes
function texFor(kind, reach, ticks) {
  if (latticeFig && kind === 0 && !ticks) return TEX.fig;
  if (kind === 1) return TEX.horse;
  if (kind === 5) return TEX.eleph;
  if (kind === 4) return TEX.chariot;
  if (kind === 2 || kind === 6 || kind === 3) return TEX.gun;
  if (!ticks) return TEX.man0;
  if (reach >= 4) return TEX.man6;
  if (reach >= 2.2) return TEX.man3;
  if (reach >= 1.5) return TEX.man2;
  return TEX.man1;
}

// ---------------- state
let meta = null, mapSpec = null, terr = null, formClass = [], elCol = [], elSym = [], elShort = [], cmdShort = [], cmdUnits = [], cmdInk = [];
let sideCol = [], playing = false, speed = 60, clock = null, selected = -1;
let lastSummary = 0, eventsDiv = $('events'), scenarios = [];
let vel = []; // per element: [x, y, t, vx, vy]
const cam = { x: 0, y: 0, s: 0.2 };
let camStamp = 0, terrR0 = 1;
let meter = null, ui = null;
const frames = createRenderSchedule(PIXI, app, {
  detailLayer, applyCam, isPulsing: () => ui?.isPulsing(), stats: () => meter,
});
function applyCam() {
  frames.invalidate();
  world.position.set(app.screen.width / 2 - cam.x * cam.s, app.screen.height / 2 - cam.y * cam.s);
  world.scale.set(cam.s);
  camStamp = performance.now();
  updateScale();
}
function fit() {
  if (!meta) return;
  // fill the window: the panels float over the map, whose faded edge runs under them
  const top = 52;
  cam.s = Math.min(app.screen.width / meta.width, (app.screen.height - top) / meta.height) * 1.02;
  cam.x = meta.width / 2; cam.y = meta.height / 2 - top / 2 / cam.s;
  applyCam();
}

// ---------------- unit classification and colours
function symbolOf(e) {
  const w = (e.wpn || []).join(' ');
  if (e.kind === 'Artillery' || e.kind === 'Engine' || e.kind === 'Vehicle') return 'art';
  if (e.kind === 'Elephant') return 'eleph';
  if (e.kind === 'Chariot') return 'chariot';
  if (e.kind === 'Cavalry') return /bow/.test(w) ? 'ha' : 'cav';
  if (/bow/.test(w)) return 'archer';
  if (e.skirm) return 'skirm';
  return 'inf';
}
function shortName(s, max = 22) {
  if (!s) return '';
  let t = s;
  if (t.length > max) t = t.replace(/\s*\([^)]*\)/g, '');
  if (t.length > max) t = t.replace(/\s+[-—:].*$/, '');
  if (t.length > max) t = t.slice(0, max - 1).trimEnd() + '…';
  return t;
}
function assignColors() {
  const sides = meta.sides.map((s, i) => {
    const r = SIDE_RULES.find(([re]) => re.test(s.name));
    return { key: r ? r[1] : null, base: s.color ? parseInt(s.color.slice(1), 16) : [0x3d6fd6, 0xd64a3d, 0x3dbf6a, 0xd6b13d][i % 4] };
  });
  const keys = sides.map((s) => s.key);
  const clash = keys.some((k, i) => k && keys.indexOf(k) !== i);
  sideCol = sides.map((s, i) => makeColor(s.base, !clash && s.key ? PAL[s.key] : { name: meta.sides[i].name }));
  const root = (c) => { let j = c; while (meta.cmds[j].parent !== null && meta.cmds[j].parent !== undefined) j = meta.cmds[j].parent; return j; };
  const colCache = {};
  elCol = meta.els.map((e) => {
    const si = meta.cmds[e.cmd].side, sk = clash ? null : sides[si]?.key;
    let key = null;
    if (sk === 'russia' && /^austrian/.test(e.ut || '')) key = 'austria';
    if (sk === 'britain' && /Prussian|Blucher|Blücher/i.test(meta.cmds[root(e.cmd)].name)) key = 'prussia';
    if (!key) return sideCol[si] ?? makeColor(0x888888);
    return colCache[key] || (colCache[key] = makeColor(PAL[key].fill, PAL[key]));
  });
  elSym = meta.els.map(symbolOf);
  elShort = meta.els.map((e) => shortName(e.name, 20));
  cmdShort = meta.cmds.map((c) => shortName(c.name, 24));
  // units under each command (direct or not), to skip a label that would repeat its parent's; label ink per command
  cmdUnits = meta.cmds.map(() => 0);
  cmdInk = meta.cmds.map((c) => sideCol[c.side]?.ink ?? 0x222222);
  meta.els.forEach((e, i) => { let j = e.cmd; while (j !== null && j !== undefined) { cmdUnits[j]++; cmdInk[j] = elCol[i].ink; j = meta.cmds[j].parent; } });
}

// ---------------- terrain
let edgeTex = null;
function edgeFadeTexture() {
  if (edgeTex) return edgeTex;
  const c = document.createElement('canvas'); c.width = 4; c.height = 128;
  const g = c.getContext('2d'), gr = g.createLinearGradient(0, 0, 0, 128);
  gr.addColorStop(0, 'rgba(255,255,255,1)'); gr.addColorStop(0.35, 'rgba(255,255,255,0.55)'); gr.addColorStop(1, 'rgba(255,255,255,0)');
  g.fillStyle = gr; g.fillRect(0, 0, 4, 128);
  return (edgeTex = PIXI.Texture.from(c));
}
function destroyChildren(c) { for (const ch of c.removeChildren()) ch.destroy({ texture: true, textureSource: true }); }
function buildTerrain() {
  destroyChildren(terrainLayer); destroyChildren(detailLayer);
  const t0 = performance.now();
  terr = prepareTerrain(meta, elevation, mapSpec);
  // natural map style (default): organic feature edges, field patchwork, multi-directional hillshade
  if (opts.natural !== false) terr = prepareAtlas(terr, meta, elevation, mapSpec);
  terrR0 = Math.min(1.5, 4096 / Math.max(meta.width, meta.height));
  const cv = renderTerrain(terr, 0, 0, meta.width, meta.height, terrR0, { shade: opts.shade, contours: opts.contours, relief: 1 });
  const src = new PIXI.CanvasSource({ resource: cv, autoGenerateMipmaps: true, scaleMode: 'linear' });
  const sp = new PIXI.Sprite(new PIXI.Texture({ source: src }));
  sp.scale.set(1 / terrR0);
  terrainLayer.addChild(sp);
  frameG.clear();
  // the map's edge fades into the page instead of ending in a hard rectangle
  edgeLayer.removeChildren().forEach((c) => c.destroy());
  const fw = Math.min(meta.width, meta.height) * 0.06, bgc = 0x1a1c20;
  const fade = edgeFadeTexture();
  const strip = (x, y, w, h, rot) => { const sp = new PIXI.Sprite(fade); sp.tint = bgc; sp.anchor.set(0, 0); sp.position.set(x, y); sp.rotation = rot; sp.width = w; sp.height = h; edgeLayer.addChild(sp); };
  strip(0, 0, meta.width, fw, 0);                                   // top: opaque at the edge, clear inward
  strip(meta.width, meta.height, meta.width, fw, Math.PI);          // bottom
  strip(0, meta.height, meta.height, fw, -Math.PI / 2);             // left
  strip(meta.width, 0, meta.height, fw, Math.PI / 2);               // right
  console.log(`terrain ${cv.width}x${cv.height} in ${(performance.now() - t0).toFixed(0)} ms, contours every ${terr.iv} m`);
}
// when zoomed in past the base raster, re-render the area in view at screen resolution
function refreshDetail(force) {
  if (!terr || !meta) return;
  const want = cam.s * app.renderer.resolution;
  if (want <= terrR0 * 1.35) { if (detailLayer.children.length) destroyChildren(detailLayer); return; }
  if (!force && performance.now() - camStamp < 160) return;
  const region = detailRegion(cam, app.screen, meta, want, detailLayer.children[0]?._region, force);
  if (!region) return;
  const { x0, y0, x1, y1, R } = region;
  const cv = renderTerrain(terr, x0, y0, x1 - x0, y1 - y0, R, { shade: opts.shade, contours: opts.contours });
  const sp = new PIXI.Sprite(PIXI.Texture.from(cv));
  sp.position.set(x0, y0); sp.scale.set(1 / R); sp._region = region;
  destroyChildren(detailLayer);
  detailLayer.addChild(sp);
}

// ---------------- scenario loading
async function loadScenario(path) {
  const id = ++generation;
  client?.close();
  client = snapshot = inFlight = shown = null;
  jumping = false;
  setReady(false);
  setPlaying(false);
  selected = -1;
  meta = null;
  $('status').textContent = 'loading…';
  try {
    const response = await fetch(path);
    if (!response.ok) throw new Error(response.statusText);
    const src = await response.text();
    const { map, weather } = JSON.parse(src);
    let dem = new Uint8Array();
    if (map?.dem?.file) {
      const r = await fetch(new URL(map.dem.file, new URL(path, location.href)));
      if (r.ok) dem = new Uint8Array(await r.arrayBuffer());
    }
    if (generation !== id) return;
    const next = await connect(module, synchronous);
    if (generation !== id) { next.close(); return; }
    client = next;
    const first = await client.request({ load: { src, dem, seed: opts.seed >>> 0, budget: opts.dots ? opts.budget : 0 } });
    if (generation !== id) return;
    mapSpec = map;
    scenWeather = weather || null;
    snapshot = first;
    ({ meta, elevation, stride, cellStride, summary } = first);
  } catch (error) {
    if (generation === id) showError(error);
    return;
  }
  $('err').style.display = 'none';
  clearLabels(PIXI, app.renderer, labelPool);
  clock = new PlaybackClock(meta.dt);
  setReady(true);
  // formation class per formation id: 0 fighting line/block, 1 column (march, attack, limbered), 2 square, 3 loose
  formClass = (meta.formations || []).map((id) =>
    /^(march|limbered|column|mass_column|cav_column)$/.test(id) ? 1 : id === 'square' ? 2 : /^(skirmish|cav_loose|open_order)$/.test(id) ? 3 : 0);
  assignColors();
  vel = meta.els.map(() => [NaN, NaN, -1, 0, 0]);
  buildTerrain();
  if (fx) fx.destroy();
  fx = createFx(PIXI, { below: fxBelow, above: fxAbove }, meta, scenWeather, meta.els);
  eventsDiv.innerHTML = '';
  fallenPC.removeParticles(); fallenCount = 0;
  fit();
  const mpd = snapshot.menPerDot;
  $('status').textContent = `${meta.els.length} units` + (mpd ? ` · 1 figure = ${mpd} men` : '');
  buildLegend();
  pullEvents(snapshot.events);
  draw();
  updateSidePanel();
}

// ---------------- drawing
const dotPool = [];
const blobPool = [];
// a cell's soft blob (docs/design/lattice.md 2.10): a white rounded block blurred at its edge, BLOB_CORE px of solid
// core in a 64 px sprite
const blobTex = (() => {
  const c = document.createElement('canvas'); c.width = c.height = BLOB_SIZE;
  const inset = (BLOB_SIZE - BLOB_CORE) / 2;
  const g = c.getContext('2d'); g.filter = 'blur(5px)'; g.fillStyle = '#fff';
  g.beginPath(); g.roundRect(inset, inset, BLOB_CORE, BLOB_CORE, 10); g.fill();
  return PIXI.Texture.from(c);
})();
const unitBoxes = []; // screen-space boxes of the drawn blocks: labels keep off them
let fallenCount = 0;
const STATE_RING = { 1: 0xf0b429, 2: 0xf08a29, 3: 0xd8402c, 4: 0x3fae5a, 5: 0xb02a1e };

function trackVelocities(R, n, stride, t = snapshot.t) {
  for (let i = 0; i < n; i++) {
    const o = i * stride, v = vel[i];
    if (!(t > v[2])) continue;
    const dt = t - v[2];
    if (dt <= 240 && !isNaN(v[0])) {
      const vx = (R[o] - v[0]) / dt, vy = (R[o + 1] - v[1]) / dt, k = Math.min(1, dt / 40);
      v[3] += (vx - v[3]) * k; v[4] += (vy - v[4]) * k;
    } else { v[3] = 0; v[4] = 0; }
    v[0] = R[o]; v[1] = R[o + 1]; v[2] = t;
  }
}

// World-space viewport. Four extra screen pixels cover rank ticks, selection
// strokes and antialiasing. Larger sprites add their own rotation-safe radius.
function viewBounds(s, radius = 0) {
  const x = -world.position.x / s, y = -world.position.y / s, margin = 4 / s + radius;
  return { left: x - margin, top: y - margin, right: x + app.screen.width / s + margin, bottom: y + app.screen.height / s + margin };
}

function draw() {
  if (!snapshot) return;
  const start = meter && performance.now();
  frames.drawn();
  const figureStep = !wantFigures() ? 0 : cam.s >= Z_CLOSE ? 1 : rankStep(cam.s);
  shown = motion.sample(clock.previous, snapshot, clock.fraction(snapshot.t), stride, cellStride, figureStep);
  const { R, L } = shown;
  const n = meta.els.length, LS = cellStride, ln = L.length / LS;
  const cellRange = [];
  for (let c = 0; c < ln; c++) { const e = L[c * LS + 5] | 0; if (L[c * LS + 7] < 0.5) continue; if (!cellRange[e]) cellRange[e] = [c, c + 1]; else cellRange[e][1] = c + 1; }
  let nb = 0;
  trackVelocities(snapshot.R, n, stride);
  const s = cam.s, px = 1 / s;
  const close = opts.dots && s >= Z_CLOSE, overview = s < Z_MID;
  const sizeCell = cellGeometry(s), cell = {};
  const sizeBox = fallbackGeometry(s), box = {};
  const bounds = viewBounds(s);
  unitG.clear(); fxG.clear(); symG.clear(); arrowG.clear(); selG.clear();
  const cues = createUnitCues(unitG, symG, px, close);
  unitBoxes.length = 0;
  for (let i = 0; i < n; i++) {
    const o = i * stride;
    if (R[o + 11] < 0.5) continue; // not present
    const st = R[o + 6];
    if (st >= 6) continue; // surrendered / gone
    const x = R[o], y = R[o + 1], f = R[o + 2], w = R[o + 3], d = R[o + 4];
    const sf = Math.sin(f), cf = Math.cos(f);
    const fx = sf, fy = -cf, rx = cf, ry = sf; // forward and right vectors
    const P = (u, v) => [x + rx * u + fx * v, y + ry * u + fy * v];
    const C = elCol[i];
    const fc = formClass[R[o + 15] | 0] ?? 0; // 0 line/block, 1 column, 2 square, 3 loose
    const { widthPx: Wpx, depthPx: Dpx, boundsWidth, boundsDepth } = sizeBox(w, d, box);
    const hw = (Wpx / 2) * px, hd = (Dpx / 2) * px;
    const routing = st === 3 || st === 5;
    {
      const ex = (Math.abs(cf) * boundsWidth + Math.abs(sf) * boundsDepth) / 2;
      const ey = (Math.abs(sf) * boundsWidth + Math.abs(cf) * boundsDepth) / 2;
      const sx = world.position.x + x * s, sy = world.position.y + y * s;
      unitBoxes.push([sx - ex, sy - ey, sx + ex, sy + ey]);
    }
    // the body is its cells (docs/design/lattice.md 2.10): a soft blob per cell far off, a faint
    // shadow under the men close in; a thin dark cue along the front row's front edge; no box
    const cr = cellRange[i];
    let fill = C.fill;
    if (routing) fill = mix(grey(C.fill), C.fill, 0.35);
    else if (st === 1 || st === 2) fill = mix(C.fill, 0xf0b429, 0.25);
    const ba = close ? 0.08 : (fc === 3 ? 0.3 : routing ? 0.4 : 0.62) * (s < Z_MID ? 1.3 : 1);
    const btint = bgr(close ? mix(fill, 0x2a2620, 0.6) : mix(fill, 0x2a2620, 0.12));
    if (cr) {
      for (let c = cr[0]; c < cr[1]; c++) {
        const q = c * LS, cx = L[q], cy = L[q + 1], cf = L[q + 2], cw = L[q + 3], cd = L[q + 4];
        // Cells can extend beyond the parent formation. Cull them individually,
        // including the blurred part of the texture at every rotation.
        const { scaleX, scaleY, radius, front } = sizeCell(cw, cd, cell);
        if (cx < bounds.left - radius || cx > bounds.right + radius || cy < bounds.top - radius || cy > bounds.bottom + radius) continue;
        const b = blobPool[nb] || (blobPool[nb] = new PIXI.Particle({ texture: blobTex, anchorX: 0.5, anchorY: 0.5 }));
        nb++;
        b.x = cx; b.y = cy; b.rotation = cf;
        b.scaleX = scaleX; b.scaleY = scaleY;
        b.tint = btint; b.alpha = ba;
        if (!routing && fc !== 3 && (L[q + 6] & 255) === 0) {
          // front cue: the front row's front edge
          const sf = Math.sin(cf), cf2 = Math.cos(cf), hw2 = cw / 2;
          const fx2 = cx + sf * front, fy2 = cy - cf2 * front;
          cues.front(C.edge, fx2 - cf2 * hw2, fy2 - sf * hw2, fx2 + cf2 * hw2, fy2 + sf * hw2);
        }
        if (i === selected) {
          const sf = Math.sin(cf), cf2 = Math.cos(cf), hw2 = cw / 2, hd2 = cd / 2;
          const Q = (u, v) => [cx + cf2 * u + sf * v, cy + sf * u - cf2 * v];
          selG.poly([...Q(-hw2, hd2), ...Q(hw2, hd2), ...Q(hw2, -hd2), ...Q(-hw2, -hd2)]).stroke({ width: 2 * px, color: 0xffd34d, alpha: 1 });
        }
      }
    }
    // a small standard at the body's centre: its army's colour on a dark pole
    if (s >= 0.12 && fc !== 3 && !routing &&
        x >= bounds.left - 8 * px && x <= bounds.right + 8 * px && y >= bounds.top - 8 * px && y <= bounds.bottom + 8 * px) {
      cues.standard(C, x, y, sf, cf);
    }
    // The same firing cue applies to lattice cells and fallback boxes.
    const tgt = fireTarget(R, o, stride);
    if (opts.fire && tgt >= 0 && s > 0.08) {
      const t = tgt * stride, dx = R[t] - x, dy = R[t + 1] - y, Lt = Math.hypot(dx, dy) || 1, ux = dx / Lt, uy = dy / Lt;
      const len = Math.min(Lt * 0.45, 30 * px), bw = Math.min(hw * 0.5, 4 * px);
      const bx = x + fx * hd, by = y + fy * hd;
      fxG.poly([bx - uy * bw, by + ux * bw, bx + ux * len, by + uy * len, bx + uy * bw, by - ux * bw]).fill({ color: 0xffc95e, alpha: 0.6 });
    }
    if (cr) continue;
    // The fallback box and symbol draw directly into both cue layers.
    cues.flush();
    // (without a lattice: the box, its front edge bent by the engine's per-segment deformation)
    if (!cellRange[i]) {
    // outline with the front edge bent by the engine's per-segment deformation
    const sg = (k, cap) => { const v = R[o + 17 + k]; return v > 0 ? Math.min(v, cap) : 0; };
    const front = [P(-hw, hd - sg(0, hd))];
    for (let k = 0; k < 8; k++) front.push(P(-hw + ((k + 0.5) * 2 * hw) / 8, hd - sg(k, 2 * hd)));
    front.push(P(hw, hd - sg(7, hd)));
    const poly = front.flat().concat(P(hw, -hd), P(-hw, -hd));
    let fill = C.fill, alpha = 1;
    if (routing) { fill = mix(grey(C.fill), C.fill, 0.35); alpha = 0.6; }
    if (close) alpha = 0; // the figures are the body: outline and front edge only
    else if (fc === 3) alpha *= 0.55;
    else if (fc === 2) alpha *= 0.35;
    if (alpha > 0) unitG.poly(poly).fill({ color: fill, alpha });
    if (!close) {
      // darker leading edge (facing)
      const th = Math.min(Math.max(1.4 * px, hd * 0.55), hd);
      const strip = front.flat();
      for (let k = front.length - 1; k >= 0; k--) { const [qx, qy] = front[k]; strip.push(qx - fx * th, qy - fy * th); }
      unitG.poly(strip).fill({ color: C.edge, alpha: routing ? 0.5 : 0.95 });
      if (routing) {
        // hatched: diagonal light strokes across the body
        const step = 3.5 * px;
        unitG.beginPath();
        for (let k = -hw - hd; k < hw + hd; k += step) {
          const t0 = Math.max(-hd, -hw - k), t1 = Math.min(hd, hw - k);
          if (t1 <= t0) continue;
          const [ax, ay] = P(k + t0, t0), [bx, by] = P(k + t1, t1);
          unitG.moveTo(ax, ay).lineTo(bx, by);
        }
        unitG.stroke({ width: 0.9 * px, color: 0xffffff, alpha: 0.6 });
      }
      // outline: dark ink normally; the state colour when shaken, routing or rallying
      const ring = STATE_RING[st];
      if (fc === 3) {
        const corners = [P(-hw, hd), P(hw, hd), P(hw, -hd), P(-hw, -hd)];
        unitG.beginPath();
        for (let k = 0; k < 4; k++) {
          const [ax, ay] = corners[k], [bx, by] = corners[(k + 1) % 4], L = Math.hypot(bx - ax, by - ay), dash = 3 * px, nd = Math.max(1, Math.floor(L / (2 * dash)));
          for (let q = 0; q < nd; q++) { const t0 = (2 * q * dash) / L, t1 = Math.min(1, t0 + dash / L); unitG.moveTo(ax + (bx - ax) * t0, ay + (by - ay) * t0).lineTo(ax + (bx - ax) * t1, ay + (by - ay) * t1); }
        }
        unitG.stroke({ width: (ring ? 1.6 : 1.1) * px, color: ring ?? C.edge, alpha: 0.95 });
      } else {
        unitG.poly(poly).stroke({ width: (fc === 2 ? 2.4 : ring ? 1.6 : 0.8) * px, color: ring ?? (fc === 2 ? C.fill : C.edge), alpha: 0.95 });
        if (fc === 2 && !ring) unitG.poly(poly).stroke({ width: 0.7 * px, color: C.edge, alpha: 0.9 });
      }
      // type symbol, NATO / atlas style, when the block is big enough to carry one
      if (Dpx >= 6 && Wpx >= 9) drawSymbol(symG, elSym[i], P, Wpx, Dpx, px, fc === 2 || fc === 3 ? C.edge : C.sym);
    } else {
      // a loose screen (velites, skirmishers) spreads over a wide area: a faint outline, no front line
      unitG.poly(poly).stroke({ width: 1 * px, color: STATE_RING[st] ?? C.edge, alpha: fc === 3 ? 0.25 : 0.7 });
      const fl = fc === 3 ? [] : front.flat();
      if (fl.length) {
        unitG.beginPath().moveTo(fl[0], fl[1]); for (let k = 2; k < fl.length; k += 2) unitG.lineTo(fl[k], fl[k + 1]);
        unitG.stroke({ width: 2.2 * px, color: C.edge, alpha: 0.9 });
      }
    }
    if (i === selected) selG.poly(poly).stroke({ width: 3 * px, color: 0xffd34d, alpha: 1 });
    }
  }
  cues.flush();
  updateParticles(blobPC, blobPool, nb, true);
  if (opts.arrows && !close) drawArrows(R, n, stride, s);
  drawLabels(R, n, stride, s, close, overview);
  drawDots(close);
  fxUpdate(shown);
  // mid zoom: blocks carry a thinned sample of their soldiers as ranks of light ticks
  if (wantFigures() && !close && shown.D) {
    ranks.update(true, shown.D, shown.E, shown.E.length, (i) => elCol[i], s, bounds);
  } else ranks.update(false);
  if (meter) meter.prepared(performance.now() - start);
}

// symbols live in the unit's own frame: u across the front, v toward the front
function drawSymbol(g, sym, P, Wpx, Dpx, px, col) {
  const sh = Math.min(Dpx * 0.3, 7) * px, sw = Math.min(Wpx * 0.4, sh * 1.6);
  const lw = Math.max(0.9, Math.min(1.6, Dpx * 0.12)) * px;
  const v0 = -Math.min(Dpx * 0.12, 3) * px; // a little behind the dark front edge
  const line = (a, b) => { const p = P(a[0], v0 + a[1]), q = P(b[0], v0 + b[1]); g.moveTo(p[0], p[1]).lineTo(q[0], q[1]); };
  const at = (u, v) => P(u, v0 + v);
  switch (sym) {
    case 'inf': line([-sw, -sh], [sw, sh]); line([-sw, sh], [sw, -sh]); g.stroke({ width: lw, color: col, alpha: 0.95 }); break;
    case 'cav': line([-sw, -sh], [sw, sh]); g.stroke({ width: lw * 1.2, color: col, alpha: 0.95 }); break;
    case 'ha': line([-sw, -sh], [sw, sh]); g.stroke({ width: lw * 1.2, color: col, alpha: 0.95 }); bow(g, at, sh * 0.9, col, lw * 0.8); break;
    case 'art': { const c = at(0, 0); g.circle(c[0], c[1], Math.max(sh * 0.55, 1.4 * px)).fill({ color: col, alpha: 0.95 }); break; }
    case 'skirm': for (const u of [-0.65, 0, 0.65]) { const c = at(u * sw, 0); g.circle(c[0], c[1], Math.max(sh * 0.22, 0.8 * px)); } g.fill({ color: col, alpha: 0.95 }); break;
    case 'archer': bow(g, at, sh * 1.05, col, lw); break;
    case 'eleph': {
      const c = at(0, -sh * 0.15); g.circle(c[0], c[1], sh * 0.62).stroke({ width: lw, color: col, alpha: 0.95 });
      const a = at(0, sh * 0.47), b = at(sh * 0.05, sh * 1.0), e = at(sh * 0.5, sh * 1.0);
      g.moveTo(a[0], a[1]).quadraticCurveTo(b[0], b[1], e[0], e[1]).stroke({ width: lw, color: col, alpha: 0.95 }); break;
    }
    case 'chariot': {
      const c = at(0, 0), r = sh * 0.8; g.circle(c[0], c[1], r).stroke({ width: lw, color: col, alpha: 0.95 });
      line([-r, 0], [r, 0]); line([0, -r], [0, r]); g.stroke({ width: lw * 0.7, color: col, alpha: 0.95 }); break;
    }
  }
}
function bow(g, at, r, col, lw) {
  // a bow drawn toward the front: an arc and its string
  const pts = [];
  for (let k = 0; k <= 10; k++) { const a = -Math.PI / 2 + (k / 10) * Math.PI; pts.push(at(Math.sin(a) * r, Math.cos(a) * r * 0.8 - r * 0.3)); }
  g.moveTo(pts[0][0], pts[0][1]); for (const p of pts.slice(1)) g.lineTo(p[0], p[1]);
  g.moveTo(pts[0][0], pts[0][1]).lineTo(pts[10][0], pts[10][1]);
  g.stroke({ width: lw, color: col, alpha: 0.95 });
}

// command-level movement and attack arrows (atlas style)
function drawArrows(R, n, stride, s) {
  const px = 1 / s;
  const groups = new Map();
  for (let i = 0; i < n; i++) {
    const o = i * stride;
    if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
    const st = R[o + 6];
    if (st === 3 || st === 5) continue;
    let c = meta.els[i].cmd; // group at division level or above
    while (meta.cmds[c].depth > 2 && meta.cmds[c].parent !== null) c = meta.cmds[c].parent;
    let gp = groups.get(c);
    if (!gp) groups.set(c, (gp = { m: 0, x: 0, y: 0, vx: 0, vy: 0, mv: 0, atk: 0, tx: 0, ty: 0, col: elCol[i] }));
    const m = Math.max(1, R[o + 16]), v = vel[i], sp = Math.hypot(v[3], v[4]);
    gp.m += m; gp.x += R[o] * m; gp.y += R[o + 1] * m;
    if (sp > 0.35) { gp.mv += m; gp.vx += v[3] * m; gp.vy += v[4] * m; }
    const act = R[o + 12], tgt = R[o + 25];
    if ((act === ACT.Charging || act === ACT.Pursuing) && tgt >= 0) { gp.atk += m; gp.tx += R[tgt * stride] * m; gp.ty += R[tgt * stride + 1] * m; }
  }
  for (const [, gp] of groups) {
    const cx = gp.x / gp.m, cy = gp.y / gp.m;
    if (gp.atk > gp.m * 0.25) {
      const tx = gp.tx / gp.atk, ty = gp.ty / gp.atk, L = Math.hypot(tx - cx, ty - cy);
      if (L * s > 22) arrow(arrowG, cx, cy, tx, ty, L - Math.min(L * 0.2, 10 * px), 4.5 * px, mix(gp.col.fill, 0xffffff, 0.1), gp.col.edge, 0.85, px);
      continue;
    }
    if (gp.mv > gp.m * 0.5) {
      const vx = gp.vx / gp.mv, vy = gp.vy / gp.mv, sp = Math.hypot(vx, vy);
      if (sp < 0.4) continue;
      const len = Math.max(24, Math.min(54, sp * 300 * s)) * px;
      arrow(arrowG, cx, cy, cx + (vx / sp) * len, cy + (vy / sp) * len, len, 3.2 * px, gp.col.light, gp.col.edge, 0.75, px);
    }
  }
}
function arrow(g, x0, y0, x1, y1, len, hwid, fill, edge, alpha, px) {
  const L = Math.hypot(x1 - x0, y1 - y0) || 1, ux = (x1 - x0) / L, uy = (y1 - y0) / L, nx = -uy, ny = ux;
  const head = Math.min(len * 0.45, hwid * 3.4), ex = x0 + ux * len, ey = y0 + uy * len, bx = ex - ux * head, by = ey - uy * head;
  const pts = [x0 + nx * hwid * 0.3, y0 + ny * hwid * 0.3, bx + nx * hwid, by + ny * hwid, bx + nx * hwid * 2.1, by + ny * hwid * 2.1, ex, ey,
    bx - nx * hwid * 2.1, by - ny * hwid * 2.1, bx - nx * hwid, by - ny * hwid, x0 - nx * hwid * 0.3, y0 - ny * hwid * 0.3];
  g.poly(pts).fill({ color: fill, alpha }).stroke({ width: 1.1 * px, color: edge, alpha: Math.min(1, alpha + 0.1) });
}

// ---------------- labels: decluttered, screen space
const labelPool = new Map();
function labelText(key, str, style) {
  let t = labelPool.get(key);
  if (!t) { t = new PIXI.Text({ text: str, style, resolution: Math.max(2, app.renderer.resolution) }); t.anchor.set(0.5, 0.5); labels.addChild(t); labelPool.set(key, t); }
  else if (t.text !== str) { t.text = str; t.style = style; }
  return t;
}
const HALO = { color: 0xf7f2e4, width: 3.5, join: 'round' };
const LS = {
  corps: (ink) => ({ fontFamily: 'Georgia, "Times New Roman", serif', fontSize: 11.5, fontWeight: '700', letterSpacing: 1.4, fill: ink, stroke: HALO }),
  div: (ink) => ({ fontFamily: 'Georgia, "Times New Roman", serif', fontSize: 11, fontStyle: 'italic', fontWeight: '600', fill: ink, stroke: HALO }),
  unit: (ink) => ({ fontFamily: 'system-ui, -apple-system, "Segoe UI", sans-serif', fontSize: 10.5, fontWeight: '600', fill: ink, stroke: { ...HALO, width: 3 } }),
};
function drawLabels(R, n, stride, s, close, overview) {
  const used = new Set();
  if (opts.labels) {
    const placed = [];
    const W = app.screen.width, H = app.screen.height;
    for (const id of ['side', 'top', 'evbox', 'scalebar']) { const el = $(id); if (el && el.offsetParent) { const r = el.getBoundingClientRect(); placed.push([r.left, r.top, r.right, r.bottom]); } }
    const hit = (b, q) => b[0] < q[2] && b[2] > q[0] && b[1] < q[3] && b[3] > q[1];
    const free = (b) => b[0] > 2 && b[1] > 2 && b[2] < W - 2 && b[3] < H - 2 && !placed.some((q) => hit(b, q)) && !unitBoxes.some((q) => hit(b, q));
    const toS = (x, y) => [world.position.x + x * s, world.position.y + y * s];
    const tryPlace = (key, str, style, cands) => {
      const t = labelText(key, str, style);
      const hw = t.width / 2 + 3, hh = t.height / 2;
      for (const [sx, sy] of cands) {
        const b = [sx - hw, sy - hh, sx + hw, sy + hh];
        if (free(b)) { placed.push(b); t.position.set(Math.round(sx), Math.round(sy)); t.visible = true; used.add(key); return true; }
      }
      return false;
    };
    if (!close) {
      // command labels: aggregate the units of each command; higher commands first, then lower where there is room
      const agg = new Map();
      for (let i = 0; i < n; i++) {
        const o = i * stride;
        if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
        const m = Math.max(1, R[o + 16]);
        for (let c = meta.els[i].cmd; c !== null && c !== undefined; c = meta.cmds[c].parent) {
          let a = agg.get(c);
          if (!a) agg.set(c, (a = { m: 0, x: 0, y: 0, x0: 1e9, y0: 1e9, x1: -1e9, y1: -1e9, k: 0 }));
          a.m += m; a.x += R[o] * m; a.y += R[o + 1] * m; a.k++;
          a.x0 = Math.min(a.x0, R[o]); a.y0 = Math.min(a.y0, R[o + 1]); a.x1 = Math.max(a.x1, R[o]); a.y1 = Math.max(a.y1, R[o + 1]);
        }
      }
      const want = s < 0.16 ? 1 : s < 0.3 ? 2 : 3; // deepest echelon labelled at this zoom
      const cands = [...agg.entries()].filter(([c]) => {
        const cm = meta.cmds[c];
        if (cm.depth === 0 || cm.depth > want) return false;
        const par = cm.parent;
        if (par === null || par === undefined || meta.cmds[par].depth === 0) return true;
        // skip a command whose label would repeat its parent's: same units, or the same name ('Main battle' under
        // 'Main battle', 'Vanguard (Constable's battle)' under 'Vanguard')
        const a = cmdShort[c].toLowerCase().replace(/[^a-z0-9 ]/g, ''), b = cmdShort[par].toLowerCase().replace(/[^a-z0-9 ]/g, '');
        return cmdUnits[par] !== cmdUnits[c] && !a.startsWith(b) && !b.startsWith(a);
      }).sort((p, q) => (meta.cmds[p[0]].depth - meta.cmds[q[0]].depth) || q[1].m - p[1].m);
      for (const [c, a] of cands) {
        const cm = meta.cmds[c], big = cm.depth === 1 && want > 1 ? false : cm.depth === 1 || cm.depth < want;
        const str = big ? cmdShort[c].toUpperCase() : cmdShort[c];
        if (!overview && big) continue;
        const [cx, cy] = toS(a.x / a.m, a.y / a.m), [, ty] = toS(0, a.y0), [, by] = toS(0, a.y1);
        const [lx] = toS(a.x0, 0), [rx] = toS(a.x1, 0);
        tryPlace('c' + c + (big ? 'B' : 'd'), str, big ? LS.corps(cmdInk[c]) : LS.div(cmdInk[c]), [[cx, ty - 12], [cx, by + 12], [cx, cy], [cx, ty - 26], [cx, by + 26], [lx - 10 - str.length * 3.3, cy], [rx + 10 + str.length * 3.3, cy], [cx, ty - 40], [cx, by + 40]]);
      }
    }
    if (!overview) {
      // unit labels, biggest bodies first, behind the block (its rear), else beside it
      const order = [];
      for (let i = 0; i < n; i++) { const o = i * stride; if (R[o + 11] >= 0.5 && R[o + 6] < 6) order.push(i); }
      order.sort((a, b) => R[b * stride + 16] - R[a * stride + 16]);
      for (const i of order) {
        const o = i * stride;
        const [sx, sy] = toS(R[o], R[o + 1]);
        if (sx < -40 || sy < -40 || sx > W + 40 || sy > H + 40) continue;
        const f = R[o + 2], bx = -Math.sin(f), by = Math.cos(f);
        const ext = Math.max(R[o + 4] * s, 6) / 2 + 9, side = Math.max(R[o + 4], R[o + 3]) * s / 2 + 8;
        tryPlace('u' + i, elShort[i], LS.unit(elCol[i].ink), [[sx + bx * ext, sy + by * ext], [sx, sy + side], [sx, sy - side], [sx - bx * ext, sy - by * ext], [sx + bx * (ext + 12), sy + by * (ext + 12)]]);
      }
    }
  }
  for (const [k, t] of labelPool) if (!used.has(k)) t.visible = false;
}

// ---------------- soldiers (close zoom)
function drawDots(on) {
  if (!on || !shown.D) { dotsPC.visible = false; fallenPC.visible = false; return; }
  const latticeOn = snapshot.L.length > 0;
  const { D, E } = shown, dn = E.length;
  const R = latticeOn ? null : shown.R;
  // figures never shrink below ~2 px wide, so a body reads as ranks of coloured figures; weapons only once there is room
  // and are squashed front-to-back so the ranks stay apart and read as lines
  latticeFig = latticeOn;
  // (lattice) figures keep their shape (no front-to-back squash) and never grow past about a man and a half
  const fsc = Math.min(Math.max(1.0, 1.3 / (0.6 * cam.s)), 1.8) / PPM;
  const grow = Math.max(1, 2.2 / (0.6 * cam.s)), sc = grow / PPM, scy = Math.max(1, grow * 0.55) / PPM, ticks = opts.ticks && grow < 1.35;
  const bounds = viewBounds(cam.s, figureRadius * Math.max(sc, fsc));
  let visible = 0;
  for (let k = 0; k < dn; k++) {
    const o = k * 6, x = D[o], y = D[o + 1];
    if (x < bounds.left || x > bounds.right || y < bounds.top || y > bounds.bottom) continue;
    const p = dotPool[visible] || (dotPool[visible] = new PIXI.Particle({ texture: TEX.man0, anchorX: 0.5, anchorY: 0.5 }));
    visible++;
    const flags = D[o + 4] | 0;
    const st = flags & 15, kind = (flags >> 4) & 15, melee = (flags >> 8) & 1;
    const foot = latticeOn && kind === 0;
    p.scaleX = foot ? fsc : sc; p.scaleY = foot ? fsc : scy;
    p.x = x; p.y = y; p.rotation = D[o + 2];
    const tex = texFor(kind, D[o + 5], ticks);
    if (p.texture !== tex) p.texture = tex;
    const e = E[k] | 0, C = elCol[e] ?? sideCol[D[o + 3]];
    p.tint = (C ? C.figures : defaultTints)[st + 16 * melee];
    // figures well outside their formed body (stragglers, men milling) are drawn faint
    const eo = e * stride;
    let a = 1;
    if (R && eo < R.length && st !== 3 && st !== 5) {
      const dx = x - R[eo], dy = y - R[eo + 1], f = R[eo + 2];
      const u = Math.abs(dx * Math.cos(f) + dy * Math.sin(f)) - R[eo + 3] / 2, v = Math.abs(dx * Math.sin(f) - dy * Math.cos(f)) - R[eo + 4] / 2;
      const out = Math.max(u, v);
      if (out > 3) a = Math.max(0.3, 1 - (out - 3) / 12);
    }
    p.alpha = a;
  }
  dotsPC.visible = true;
  updateParticles(dotsPC, dotPool, visible);
  fallenPC.visible = !!opts.fallen;
}

// Consume a delta once on arrival. At high speed another worker request may
// be sent before Pixi has drawn this frame and it needs the updated count.
function addFallen(F) {
  for (let k = 0; k < F.length / 3; k++) {
    const C = sideCol[F[k * 3 + 2]];
    const sc = (0.8 + 0.5 * (((fallenCount + k) * 0.618) % 1)) / PPM;
    fallenPC.addParticle(new PIXI.Particle({ texture: TEX.fallen, x: F[k * 3], y: F[k * 3 + 1], anchorX: 0.5, anchorY: 0.5, scaleX: sc, scaleY: sc, rotation: (fallenCount + k) * 2.4, tint: bgr(mix(C ? C.fill : 0x888888, 0x4a3426, 0.55)), alpha: 0.55 }));
  }
  fallenCount += F.length / 3;
}

// ---------------- scale bar
function updateScale() {
  const el = $('scalebar'); if (!el) return;
  const target = 140 / cam.s, p = Math.pow(10, Math.floor(Math.log10(target)));
  const m = [1, 2, 5, 10].map((k) => k * p).filter((v) => v <= target).pop() || p;
  const fmt = (v) => (v >= 1000 ? `${+(v / 1000).toFixed(2)} km` : `${+v.toFixed(1)} m`);
  el.querySelector('.bar').style.width = (m * cam.s).toFixed(0) + 'px';
  el.querySelector('.lab').textContent = fmt(m);
  el.querySelector('.half').textContent = fmt(m / 2);
}

// ---------------- UI
function updateSidePanel() {
  const r = summary;
  $('clock').textContent = r.clock;
  const fmt = (v) => Math.round(v).toLocaleString('en-GB');
  const escape = s => s.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;');
  const sides = r.summary.sides.map((sd, i) => {
    const C = sideCol[i] || makeColor(0x888888);
    const lost = sd.losses / Math.max(1, sd.men0);
    // Dispersed troops leave the ranks without counting as casualties.
    // Flex by headcount so independently rounded percentages cannot leave gaps.
    const remaining = sd.men0 - sd.killed - sd.wounded - sd.captured - sd.dispersed;
    const segment = (n, color) => `<i style="flex:${Math.max(0, n)};background:${color}"></i>`;
    const surrendered = Math.round(sd.surrendered ?? 0);
    return `<div class="sidecard"><div class="sh"><span class="sw" style="background:${css(C.fill)};border-color:${css(C.edge)}"></span><b>${escape(sd.name)}</b>${sd.broken_t != null ? '<span class="broken">BROKEN</span>' : ''}</div>
      <div class="sbar">${segment(remaining, css(C.fill))}${segment(sd.killed, '#8e2a1f')}${segment(sd.wounded, '#d0835a')}${segment(sd.captured, '#8c8c8c')}${segment(sd.dispersed, '#c9c1ae')}</div>
      <div class="stats"><span>Engaged</span><b>${fmt(sd.men0)}</b><span>Losses</span><b>${(lost * 100).toFixed(1)}%</b>
      <span><i class="k" style="background:#8e2a1f"></i>Killed</span><b>${fmt(sd.killed)}</b><span><i class="k" style="background:#d0835a"></i>Wounded</span><b>${fmt(sd.wounded)}</b>
      <span><i class="k" style="background:#8c8c8c"></i>Captured</span><b>${fmt(sd.captured)}</b><span><i class="k" style="background:#c9c1ae"></i>Dispersed</span><b>${fmt(sd.dispersed)}</b>
      ${surrendered > 0 ? `<span class="capture-note">Of those captured, <b>${fmt(surrendered)}</b> surrendered</span>` : ''}</div></div>`;
  }).join('');
  const winner = r.summary.winner;
  const name = r.summary.sides.find(side => side.id === winner)?.name ?? winner;
  $('sides').innerHTML = sides + (winner ? `<div class="victory">Winner · ${escape(name)} <span class="note">(unscored)</span></div>` : '');
  if (r.checks && r.checks.length) {
    const npass = r.checks.filter((c) => c.pass).length;
    const open = $('checks').querySelector('details')?.open ? ' open' : '';
    const scored = Number.isFinite(r.fidelity);
    const outcomes = scored && r.outcome_checks?.length ? r.checks.filter(c => r.outcome_checks.includes(c.id)) : [];
    const capped = scored && r.outcome_ceiling < r.weighted_fidelity;
    const raw = `${npass} / ${r.checks.length} passing`;
    let heading = scored ? `Battle fidelity <span class="pill">${r.fidelity.toFixed(1)}% ${capped ? 'capped' : 'weighted'}</span>`
      : `Historical checks <span class="pill">Raw ${raw}</span>`;
    if (capped) {
      // Compare credit, since the same outcome can be worth different numbers of points.
      const lowest = Math.min(...outcomes.map(c => c.closeness));
      const limits = outcomes.filter(c => c.closeness === lowest)
        .map(c => `<b title="${escape(c.measured)}">${escape(c.id)}</b>`).join(', ');
      heading += `<span class="note" style="display:block;overflow-wrap:anywhere">${r.weighted_fidelity.toFixed(1)}% weighted. The ${r.outcome_ceiling.toFixed(1)}% outcome cap came from ${limits}.</span>`;
    }
    const note = scored ? `Raw count includes all checks, with ${raw}. Checks can earn partial credit. A dash marks an unscored check.`
      : 'Passes are provisional until the battle ends.';
    const rule = outcomes.length ? '<p class="note">Points add up to the weighted score. The lowest outcome credit sets the ceiling for final fidelity.</p>' : '';
    const header = `<thead><tr><th>Grade</th><th colspan="2">Check</th>${scored ? '<th>Earned / max</th>' : ''}</tr></thead>`;
    const rows = r.checks.map(c => {
      const points = scored ? `<td class="points">${c.weight_points > 0 ? `${c.points_earned.toFixed(2)} / ${c.weight_points.toFixed(2)}` : '—'}</td>` : '';
      const outcome = outcomes.includes(c) ? `<br><span class="note">Outcome · ${(100 * c.closeness).toFixed(1)}% credit<br>${escape(c.measured)}</span>` : '';
      return `<tr><td class="g">${escape(c.grade)}</td><td style="color:${c.pass ? '#7cc47f' : '#e5776a'}">${c.pass ? '✔' : '✘'}</td><td title="${escape(c.desc)}">${escape(c.id)}${outcome}</td>${points}</tr>`;
    }).join('');
    $('checks').innerHTML = `<details${open}><summary>${heading}</summary>${rule}<p class="note">${note} Grades A, B and C give checks relative weights of 3, 2 and 1 within each aspect.</p><table>${header}<tbody>${rows}</tbody></table></details>`;
  }
  if (selected >= 0 && snapshot.inspect?.index === selected) {
    const e = snapshot.inspect.data;
    const C = elCol[selected];
    if (e.surrendered > 0) {
      // A terminal state has no live order or target. Keep earlier losses
      // visible alongside the survivors who have just left the ranks.
      $('inspect').innerHTML = `<div class="sidecard sel"><div class="sh"><span class="sw" style="background:${css(C.fill)};border-color:${css(C.edge)}"></span><b>${e.name}</b></div>
        <div class="mut">${e.type} · ${e.cmd}</div>
        <div class="stats"><span>State</span><b>Surrendered</b><span>Original strength</span><b>${fmt(e.men0)}</b>
        <span>Killed</span><b>${fmt(e.killed)}</b><span>Wounded</span><b>${fmt(e.wounded)}</b>
        <span>Captured</span><b>${fmt(e.captured)}</b><span>Of whom surrendered</span><b>${fmt(e.surrendered)}</b></div></div>`;
      return;
    }
    const pct = (v, col = 'var(--acc)') => `<div class="bar"><i style="width:${Math.max(0, Math.min(100, v * 100)).toFixed(0)}%;background:${col}"></i></div>`;
    $('inspect').innerHTML = `<div class="sidecard sel"><div class="sh"><span class="sw" style="background:${css(C.fill)};border-color:${css(C.edge)}"></span><b>${e.name}</b></div><div class="mut">${e.type} · ${e.cmd}${e.leader ? ' — ' + e.leader : ''}</div>
     <div class="stats"><span>Men</span><b>${fmt(e.men)} / ${fmt(e.men0)}</b><span>State</span><b>${e.state}</b><span>Action</span><b>${e.act}</b><span>Order</span><b>${e.mode}</b><span>Formation</span><b>${e.formation}</b><span>Target</span><b>${e.target || '–'}</b></div>
     <div class="stats"><span>Fired last tick</span><b>${firedLastTickLabel(snapshot.R, selected * stride, stride)}</b></div>
     <div class="meters"><span>Morale</span>${pct(e.morale)}<span>Cohesion</span>${pct(e.cohesion)}<span>Fatigue</span>${pct(e.fatigue, '#c98b52')}<span>Suppression</span>${pct(Math.min(1, e.suppression), '#c96052')}</div>
     <div class="note">quality ${e.quality.toFixed(2)} · experience ${e.experience.toFixed(2)} · discipline ${e.discipline.toFixed(2)} · ammo ${(e.ammo[0] ?? 0).toFixed(2)}</div></div>`;
  } else $('inspect').innerHTML = '';
}
function pullEvents(evs) {
  if (!evs.length) return;
  const skip = new Set(['impact', 'pursuit', 'lull', 'formed_square', 'stall']);
  for (const e of evs) {
    if (skip.has(e.kind)) continue;
    const div = document.createElement('div');
    div.className = 'k-' + e.kind;
    const t = meta.start + e.t; const hh = Math.floor(t / 3600) % 24, mm = Math.floor((t % 3600) / 60);
    div.innerHTML = `<span class="t">${String(hh).padStart(2, '0')}:${String(mm).padStart(2, '0')}</span>${e.text}`;
    eventsDiv.prepend(div);
  }
  while (eventsDiv.childElementCount > 400) eventsDiv.lastChild.remove();
}

// legend: symbols drawn the way the map draws them
function symSvg(sym, fill = '#3459ad', edge = '#1a2c56', ink = '#fbf7ec') {
  const body = `<rect x="2" y="2" width="24" height="12" fill="${fill}" stroke="${edge}" stroke-width="0.8"/><rect x="2" y="2" width="24" height="3" fill="${edge}"/>`;
  const g = {
    inf: `<path d="M8 5.5 L20 13 M8 13 L20 5.5" stroke="${ink}" stroke-width="1.3"/>`, cav: `<path d="M8 5.5 L20 13" stroke="${ink}" stroke-width="1.5"/>`,
    ha: `<path d="M8 5.5 L20 13" stroke="${ink}" stroke-width="1.5"/><path d="M10 10 Q14 4.5 18 10 Z" stroke="${ink}" stroke-width="1" fill="none"/>`,
    art: `<circle cx="14" cy="9.2" r="2.6" fill="${ink}"/>`, skirm: `<circle cx="9.5" cy="9.2" r="1.2" fill="${ink}"/><circle cx="14" cy="9.2" r="1.2" fill="${ink}"/><circle cx="18.5" cy="9.2" r="1.2" fill="${ink}"/>`,
    archer: `<path d="M9 11 Q14 4.5 19 11 Z" stroke="${ink}" stroke-width="1.3" fill="none"/>`, eleph: `<circle cx="14" cy="10" r="2.8" stroke="${ink}" stroke-width="1.2" fill="none"/><path d="M14 7.2 Q14.2 5.6 16.4 5.6" stroke="${ink}" stroke-width="1.2" fill="none"/>`,
    chariot: `<circle cx="14" cy="9.2" r="3.4" stroke="${ink}" stroke-width="1.1" fill="none"/><path d="M10.6 9.2 H17.4 M14 5.8 V12.6" stroke="${ink}" stroke-width="0.8"/>`,
  }[sym] || '';
  return `<svg width="28" height="16" viewBox="0 0 28 16">${body}${g}</svg>`;
}
function buildLegend() {
  const used = new Set(elSym);
  const names = { inf: 'Infantry', cav: 'Cavalry', ha: 'Horse archers', art: 'Artillery', skirm: 'Light / skirmish', archer: 'Archers', eleph: 'Elephants', chariot: 'Chariots' };
  const syms = Object.keys(names).filter((k) => used.has(k)).map((k) => `<span class="li">${symSvg(k)}${names[k]}</span>`).join('');
  const seen = new Map();
  meta.els.forEach((e, i) => { const C = elCol[i]; if (!seen.has(C.fill)) seen.set(C.fill, C.name || meta.sides[meta.cmds[e.cmd].side]?.name); });
  const palette = [...seen.entries()].map(([fill, nm]) => { const C = makeColor(fill); return `<span class="li"><span class="sw" style="background:${css(fill)};border-color:${css(C.edge)}"></span>${shortName(nm, 26)}</span>`; }).join('');
  const st = (lab, ring, extra = '') => `<span class="li"><svg width="28" height="16"><rect x="2" y="3" width="24" height="10" fill="#7d8db3" ${extra} stroke="${ring}" stroke-width="1.8"/></svg>${lab}</span>`;
  const contour = terr && (terr.minor.length || terr.major.length) ? `Contours every ${terr.iv} m, heavier every ${terr.iv * 5} m. Hill shading lit from the north-west.` : 'Flat ground: no contours.';
  $('legendBody').innerHTML = `<div class="lgh">Armies</div><div class="lg">${palette}</div><div class="lgh">Unit types</div><div class="lg">${syms}</div>
    <div class="lgh">Formation and state</div><div class="lg"><span class="li"><svg width="28" height="16"><rect x="2" y="2" width="24" height="12" fill="#3459ad" stroke="#1a2c56"/><rect x="2" y="2" width="24" height="4" fill="#1a2c56"/></svg>Front (dark edge)</span>
    ${st('Shaken', '#f0b429')}${st('Routing', '#d8402c', 'fill-opacity="0.5"')}${st('Rallying', '#3fae5a')}
    <span class="li"><svg width="28" height="16"><rect x="5" y="2" width="18" height="12" fill="#3459ad" fill-opacity="0.35" stroke="#3459ad" stroke-width="2.4"/></svg>Square</span>
    <span class="li"><svg width="28" height="16"><rect x="2" y="3" width="24" height="10" fill="#3459ad" fill-opacity="0.55" stroke="#1a2c56" stroke-dasharray="3 3"/></svg>Loose order</span>
    <span class="li"><svg width="28" height="16"><path d="M3 7 H16 V3.5 L25 8 L16 12.5 V9 H3 Z" fill="#9fb0d4" stroke="#1a2c56" stroke-width="0.9"/></svg>Moving / charging</span>
    <span class="li"><svg width="28" height="16"><path d="M4 5.5 L22 8 L4 10.5 Z" fill="#ffc95e"/></svg>Firing</span></div>
    <div class="lgh">Ground</div><div class="lg"><span class="li"><i class="tsw" style="background:radial-gradient(circle at 30% 35%,#87a466 0 18%,#5f7f48 19% 45%,#506d3d 46%)"></i>Woods</span>
    <span class="li"><i class="tsw" style="background:repeating-linear-gradient(90deg,#d9cc8f 0 3px,#c8b977 3px 4px)"></i>Crops</span>
    <span class="li"><i class="tsw" style="background:repeating-linear-gradient(90deg,#cdb88f 0 2px,#b39c74 2px 3px)"></i>Plough</span>
    <span class="li"><i class="tsw" style="background:#b7c6a6;box-shadow:inset 0 -4px 0 -2px #6d8a74"></i>Marsh</span>
    <span class="li"><i class="tsw" style="background:#a7c7d6;outline:1px solid #6b93aa;outline-offset:-1px"></i>Water</span>
    <span class="li"><i class="tsw" style="background:linear-gradient(#c8cd9c 0 30%,#8e7c5c 30% 38%,#f3e9cf 38% 62%,#8e7c5c 62% 70%,#c8cd9c 70%)"></i>Road</span>
    <span class="li"><i class="tsw" style="background:#ddd1b8;box-shadow:inset 3px 3px 0 0 #ddd1b8,inset 9px 8px 0 0 #a9583f"></i>Village / farm</span>
    <span class="li"><i class="tsw" style="background:linear-gradient(#c8cd9c 0 42%,#4a6a36 42% 62%,#c8cd9c 62%)"></i>Hedge</span></div>
    <div class="note">${contour}</div>`;
  latticeLegend();
}

// (lattice) the formation-and-state key for bodies drawn as their cells and men (lattice.md 2.10)
function latticeLegend() {
  const lg = document.querySelectorAll('#legendBody .lg')[2];
  if (!lg || !snapshot) return;
  const dots = (col, n, scatter, ring) => {
    let out = '';
    for (let k = 0; k < n; k++) {
      const a = (k * 2.39996) % 6.283, r = scatter ? 3 + ((k * 7) % 5) : 0;
      const x = scatter ? 14 + Math.cos(a) * r * 1.8 : 4 + (k % 8) * 2.9 + ((k * 13) % 5) * 0.12, y = scatter ? 8 + Math.sin(a) * r : 6 + Math.floor(k / 8) * 3 + ((k * 7) % 3) * 0.25;
      out += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="1" fill="${col}"/>`;
    }
    return `<svg width="28" height="16"><defs><filter id="lb"><feGaussianBlur stdDeviation="1.2"/></filter></defs>${ring ? '' : `<rect x="3" y="4" width="22" height="9" rx="3" fill="${col}" opacity="0.35" filter="url(#lb)"/>`}${out}</svg>`;
  };
  const front = `<svg width="28" height="16"><rect x="3" y="4" width="22" height="9" rx="3" fill="#3459ad" opacity="0.35"/><path d="M3 4.3 H25" stroke="#1a2c56" stroke-width="1.4"/>${[0, 1, 2].map((r) => [0, 1, 2, 3, 4, 5, 6].map((c) => `<circle cx="${5 + c * 3.1 + (r % 2) * 0.4}" cy="${6.5 + r * 2.6}" r="0.95" fill="#3459ad"/>`).join('')).join('')}</svg>`;
  const square = `<svg width="28" height="16">${Array.from({ length: 16 }, (_, k) => { const t = k / 16 * 4, sd = Math.floor(t), f = t - sd, h = 6; const [x, y] = sd === 0 ? [-h + 2 * h * f, -h] : sd === 1 ? [h, -h + 2 * h * f] : sd === 2 ? [h - 2 * h * f, h] : [-h, h - 2 * h * f]; return `<circle cx="${14 + x}" cy="${8 + y * 0.9}" r="1.1" fill="#3459ad"/>`; }).join('')}</svg>`;
  lg.innerHTML = `<span class="li">${front}Men in their ranks; dark line = front</span>
    <span class="li">${dots('#c99a2e', 21, false)}Shaken (amber)</span><span class="li">${dots('#b8574a', 14, true, true)}Routing (scattering)</span><span class="li">${dots('#4f9a60', 21, false)}Rallying (green)</span>
    <span class="li">${square}Square</span><span class="li">${dots('#3459ad', 12, true, true)}Loose order</span>
    <span class="li"><svg width="28" height="16"><path d="M3 7 H16 V3.5 L25 8 L16 12.5 V9 H3 Z" fill="#9fb0d4" stroke="#1a2c56" stroke-width="0.9"/></svg>Moving / charging</span>
    <span class="li"><svg width="28" height="16"><path d="M4 5.5 L22 8 L4 10.5 Z" fill="#ffc95e"/></svg>Firing</span>`;
}

function setSpeed(v) {
  meter?.reset();
  speed = v;
  document.querySelectorAll('[data-speed]').forEach((b) => b.classList.toggle('on', +b.dataset.speed === v));
}
document.querySelectorAll('[data-speed]').forEach((b) => b.onclick = () => setSpeed(+b.dataset.speed));
function setReady(ready) {
  for (const id of ['play', 'skip10', 'skip60']) $(id).disabled = !ready;
}
function setPlaying(active) {
  meter?.reset();
  playing = active && !!snapshot && !snapshot.ended;
  if (!playing && clock) clock.previous = null;
  if (meter) {
    const panel = $('playbackStats');
    if (playing) panel.textContent = 'Measuring…';
    else if (!snapshot || panel.textContent === 'Measuring…') panel.textContent = 'Play to measure performance';
  }
  $('play').textContent = playing ? '❚❚ Pause' : '▶ Play';
  document.body.classList.toggle('playing', playing);
  frames.invalidate();
}
function pause() {
  setPlaying(false);
  return afterPending({ summary: true });
}
$('play').onclick = () => playing ? pause() : setPlaying(true);
$('skip10').onclick = () => skipBy(600);
$('skip60').onclick = () => skipBy(3600);
$('fit').onclick = fit;
const setEv = (open) => { frames.invalidate(); $('evbox').classList.toggle('open', open); $('evToggle').textContent = open ? '▾ less' : '▴ more'; };
setEv(!!opts.evOpen);
$('evToggle').onclick = () => { opts.evOpen = !opts.evOpen; saveOpts(); setEv(opts.evOpen); };
$('gear').onclick = () => {
  meter = meter ? null : new PlaybackStats();
  $('settings').style.display = meter ? 'block' : 'none';
  $('playbackStats').textContent = playing ? 'Measuring…' : 'Play to measure performance';
};
const bind = (id, key, conv = (x) => x, rebuild) => {
  const el = $(id);
  if (el.type === 'checkbox') el.checked = !!opts[key]; else el.value = opts[key];
  el.onchange = () => { opts[key] = conv(el.type === 'checkbox' ? el.checked : el.value); saveOpts(); frames.invalidate(); if (rebuild) rebuild(); };
};
bind('optDots', 'dots'); bind('optTicks', 'ticks'); bind('optFire', 'fire'); bind('optFallen', 'fallen'); bind('optLabels', 'labels'); bind('optArrows', 'arrows');
bind('optFx', 'fx');
bind('optShade', 'shade', (x) => x, () => meta && (buildTerrain(), buildLegend()));
bind('optContours', 'contours', (x) => x, () => meta && (buildTerrain(), buildLegend()));
bind('optNatural', 'natural', (x) => x, () => meta && (buildTerrain(), buildLegend()));
bind('optBudget', 'budget', Number); bind('optSeed', 'seed', Number); bind('optRes', 'res', Number, () => {
  app.renderer.resize(app.screen.width, app.screen.height, pixelRatio(window, opts.res));
});
$('reload').onclick = () => loadScenario($('scenario').value);
$('scenario').onchange = () => loadScenario($('scenario').value);

// camera interaction
let drag = null;
app.canvas.addEventListener('pointerdown', (e) => { drag = { x: e.clientX, y: e.clientY, cx: cam.x, cy: cam.y, moved: false }; });
window.addEventListener('pointermove', (e) => {
  if (!drag) return;
  const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
  if (Math.abs(dx) + Math.abs(dy) > 3) drag.moved = true;
  cam.x = drag.cx - dx / cam.s; cam.y = drag.cy - dy / cam.s; applyCam();
});
window.addEventListener('pointerup', (e) => {
  if (drag && !drag.moved) pick(e.clientX, e.clientY);
  drag = null;
});
app.canvas.addEventListener('wheel', (e) => {
  e.preventDefault();
  const rect = app.canvas.getBoundingClientRect();
  const mx = e.clientX - rect.left, my = e.clientY - rect.top;
  const wx = (mx - world.position.x) / cam.s, wy = (my - world.position.y) / cam.s;
  cam.s = Math.max(0.01, Math.min(40, cam.s * Math.exp(-e.deltaY * 0.0015)));
  cam.x = wx - (mx - app.screen.width / 2) / cam.s; cam.y = wy - (my - app.screen.height / 2) / cam.s;
  applyCam();
}, { passive: false });
function pick(cx, cy) {
  if (!snapshot) return;
  const rect = app.canvas.getBoundingClientRect();
  const wx = (cx - rect.left - world.position.x) / cam.s, wy = (cy - rect.top - world.position.y) / cam.s;
  const n = meta.els.length, R = shown.R;
  let best = -1, bd = 1e9;
  for (let i = 0; i < n; i++) {
    const o = i * stride;
    if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
    const dx = wx - R[o], dy = wy - R[o + 1];
    const f = R[o + 2];
    const u = dx * Math.cos(f) + dy * Math.sin(f), v = dx * Math.sin(f) - dy * Math.cos(f);
    const inside = Math.abs(u) <= R[o + 3] / 2 + 5 / cam.s && Math.abs(v) <= R[o + 4] / 2 + 5 / cam.s;
    const d = Math.hypot(dx, dy);
    if (inside && d < bd) { bd = d; best = i; }
  }
  selectUnit(best);
}
window.addEventListener('keydown', (e) => {
  if (e.target.tagName === 'INPUT' || e.target.tagName === 'SELECT') return;
  if (e.code === 'Space') { e.preventDefault(); if (!e.repeat) $('play').click(); }
  const sp = Array.from(document.querySelectorAll('[data-speed]'), b => +b.dataset.speed);
  if (e.key === ']') setSpeed(sp[Math.min(sp.length - 1, sp.indexOf(speed) + 1)] ?? 60);
  if (e.key === '[') setSpeed(sp[Math.max(0, sp.indexOf(speed) - 1)] ?? 60);
  if (e.key === 'f') fit();
});


function showError(error) {
  setPlaying(false);
  setReady(false);
  $('err').style.display = 'block';
  $('err').textContent = 'Simulation error: ' + error.message;
  $('status').textContent = 'Unable to run';
  client?.close();
  client = null;
}

function acceptFrame(frame) {
  if (frame.fallen) addFallen(frame.fallen);
  for (const sample of frame.trail || []) {
    trackVelocities(sample.R, meta.els.length, stride, sample.t);
    fxUpdate(sample);
  }
  clock.received(snapshot, frame, playing);
  snapshot = frame;
  if (frame.ended) setPlaying(false);
  pullEvents(frame.events);
  if (frame.summary) {
    lastSummary = performance.now();
    summary = frame.summary;
    updateSidePanel();
  }
  if (playing) frames.invalidate(); else draw();
}

// The camera and controls continue to run while a tick or skip is in flight.
// Limit playback to one request. The clock retains time owed during the wait.
function submit(command) {
  if (!client || !snapshot) return;
  const source = client;
  jumping = !!command.skip || command.until !== undefined;
  const request = { ...command, selected, figures: wantFigures(), fallenFrom: wantFallen() ? fallenCount : undefined };
  try {
    if (jumping) meter?.reset();
    const timed = request.ticks && meter;
    if (timed) request.timing = true;
    const start = timed && performance.now();
    const receive = frame => {
      if (source !== client) return;
      if (timed && timed === meter) meter.delivered(frame.simMs, start, performance.now());
      acceptFrame(frame);
    };
    const result = source.request(request);
    if (source.wasm) { jumping = false; return receive(result); }
    inFlight = result.then(receive).catch(error => {
      if (source === client) showError(error);
    }).finally(() => { if (source === client) { inFlight = null; jumping = false; } });
    return inFlight;
  } catch (error) { showError(error); }
}

function afterPending(command, id = generation) {
  if (id !== generation || !client || !snapshot) return;
  if (inFlight) return inFlight.then(() => afterPending(command, id));
  return submit(command);
}

function skipBy(skip) { return afterPending({ skip, summary: true }); }
function selectUnit(i) {
  selected = i;
  if (!snapshot) return;
  draw();
  return afterPending({ summary: true });
}

app.ticker.add(tk => {
  if (!snapshot || !client) return;
  const elapsedMS = frames.elapsed(tk.elapsedMS);
  if (elapsedMS === null) return;
  if (meter) {
    if (!playing || jumping || !elapsedMS) meter.reset();
    else {
      const reading = meter.tick(performance.now(), snapshot.t);
      if (reading) $('playbackStats').textContent = describeStats(reading);
    }
  }
  // Sample the phase from the request frame. Including another display
  // interval before sampling would skip most intermediate poses at 100×.
  if (clock.previous && clock.pending >= meta.dt) {
    clock.previous = null;
    frames.invalidate();
  }
  if (frames.dirty || clock.previous) draw();
  if (playing && !jumping) clock.accrue(elapsedMS, speed);
  if (!inFlight) {
    const finishing = clock.previous;
    const ticks = playing ? clock.take() : 0;
    if (ticks && finishing) frames.invalidate();
    const reveal = (wantFigures() && !snapshot.D) || (wantFallen() && !snapshot.includesFallen);
    const inspect = selected >= 0 && snapshot.inspect?.index !== selected;
    if (ticks || reveal || inspect) submit({ ticks, summary: inspect || performance.now() - lastSummary > 500 });
  }
  refreshDetail(false);
});

// boot
module = await WebAssembly.compile(await (await fetch('battlesim.wasm')).arrayBuffer());
scenarios = await (await fetch('scenarios.json')).json();
$('scenario').innerHTML = scenarios.map((s) => `<option value="${s.path}">${s.name}</option>`).join('');
setSpeed(60);
let q = new URLSearchParams(location.search).get('s');
// accept a bare scenario name (?s=waterloo) as well as a path
if (q && !q.includes('/')) q = (scenarios.find((s) => s.path.endsWith('/' + q + '.json')) || {}).path || null;
if (q) $('scenario').value = q;
await loadScenario(q || scenarios[0].path);
window.__bsim = {
  backend, cam, applyCam, draw, fit, get meta() { return meta; }, get frame() { return snapshot; },
  wasm: () => client?.wasm ?? { sim_time: () => snapshot?.t, sim_ended: () => snapshot?.ended },
  play: () => setPlaying(true), pause, setSpeed, loadScenario,
  // Screenshot scripts should await these commands when running with a worker.
  goto: until => afterPending({ until, summary: true }),
  view: (x, y, s) => {
    cam.x = x; cam.y = y; cam.s = s; applyCam(); refreshDetail(true); draw();
    if (wantFigures() || wantFallen()) return afterPending({});
  },
  select: selectUnit,
};
// readability layer (ui.js): hover tooltip, selection glow, minimap, eased camera moves
ui = createUI(PIXI, {
  app, world, cam, applyCam, terrainLayer, getMeta: () => meta, getCol: (i) => elCol[i], getSelected: () => selected,
  select: selectUnit,
  render: () => shown ? { R: shown.R, n: meta.els.length, stride } : {},
});
app.ticker.add(ui.stepFly, null, PIXI.UPDATE_PRIORITY.HIGH);
app.ticker.add(ui.frame);
window.__bsim.ui = ui;
