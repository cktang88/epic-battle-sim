// Epic Battle Sim viewer — PixiJS v8 + raw WASM exports (zero-copy views).
import * as PIXI from './vendor/pixi.min.mjs';

const $ = (id) => document.getElementById(id);
const STATE_COLORS = [0xffffff, 0xf2c14e, 0xf29a4e, 0xff5a4a, 0x7fd17a, 0xc0392b, 0x777777, 0x444444];
const ACT = { Idle: 0, Moving: 1, Firing: 2, Charging: 3, Melee: 4, Pursuing: 5, Evading: 6, Milling: 7, Fleeing: 8, Lull: 9, Rampage: 10 };
const DEFAULT_SIDE_COLORS = [0x3d6fd6, 0xd64a3d, 0x3dbf6a, 0xd6b13d];

const opts = {
  dots: true, ticks: true, fire: true, fallen: true, labels: true, cmd: true, echelon: 2, shade: true, budget: 80000, res: 2, seed: 1,
};
try { Object.assign(opts, JSON.parse(localStorage.getItem('bsim-opts') || '{}')); } catch (e) {}
const saveOpts = () => { try { localStorage.setItem('bsim-opts', JSON.stringify(opts)); } catch (e) {} };

// ---------------- WASM
let wasm = null;
async function loadWasm() {
  const bytes = await (await fetch('battlesim.wasm')).arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  wasm = instance.exports;
}
const f32 = (ptr, len) => new Float32Array(wasm.memory.buffer, ptr, len);
const u8 = (ptr, len) => new Uint8Array(wasm.memory.buffer, ptr, len);
const text = (ptr) => new TextDecoder().decode(u8(ptr, wasm.text_len()));
const json = (ptr) => JSON.parse(text(ptr));

// ---------------- PIXI setup
const app = new PIXI.Application();
await app.init({ resizeTo: window, background: '#14161a', antialias: true, resolution: opts.res === 2 ? Math.min(2, window.devicePixelRatio || 1) : 1, autoDensity: true });
$('stage').appendChild(app.canvas);
const world = new PIXI.Container();
app.stage.addChild(world);
const terrainLayer = new PIXI.Container();
const zoneG = new PIXI.Graphics();
const fallenPC = new PIXI.ParticleContainer({ dynamicProperties: { position: false, rotation: false, color: false } });
const elG = new PIXI.Graphics();
const fireG = new PIXI.Graphics();
const dotsPC = new PIXI.ParticleContainer({ dynamicProperties: { position: true, rotation: true, color: true } });
const cmdG = new PIXI.Graphics();
const selG = new PIXI.Graphics();
const labels = new PIXI.Container();
world.addChild(terrainLayer, zoneG, fallenPC, elG, fireG, dotsPC, cmdG, selG);
app.stage.addChild(labels); // labels in screen space

// textures for dots, drawn pointing "up" (north). 8 px per metre.
const PPM = 8;
function makeTex(draw, w, h) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  const g = c.getContext('2d');
  g.fillStyle = '#fff'; g.strokeStyle = '#fff';
  draw(g, w, h);
  return PIXI.Texture.from(c);
}
const TEX = {};
function buildTextures() {
  const man = (reach) => makeTex((g, w, h) => {
    const cx = w / 2, cy = h / 2;
    g.beginPath(); g.arc(cx, cy, 0.32 * PPM, 0, Math.PI * 2); g.fill();
    g.lineWidth = Math.max(1, 0.09 * PPM); g.beginPath(); g.moveTo(cx + 0.18 * PPM, cy); g.lineTo(cx + 0.18 * PPM, cy - reach * PPM); g.stroke();
  }, Math.ceil(1.2 * PPM), Math.ceil((reach * 2 + 1) * PPM));
  TEX.man1 = man(1.1); TEX.man2 = man(1.9); TEX.man3 = man(2.6); TEX.man6 = man(5.5);
  TEX.horse = makeTex((g, w, h) => {
    const cx = w / 2, cy = h / 2;
    g.beginPath(); g.ellipse(cx, cy, 0.45 * PPM, 1.25 * PPM, 0, 0, Math.PI * 2); g.fill();
    g.lineWidth = Math.max(1, 0.1 * PPM); g.beginPath(); g.moveTo(cx + 0.3 * PPM, cy); g.lineTo(cx + 0.3 * PPM, cy - 3.0 * PPM); g.stroke();
  }, Math.ceil(1.4 * PPM), Math.ceil(7 * PPM));
  TEX.eleph = makeTex((g, w, h) => {
    g.beginPath(); g.ellipse(w / 2, h / 2, 1.5 * PPM, 2.6 * PPM, 0, 0, Math.PI * 2); g.fill();
    g.lineWidth = 0.3 * PPM; g.beginPath(); g.moveTo(w / 2, h / 2 - 2.4 * PPM); g.lineTo(w / 2, h / 2 - 3.6 * PPM); g.stroke();
  }, Math.ceil(3.4 * PPM), Math.ceil(8 * PPM));
  TEX.gun = makeTex((g, w, h) => {
    g.fillRect(w / 2 - 0.9 * PPM, h / 2 - 0.5 * PPM, 1.8 * PPM, 1.4 * PPM);
    g.lineWidth = 0.35 * PPM; g.beginPath(); g.moveTo(w / 2, h / 2); g.lineTo(w / 2, h / 2 - 2.6 * PPM); g.stroke();
  }, Math.ceil(2.2 * PPM), Math.ceil(6 * PPM));
  TEX.dot = makeTex((g, w, h) => { g.beginPath(); g.arc(w / 2, h / 2, 0.35 * PPM, 0, Math.PI * 2); g.fill(); }, Math.ceil(PPM), Math.ceil(PPM));
  TEX.fallen = makeTex((g, w, h) => { g.globalAlpha = 0.8; g.fillRect(0, 0, w, h); }, 4, 4);
}
buildTextures();
function texFor(kind, reach, ticks) {
  if (kind === 1) return TEX.horse;
  if (kind === 5) return TEX.eleph;
  if (kind === 2 || kind === 6) return TEX.gun;
  if (!ticks) return TEX.dot;
  if (reach >= 4) return TEX.man6;
  if (reach >= 2.2) return TEX.man3;
  if (reach >= 1.5) return TEX.man2;
  return TEX.man1;
}

// ---------------- state
let meta = null, formClass = [], sideColors = [], cmdAncestor = [], playing = false, speed = 60, simAccum = 0, selected = -1;
let lastSummary = 0, eventsDiv = $('events'), scenarios = [];
const cam = { x: 0, y: 0, s: 0.2 };
function applyCam() {
  world.position.set(app.screen.width / 2 - cam.x * cam.s, app.screen.height / 2 - cam.y * cam.s);
  world.scale.set(cam.s);
}
function fit() {
  if (!meta) return;
  cam.x = meta.width / 2; cam.y = meta.height / 2;
  cam.s = Math.min(app.screen.width / meta.width, app.screen.height / meta.height) * 0.95;
  applyCam();
}

function hexToNum(h, i) {
  if (!h) return DEFAULT_SIDE_COLORS[i % 4];
  return parseInt(h.replace('#', ''), 16);
}

function buildTerrain() {
  terrainLayer.removeChildren();
  const gw = meta.gw, gh = meta.gh;
  const kinds = u8(wasm.terrain_kinds(), gw * gh);
  const elev = f32(wasm.terrain_elev(), gw * gh);
  const cols = meta.terrain.map((t) => { const c = parseInt((t.color || '#8fa86a').slice(1), 16); return [(c >> 16) & 255, (c >> 8) & 255, c & 255]; });
  const c = document.createElement('canvas'); c.width = gw; c.height = gh;
  const g = c.getContext('2d'); const img = g.createImageData(gw, gh);
  let emin = Infinity, emax = -Infinity;
  for (let i = 0; i < elev.length; i++) { emin = Math.min(emin, elev[i]); emax = Math.max(emax, elev[i]); }
  for (let y = 0; y < gh; y++) for (let x = 0; x < gw; x++) {
    const i = y * gw + x;
    const col = cols[kinds[i]] || [140, 160, 100];
    let shade = 1;
    if (opts.shade) {
      const ex = elev[y * gw + Math.min(gw - 1, x + 1)] - elev[y * gw + Math.max(0, x - 1)];
      const ey = elev[Math.min(gh - 1, y + 1) * gw + x] - elev[Math.max(0, y - 1) * gw + x];
      shade = 1 + (-ex - ey) / (meta.cell * 2) * 1.6; // NW light
      shade = Math.max(0.55, Math.min(1.35, shade));
      // contours every 5 m
      const a = Math.floor(elev[i] / 5), b = Math.floor(elev[y * gw + Math.min(gw - 1, x + 1)] / 5), d = Math.floor(elev[Math.min(gh - 1, y + 1) * gw + x] / 5);
      if (a !== b || a !== d) shade *= 0.82;
    }
    img.data[i * 4] = Math.min(255, col[0] * shade); img.data[i * 4 + 1] = Math.min(255, col[1] * shade); img.data[i * 4 + 2] = Math.min(255, col[2] * shade); img.data[i * 4 + 3] = 255;
  }
  g.putImageData(img, 0, 0);
  const tex = PIXI.Texture.from(c);
  tex.source.scaleMode = 'nearest';
  const sp = new PIXI.Sprite(tex);
  sp.scale.set(meta.cell);
  terrainLayer.addChild(sp);
  zoneG.clear();
  for (const z of meta.zones) {
    const [x0, y0, x1, y1] = z.bbox;
    zoneG.rect(x0, y0, x1 - x0, y1 - y0).stroke({ width: 3, color: 0xffffff, alpha: 0.25 });
  }
}

async function loadScenario(path) {
  playing = false; $('play').textContent = '▶ Play'; selected = -1;
  $('status').textContent = 'loading ' + path + '…';
  const src = await (await fetch(path)).text();
  const bytes = new TextEncoder().encode(src);
  const ptr = wasm.input_alloc(bytes.length);
  u8(ptr, bytes.length).set(bytes);
  const rc = wasm.sim_load(opts.seed >>> 0, opts.dots ? opts.budget : 0);
  if (rc !== 0) {
    const msg = new TextDecoder().decode(u8(wasm.error_ptr(), wasm.text_len()));
    $('err').style.display = 'block'; $('err').textContent = 'Scenario error: ' + msg; return;
  }
  $('err').style.display = 'none';
  meta = json(wasm.meta_json());
  sideColors = meta.sides.map((s, i) => hexToNum(s.color, i));
  // formation class per formation id: 0 fighting line/block, 1 column (march, attack, limbered), 2 square, 3 loose
  formClass = (meta.formations || []).map((id) =>
    /^(march|limbered|column|mass_column|cav_column)$/.test(id) ? 1 : id === 'square' ? 2 : /^(skirmish|cav_loose|open_order)$/.test(id) ? 3 : 0);
  // map cmd -> ancestor at chosen echelon
  computeAncestors();
  buildTerrain();
  eventsDiv.innerHTML = '';
  fallenPC.removeParticles(); fallenPool.length = 0;
  for (const p of dotPool) p._used = false;
  fit();
  const mpd = wasm.men_per_dot();
  $('status').textContent = `${meta.name} — ${meta.els.length} units` + (mpd ? `, 1 dot = ${mpd} men` : '');
  draw();
}
function computeAncestors() {
  cmdAncestor = meta.cmds.map((c, i) => {
    let j = i;
    while (meta.cmds[j].depth > opts.echelon && meta.cmds[j].parent !== null) j = meta.cmds[j].parent;
    return j;
  });
}

// ---------------- drawing
const dotPool = [];
const fallenPool = [];
const labelPool = [];
let fallenCount = 0;

function draw() {
  if (!wasm || !meta) return;
  const stride = wasm.render_stride();
  const rp = wasm.render_elements();
  const n = wasm.render_elements_len() / stride;
  const R = f32(rp, n * stride);
  const s = cam.s;
  const lodDots = opts.dots && s > 1.3;
  const lodCmd = opts.cmd && s < 0.09;
  elG.clear(); fireG.clear(); cmdG.clear(); selG.clear();
  // element rectangles
  if (!lodCmd || true) {
    for (let i = 0; i < n; i++) {
      const o = i * stride;
      if (R[o + 11] < 0.5) continue; // not present
      const st = R[o + 6];
      if (st >= 6) continue; // surrendered / gone
      const x = R[o], y = R[o + 1], f = R[o + 2], w = R[o + 3], d = R[o + 4], side = R[o + 5];
      const sf = Math.sin(f), cf = Math.cos(f);
      const fx = sf, fy = -cf, rx = cf, ry = sf; // forward and right vectors
      // a line a few metres deep is a sub-pixel sliver when zoomed out: keep at least ~2.5 px of depth so
      // its side colour stays visible (drawing only; the sim's footprint is unchanged)
      const hw = w / 2, hd = Math.max(d, 2.5 / s) / 2;
      const pts = [];
      // front edge with deformation (8 segments)
      pts.push(x + rx * -hw + fx * (hd - R[o + 17]), y + ry * -hw + fy * (hd - R[o + 17]));
      for (let k = 0; k < 8; k++) {
        const u = -hw + (k + 0.5) * w / 8, v = hd - R[o + 17 + k];
        pts.push(x + rx * u + fx * v, y + ry * u + fy * v);
      }
      pts.push(x + rx * hw + fx * (hd - R[o + 24]), y + ry * hw + fy * (hd - R[o + 24]));
      pts.push(x + rx * hw - fx * hd, y + ry * hw - fy * hd);
      pts.push(x - rx * hw - fx * hd, y - ry * hw - fy * hd);
      const col = sideColors[side] ?? 0x888888;
      const fc = formClass[R[o + 15] | 0] ?? 0; // 0 line/block, 1 column, 2 square, 3 loose
      const base = lodDots ? 0.12 : (st >= 3 && st !== 4 ? 0.35 : 0.85) * (0.4 + 0.6 * Math.min(1, R[o + 7] * 1.2));
      const alpha = fc === 1 ? base * 0.45 : fc === 2 ? base * 0.25 : fc === 3 ? base * 0.3 : base;
      elG.poly(pts).fill({ color: col, alpha });
      // outline: side colour for formed bodies (a white outline swamped thin lines when zoomed out); the state
      // colour only when shaken, routing, rallying or broken, so trouble stands out
      const ocol = st === 0 ? mix(col, 0xffffff, 0.35) : (STATE_COLORS[st] ?? 0xffffff);
      const px = 1 / s; // one screen pixel in world metres
      if (!lodCmd) {
        if (fc === 3) {
          // loose order: dashed outline (dashes along each side)
          for (let k = 0; k < 4; k++) {
            const a = [[-hw, hd], [hw, hd], [hw, -hd], [-hw, -hd]][k], b = [[hw, hd], [hw, -hd], [-hw, -hd], [-hw, hd]][k];
            const L = Math.hypot(b[0] - a[0], b[1] - a[1]), step = 6 * px, nd = Math.max(1, Math.floor(L / (2 * step)));
            for (let q = 0; q < nd; q++) {
              const t0 = (2 * q * step) / L, t1 = Math.min(1, t0 + step / L);
              const u0 = a[0] + (b[0] - a[0]) * t0, v0 = a[1] + (b[1] - a[1]) * t0, u1 = a[0] + (b[0] - a[0]) * t1, v1 = a[1] + (b[1] - a[1]) * t1;
              elG.moveTo(x + rx * u0 + fx * v0, y + ry * u0 + fy * v0).lineTo(x + rx * u1 + fx * v1, y + ry * u1 + fy * v1);
            }
          }
          elG.stroke({ width: Math.max(0.6, 1.2 * px), color: ocol, alpha: 0.9 });
        } else {
          elG.poly(pts).stroke({ width: Math.max(0.6, (fc === 2 ? 3 : 1.2) * px), color: ocol, alpha: lodDots ? 0.35 : 0.9 });
        }
        if (fc === 0) {
          // fighting line: a bold bright front edge
          elG.moveTo(pts[0], pts[1]);
          for (let k = 2; k < 20; k += 2) elG.lineTo(pts[k], pts[k + 1]);
          elG.stroke({ width: Math.max(1, 2.6 * px), color: mix(col, 0xffffff, 0.55), alpha: 0.95 });
        } else if (fc === 1 && !lodDots) {
          // column: forward chevrons along its depth (a marching arrow)
          const nC = Math.max(1, Math.min(4, Math.round((2 * hd) / Math.max(10 * px, hw * 1.2))));
          const cw = Math.max(hw * 0.8, 3 * px), ch = Math.max(Math.min(hw * 0.6, hd * 0.5), 2.5 * px);
          for (let c = 0; c < nC; c++) {
            const v = -hd + (2 * hd) * (c + 0.75) / nC;
            const tipx = x + fx * v, tipy = y + fy * v;
            elG.moveTo(tipx - rx * cw - fx * ch, tipy - ry * cw - fy * ch).lineTo(tipx, tipy).lineTo(tipx + rx * cw - fx * ch, tipy + ry * cw - fy * ch);
          }
          elG.stroke({ width: Math.max(0.8, 1.6 * px), color: mix(col, 0xffffff, 0.55), alpha: 0.95 });
        }
      }
      // facing arrow
      if (!lodDots && !lodCmd && s > 0.05) {
        const L = Math.max(8, Math.min(30, d + 6)), aw = Math.max(3, Math.min(10, w * 0.12));
        const tx = x + fx * (hd + L), ty = y + fy * (hd + L);
        const bx = x + fx * hd, by = y + fy * hd;
        elG.poly([tx, ty, bx + rx * aw, by + ry * aw, bx - rx * aw, by - ry * aw]).fill({ color: st === 0 ? mix(col, 0xffffff, 0.35) : (STATE_COLORS[st] ?? 0xffffff), alpha: 0.8 });
      }
      // fire lines
      const tgt = R[o + 25];
      if (opts.fire && R[o + 12] === ACT.Firing && tgt >= 0) {
        const t = tgt * stride;
        fireG.moveTo(x + fx * hd, y + fy * hd).lineTo(R[t], R[t + 1]).stroke({ width: Math.max(0.5, 1 / s), color: col, alpha: 0.35 });
      }
      if (R[o + 12] === ACT.Charging && tgt >= 0) {
        const t = tgt * stride;
        fireG.moveTo(x, y).lineTo(R[t], R[t + 1]).stroke({ width: Math.max(1, 2 / s), color: 0xffe08a, alpha: 0.6 });
      }
      if (i === selected) {
        selG.poly(pts).stroke({ width: Math.max(1.5, 3 / s), color: 0xffe08a, alpha: 1 });
      }
    }
  }
  // command boxes when zoomed out
  const cmdBoxes = new Map();
  if (lodCmd || opts.labels) {
    for (let i = 0; i < n; i++) {
      const o = i * stride;
      if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
      const c = cmdAncestor[R[o + 10]];
      const r = Math.max(R[o + 3], R[o + 4]) / 2;
      let b = cmdBoxes.get(c);
      if (!b) { b = { x0: 1e9, y0: 1e9, x1: -1e9, y1: -1e9, side: R[o + 5], men: 0, rout: 0 }; cmdBoxes.set(c, b); }
      b.x0 = Math.min(b.x0, R[o] - r); b.y0 = Math.min(b.y0, R[o + 1] - r); b.x1 = Math.max(b.x1, R[o] + r); b.y1 = Math.max(b.y1, R[o + 1] + r);
      b.men += R[o + 16]; if (R[o + 6] === 3 || R[o + 6] === 5) b.rout += R[o + 16];
    }
    if (lodCmd) for (const [, b] of cmdBoxes) {
      const col = sideColors[b.side] ?? 0x888888;
      cmdG.rect(b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0).fill({ color: col, alpha: 0.25 }).stroke({ width: 2 / s, color: b.rout > b.men * 0.5 ? 0xff5a4a : col, alpha: 0.9 });
    }
  }
  // labels (screen space)
  let li = 0;
  if (opts.labels) {
    const toScreen = (x, y) => [world.position.x + x * s, world.position.y + y * s];
    if (lodCmd || s < 0.5) {
      for (const [c, b] of cmdBoxes) {
        const cm = meta.cmds[c];
        const [sx, sy] = toScreen((b.x0 + b.x1) / 2, b.y0);
        if (sx < -100 || sy < -50 || sx > app.screen.width + 100 || sy > app.screen.height + 50) continue;
        setLabel(li++, `${cm.name}${cm.leader ? ' — ' + cm.leader : ''} (${Math.round(b.men)})`, sx, sy - 14);
        if (li > 160) break;
      }
    } else {
      for (let i = 0; i < n && li < 220; i++) {
        const o = i * stride;
        if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
        const [sx, sy] = toScreen(R[o], R[o + 1]);
        if (sx < -50 || sy < -50 || sx > app.screen.width + 50 || sy > app.screen.height + 50) continue;
        setLabel(li++, `${meta.els[i].name} ${Math.round(R[o + 16])}`, sx, sy + (R[o + 4] * s) / 2 + 4);
      }
    }
  }
  for (let k = li; k < labelPool.length; k++) labelPool[k].visible = false;
  // dots
  if (lodDots) {
    const dp = wasm.render_dots();
    const dn = wasm.render_dots_len() / 6;
    const D = f32(dp, dn * 6);
    // grow pool
    while (dotPool.length < dn) {
      const p = new PIXI.Particle({ texture: TEX.dot, x: 0, y: 0, anchorX: 0.5, anchorY: 0.5, scaleX: 1 / PPM, scaleY: 1 / PPM });
      dotPool.push(p);
    }
    if (dotsPC.particleChildren.length !== dn) {
      dotsPC.particleChildren.length = 0;
      for (let k = 0; k < dn; k++) dotsPC.particleChildren.push(dotPool[k]);
    }
    for (let k = 0; k < dn; k++) {
      const o = k * 6, p = dotPool[k];
      const flags = D[o + 4] | 0;
      const st = flags & 15, kind = (flags >> 4) & 15, melee = (flags >> 8) & 1;
      p.x = D[o]; p.y = D[o + 1]; p.rotation = D[o + 2];
      const tex = texFor(kind, D[o + 5], opts.ticks);
      if (p.texture !== tex) p.texture = tex;
      let col = sideColors[D[o + 3]] ?? 0x888888;
      if (st === 3 || st === 5) col = mix(col, 0xff5a4a, 0.55);
      else if (st === 1 || st === 2) col = mix(col, 0xf2c14e, 0.35);
      else if (st === 4) col = mix(col, 0x7fd17a, 0.4);
      if (melee) col = mix(col, 0xffffff, 0.25);
      p.tint = col;
    }
    dotsPC.visible = true;
    dotsPC.update();
    // fallen
    if (opts.fallen) {
      const fp = wasm.render_fallen();
      const fn = wasm.render_fallen_len() / 3;
      if (fn > fallenCount) {
        const F = f32(fp, fn * 3);
        for (let k = fallenCount; k < fn; k++) {
          const p = new PIXI.Particle({ texture: TEX.fallen, x: F[k * 3], y: F[k * 3 + 1], anchorX: 0.5, anchorY: 0.5, scaleX: 0.15, scaleY: 0.15, tint: mix(sideColors[F[k * 3 + 2]] ?? 0x888888, 0x222222, 0.6) });
          fallenPC.addParticle(p);
        }
        fallenCount = fn;
      }
      fallenPC.visible = true;
    } else fallenPC.visible = false;
  } else {
    dotsPC.visible = false;
    fallenPC.visible = false;
  }
}
function mix(a, b, t) {
  const ar = (a >> 16) & 255, ag = (a >> 8) & 255, ab = a & 255, br = (b >> 16) & 255, bg = (b >> 8) & 255, bb = b & 255;
  return ((ar + (br - ar) * t) << 16) | ((ag + (bg - ag) * t) << 8) | (ab + (bb - ab) * t);
}
function setLabel(i, str, x, y) {
  let t = labelPool[i];
  if (!t) { t = new PIXI.Text({ text: '', style: { fontSize: 11, fill: 0xf0ece2, stroke: { color: 0x000000, width: 3 } } }); t.anchor.set(0.5, 0); labels.addChild(t); labelPool[i] = t; }
  if (t.text !== str) t.text = str;
  t.position.set(x, y); t.visible = true;
}

// ---------------- UI
function updateSidePanel() {
  const r = json(wasm.summary_json());
  $('clock').textContent = r.clock;
  const sides = r.summary.sides.map((sd, i) => {
    const lost = sd.losses / Math.max(1, sd.men0);
    const col = '#' + (sideColors[i] ?? 0x888888).toString(16).padStart(6, '0');
    return `<h3 style="color:${col}">${sd.name}${sd.broken_t != null ? ' — BROKEN' : ''}</h3>
      <div class="bar"><i style="width:${(100 * (1 - lost)).toFixed(1)}%;background:${col}"></i></div>
      <table><tr><td>Engaged</td><td class="n">${Math.round(sd.men0)}</td><td>Killed</td><td class="n">${Math.round(sd.killed)}</td></tr>
      <tr><td>Wounded</td><td class="n">${Math.round(sd.wounded)}</td><td>Captured</td><td class="n">${Math.round(sd.captured)}</td></tr>
      <tr><td>Dispersed</td><td class="n">${Math.round(sd.dispersed)}</td><td>Loss</td><td class="n">${(lost * 100).toFixed(1)}%</td></tr></table>`;
  }).join('');
  $('sides').innerHTML = sides + (r.summary.winner ? `<p><b>Victory: ${r.summary.winner}</b></p>` : '');
  if (r.checks && r.checks.length) {
    $('checks').innerHTML = '<h3>Historical checkpoints</h3><table>' + r.checks.map((c) =>
      `<tr><td>${c.grade}</td><td style="color:${c.pass ? '#8fd18b' : '#ff7a6b'}">${c.pass ? '✔' : '✘'}</td><td title="${c.desc}">${c.id}</td></tr>`).join('') + '</table><p style="color:var(--mut);font-size:11px">Pass/fail is final only at battle end.</p>';
  }
  if (selected >= 0) {
    const e = json(wasm.element_json(selected));
    const pct = (v) => `<div class="bar"><i style="width:${Math.max(0, Math.min(100, v * 100)).toFixed(0)}%;background:var(--acc)"></i></div>`;
    $('inspect').innerHTML = `<h3>${e.name}</h3><div style="color:var(--mut)">${e.type}<br>${e.cmd}${e.leader ? ' — ' + e.leader : ''}</div>
     <table><tr><td>Men</td><td class="n">${Math.round(e.men)} / ${Math.round(e.men0)}</td></tr>
     <tr><td>State</td><td class="n">${e.state} · ${e.act}</td></tr><tr><td>Order</td><td class="n">${e.mode}</td></tr>
     <tr><td>Formation</td><td class="n">${e.formation}</td></tr><tr><td>Target</td><td class="n">${e.target || '-'}</td></tr></table>
     Morale ${pct(e.morale)} Cohesion ${pct(e.cohesion)} Fatigue ${pct(e.fatigue)} Suppression ${pct(Math.min(1, e.suppression))}
     <div style="color:var(--mut);font-size:11px">quality ${e.quality.toFixed(2)} · experience ${e.experience.toFixed(2)} · discipline ${e.discipline.toFixed(2)} · ammo ${(e.ammo[0] ?? 0).toFixed(2)}</div>`;
  } else $('inspect').innerHTML = '';
}
function pullEvents() {
  const evs = json(wasm.events_json());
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

function setSpeed(v) {
  speed = v;
  document.querySelectorAll('[data-speed]').forEach((b) => b.classList.toggle('on', +b.dataset.speed === v));
  $('speedlbl').textContent = '';
}
document.querySelectorAll('[data-speed]').forEach((b) => b.onclick = () => setSpeed(+b.dataset.speed));
$('play').onclick = () => { playing = !playing; $('play').textContent = playing ? '❚❚ Pause' : '▶ Play'; };
$('skip10').onclick = () => { if (wasm) { wasm.sim_advance(600); pullEvents(); draw(); updateSidePanel(); } };
$('skip60').onclick = () => { if (wasm) { wasm.sim_advance(3600); pullEvents(); draw(); updateSidePanel(); } };
$('fit').onclick = fit;
$('gear').onclick = () => { const s = $('settings'); s.style.display = s.style.display === 'block' ? 'none' : 'block'; };
const bind = (id, key, conv = (x) => x, rebuild) => {
  const el = $(id);
  if (el.type === 'checkbox') el.checked = !!opts[key]; else el.value = opts[key];
  el.onchange = () => { opts[key] = conv(el.type === 'checkbox' ? el.checked : el.value); saveOpts(); if (rebuild) rebuild(); };
};
bind('optDots', 'dots'); bind('optTicks', 'ticks'); bind('optFire', 'fire'); bind('optFallen', 'fallen'); bind('optLabels', 'labels'); bind('optCmd', 'cmd');
bind('optEchelon', 'echelon', Number, () => meta && computeAncestors());
bind('optShade', 'shade', (x) => x, () => meta && buildTerrain());
bind('optBudget', 'budget', Number); bind('optSeed', 'seed', Number); bind('optRes', 'res', Number);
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
  if (!wasm || !meta) return;
  const rect = app.canvas.getBoundingClientRect();
  const wx = (cx - rect.left - world.position.x) / cam.s, wy = (cy - rect.top - world.position.y) / cam.s;
  const stride = wasm.render_stride();
  const n = wasm.render_elements_len() / stride;
  const R = f32(wasm.render_elements(), n * stride);
  let best = -1, bd = 1e9;
  for (let i = 0; i < n; i++) {
    const o = i * stride;
    if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
    const dx = wx - R[o], dy = wy - R[o + 1];
    const f = R[o + 2];
    const u = dx * Math.cos(f) + dy * Math.sin(f), v = dx * Math.sin(f) - dy * Math.cos(f);
    const inside = Math.abs(u) <= R[o + 3] / 2 + 4 / cam.s && Math.abs(v) <= R[o + 4] / 2 + 4 / cam.s;
    const d = Math.hypot(dx, dy);
    if (inside && d < bd) { bd = d; best = i; }
  }
  selected = best;
  updateSidePanel(); draw();
}
window.addEventListener('keydown', (e) => {
  if (e.target.tagName === 'INPUT' || e.target.tagName === 'SELECT') return;
  if (e.code === 'Space') { e.preventDefault(); $('play').click(); }
  const sp = [1, 10, 60, 300, 1200];
  if (e.key === ']') setSpeed(sp[Math.min(4, sp.indexOf(speed) + 1)] ?? 60);
  if (e.key === '[') setSpeed(sp[Math.max(0, sp.indexOf(speed) - 1)] ?? 60);
  if (e.key === 'f') fit();
});
window.addEventListener('resize', applyCam);

// main loop
app.ticker.add((tk) => {
  if (!wasm || !meta) return;
  const realDt = Math.min(0.1, tk.deltaMS / 1000);
  if (playing && !wasm.sim_ended()) {
    simAccum += realDt * speed;
    const dt = meta.dt;
    if (simAccum >= dt) {
      const step = Math.min(simAccum, 120);
      wasm.sim_advance(step);
      simAccum -= step;
      if (simAccum > 120) simAccum = 0; // can't keep up: drop
      pullEvents();
    }
  }
  draw();
  const now = performance.now();
  if (now - lastSummary > 500) { lastSummary = now; updateSidePanel(); }
});

// boot
await loadWasm();
scenarios = await (await fetch('scenarios.json')).json();
$('scenario').innerHTML = scenarios.map((s) => `<option value="${s.path}">${s.name}</option>`).join('');
setSpeed(60);
let q = new URLSearchParams(location.search).get('s');
// accept a bare scenario name (?s=waterloo) as well as a path
if (q && !q.includes('/')) q = (scenarios.find((s) => s.path.endsWith('/' + q + '.json')) || {}).path || null;
if (q) $('scenario').value = q;
await loadScenario(q || scenarios[0].path);
window.__bsim = { cam, applyCam, draw, get meta() { return meta; }, wasm: () => wasm, play: () => { playing = true; }, setSpeed, loadScenario };
