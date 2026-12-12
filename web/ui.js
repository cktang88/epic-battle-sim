// Readability layer: hover tooltip, a glow on the selected unit, a minimap, and eased camera moves
// (minimap clicks, double-click to zoom). Rendering and UI only.

// A unit can change action or lose its target after the fire phase. Older
// element rows stop at +25 and have no independent record of that phase.
export function firedLastTickLabel(R, offset, stride) {
  const flag = stride > 26 ? R[offset + 26] : undefined;
  return flag === 1 ? 'Yes' : flag === 0 ? 'No' : 'Unavailable';
}

export function createUI(PIXI, ctx) {
  const { app, world, cam, applyCam, getMeta, getCol, getSelected, select, render, terrainLayer } = ctx;
  const css = (c) => '#' + (c >>> 0).toString(16).padStart(6, '0');

  // ---------- eased camera
  let fly = null;
  function flyTo(x, y, s, ms = 450) {
    const meta = getMeta();
    if (!meta) return;
    fly = { meta, x0: cam.x, y0: cam.y, s0: cam.s, x1: x, y1: y, s1: s, t0: performance.now(), ms };
  }
  function stepFly() {
    if (!fly || app.canvas.ownerDocument.hidden) return;
    if (fly.meta !== getMeta()) { fly = null; return; }
    const k = Math.min(1, (performance.now() - fly.t0) / fly.ms), e = k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2;
    // zoom eases in log space so it feels even
    cam.s = Math.exp(Math.log(fly.s0) + (Math.log(fly.s1) - Math.log(fly.s0)) * e);
    cam.x = fly.x0 + (fly.x1 - fly.x0) * e; cam.y = fly.y0 + (fly.y1 - fly.y0) * e;
    applyCam();
    if (k >= 1) fly = null;
  }
  app.canvas.addEventListener('dblclick', (e) => {
    const r = app.canvas.getBoundingClientRect();
    const wx = (e.clientX - r.left - world.position.x) / cam.s, wy = (e.clientY - r.top - world.position.y) / cam.s;
    flyTo(wx, wy, Math.min(40, cam.s * 2.5));
  });

  // ---------- selection glow
  const glow = new PIXI.Graphics();
  const blur = new PIXI.BlurFilter({ strength: 6, quality: 3 });
  glow.filters = [blur];
  glow.visible = false; // An empty graphic still gets a padded blur pass.
  world.addChild(glow);
  let outline = null;
  function drawGlow() {
    const i = getSelected();
    if (i < 0 || !getMeta()) { glow.visible = false; return; }
    const { R, n, stride } = render(); const o = i * stride;
    if (!R || i >= n || R[o + 11] < 0.5 || R[o + 6] >= 6) { glow.visible = false; return; }
    const x = R[o], y = R[o + 1], f = R[o + 2], hw = Math.max(R[o + 3], 6 / cam.s) / 2 + 4 / cam.s, hd = Math.max(R[o + 4], 6 / cam.s) / 2 + 4 / cam.s;
    const margin = (hw + hd) * cam.s + blur.padding + 4;
    glow.visible = Math.abs(x - cam.x) * cam.s <= app.screen.width / 2 + margin &&
      Math.abs(y - cam.y) * cam.s <= app.screen.height / 2 + margin;
    if (!glow.visible) return;
    glow.alpha = 0.55 + 0.35 * Math.sin(performance.now() / 260);
    if (outline && outline.x === x && outline.y === y && outline.f === f &&
        outline.hw === hw && outline.hd === hd && outline.scale === cam.s) return;
    outline = { x, y, f, hw, hd, scale: cam.s };
    glow.clear();
    const c = Math.cos(f), s = Math.sin(f), P = (u, v) => [x + c * u + s * v, y + s * u - c * v];
    const pts = [P(-hw, hd), P(hw, hd), P(hw, -hd), P(-hw, -hd)].flat();
    glow.poly(pts).stroke({ width: 7 / cam.s, color: 0xffd34d });
  }

  // ---------- hover tooltip
  const tip = document.createElement('div');
  tip.id = 'tip';
  tip.style.cssText = 'position:absolute;pointer-events:none;display:none;z-index:5;background:rgba(24,26,31,0.94);color:#ece6d8;border:1px solid rgba(255,255,255,0.12);border-radius:8px;padding:7px 9px;font:12px/1.35 system-ui,sans-serif;box-shadow:0 6px 20px rgba(0,0,0,0.4);max-width:260px';
  document.body.appendChild(tip);
  let hoverAt = null, lastHover = 0, hoverIdx = -1, dragging = false;
  app.canvas.addEventListener('pointerdown', () => { dragging = true; tip.style.display = 'none'; });
  window.addEventListener('pointerup', () => { dragging = false; });
  app.canvas.addEventListener('pointermove', (e) => { hoverAt = [e.clientX, e.clientY]; });
  app.canvas.addEventListener('pointerleave', () => { hoverAt = null; tip.style.display = 'none'; });
  function unitAt(cx, cy) {
    const { R, n, stride } = render(); if (!R) return -1;
    const r = app.canvas.getBoundingClientRect();
    const wx = (cx - r.left - world.position.x) / cam.s, wy = (cy - r.top - world.position.y) / cam.s;
    let best = -1, bd = 1e9;
    for (let i = 0; i < n; i++) {
      const o = i * stride;
      if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
      const dx = wx - R[o], dy = wy - R[o + 1], f = R[o + 2];
      const u = dx * Math.cos(f) + dy * Math.sin(f), v = dx * Math.sin(f) - dy * Math.cos(f);
      if (Math.abs(u) <= R[o + 3] / 2 + 5 / cam.s && Math.abs(v) <= Math.max(R[o + 4], 6 / cam.s) / 2 + 5 / cam.s) { const d = Math.hypot(dx, dy); if (d < bd) { bd = d; best = i; } }
    }
    return best;
  }
  const STATE = ['Steady', 'Shaken', 'Wavering', 'Routing', 'Rallying', 'Broken'];
  const STATE_COL = ['#9fd39a', '#f0b429', '#f08a29', '#e5604f', '#7cc47f', '#d0453a'];
  const ACTS = ['Idle', 'Moving', 'Firing', 'Charging', 'In melee', 'Pursuing', 'Evading', 'Milling', 'Fleeing', 'Lull', 'Rampage'];
  function hover() {
    if (!hoverAt || dragging || fly) { if (!hoverAt || dragging) tip.style.display = 'none'; return; }
    const now = performance.now();
    if (now - lastHover < 90) return;
    lastHover = now;
    const i = unitAt(hoverAt[0], hoverAt[1]);
    if (i < 0) { tip.style.display = 'none'; hoverIdx = -1; return; }
    const meta = getMeta(), e = meta.els[i], { R, stride } = render(), o = i * stride, C = getCol(i);
    const st = R[o + 6] | 0, men = Math.round(R[o + 16]), morale = Math.max(0, Math.min(1, R[o + 8])), coh = Math.max(0, Math.min(1, R[o + 13]));
    const bar = (v, col) => `<div style="height:5px;background:#2b2e34;border-radius:3px;overflow:hidden;margin:2px 0 4px"><i style="display:block;height:100%;width:${(v * 100).toFixed(0)}%;background:${col}"></i></div>`;
    tip.innerHTML = `<div style="display:flex;align-items:center;gap:6px;font-weight:650"><span style="width:11px;height:11px;border-radius:2px;background:${css(C.fill)};border:2px solid ${css(C.edge)}"></span>${e.name}</div>
      <div style="color:#a3a69f;margin:2px 0 4px">${e.type} · ${meta.cmds[e.cmd].name}</div>
      <div style="display:flex;justify-content:space-between;gap:10px"><span>${men.toLocaleString('en-GB')} / ${Math.round(e.men0).toLocaleString('en-GB')} men</span><b style="color:${STATE_COL[st] || '#ccc'}">${STATE[st] || ''}</b></div>
      <div style="color:#a3a69f">${ACTS[R[o + 12] | 0] || ''}</div>
      <div style="display:flex;justify-content:space-between;gap:10px"><span>Fired last tick</span><b>${firedLastTickLabel(R, o, stride)}</b></div>
      <div style="color:#a3a69f;font-size:11px;margin-top:3px">Morale</div>${bar(morale, '#e0ac4b')}<div style="color:#a3a69f;font-size:11px">Cohesion</div>${bar(coh, '#7fa6d8')}`;
    tip.style.display = 'block';
    const x = hoverAt[0] + 16, y = hoverAt[1] + 14, w = tip.offsetWidth, h = tip.offsetHeight;
    tip.style.left = Math.min(window.innerWidth - w - 8, x) + 'px'; tip.style.top = Math.min(window.innerHeight - h - 8, y) + 'px';
    hoverIdx = i;
  }

  // ---------- minimap
  const mm = document.createElement('canvas');
  mm.id = 'minimap';
  mm.style.cssText = 'position:absolute;right:8px;bottom:8px;border-radius:8px;border:1px solid rgba(255,255,255,0.14);box-shadow:0 6px 20px rgba(0,0,0,0.45);cursor:pointer;z-index:3;background:#1a1c20';
  document.body.appendChild(mm);
  const side = document.getElementById('side');
  let mmTerrain = null, mmBase = null, mmW = 0, mmH = 0, mmScale = 1, mmAt = 0, mmFor = null;
  let mmDpr = 0, mmView = null;
  function layoutMinimap(meta, dpr) {
    const maxW = 220, maxH = 160, k = Math.min(maxW / meta.width, maxH / meta.height);
    mmW = Math.round(meta.width * k); mmH = Math.round(meta.height * k); mmScale = k;
    mm.hidden = false;
    mm.width = mmW * dpr; mm.height = mmH * dpr; mm.style.width = mmW + 'px'; mm.style.height = mmH + 'px';
    // keep the side panel clear of the minimap
    if (side) side.style.maxHeight = `calc(100% - ${mmH + 82}px)`;
    // the base map: the rendered terrain, scaled down once
    mmBase = document.createElement('canvas'); mmBase.width = mm.width; mmBase.height = mm.height;
    mmTerrain = terrainLayer.children[0];
    const src = mmTerrain?.texture?.source?.resource;
    const g = mmBase.getContext('2d');
    if (src) { g.imageSmoothingQuality = 'high'; g.drawImage(src, 0, 0, mmBase.width, mmBase.height); }
    mmFor = meta; mmDpr = dpr; mmView = null;
  }
  function drawMinimap() {
    const meta = getMeta();
    if (!meta) { mm.hidden = true; mmFor = null; return; }
    const ratio = Math.min(2, window.devicePixelRatio || 1);
    if (mmFor !== meta || mmTerrain !== terrainLayer.children[0] || ratio !== mmDpr) layoutMinimap(meta, ratio);
    const now = performance.now(); if (mmView && now - mmAt < 200) return; mmAt = now;
    const { R, n, stride } = render();
    const vw = app.screen.width / cam.s, vh = app.screen.height / cam.s;
    // Motion interpolates into the same array, so comparing references can
    // leave stale markers. Keep a copy at the minimap's lower update rate.
    const length = R?.length || 0;
    if (mmView && mmView.x === cam.x && mmView.y === cam.y && mmView.vw === vw && mmView.vh === vh &&
        mmView.units.length === length && (!R || R.every((v, i) => v === mmView.units[i]))) return;
    if (mmView?.units.length !== length) mmView = { units: new Float32Array(length) };
    if (R) mmView.units.set(R);
    mmView.x = cam.x; mmView.y = cam.y; mmView.vw = vw; mmView.vh = vh;
    const dpr = mm.width / Math.max(1, mmW), g = mm.getContext('2d');
    g.setTransform(1, 0, 0, 1, 0, 0);
    if (mmBase) g.drawImage(mmBase, 0, 0); else { g.fillStyle = '#c8cd9c'; g.fillRect(0, 0, mm.width, mm.height); }
    g.setTransform(dpr * mmScale, 0, 0, dpr * mmScale, 0, 0);
    if (R) for (let i = 0; i < n; i++) {
      const o = i * stride;
      if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
      const C = getCol(i), s = Math.max(R[o + 3], 2.4 / mmScale), d = Math.max(R[o + 4], 2.4 / mmScale);
      g.save(); g.translate(R[o], R[o + 1]); g.rotate(R[o + 2]);
      g.fillStyle = css(C.fill); g.globalAlpha = R[o + 6] === 3 || R[o + 6] === 5 ? 0.45 : 1; g.fillRect(-s / 2, -d / 2, s, d);
      g.restore();
    }
    g.globalAlpha = 1;
    // the view
    g.strokeStyle = '#fff7d6'; g.lineWidth = 1.6 / mmScale; g.strokeRect(cam.x - vw / 2, cam.y - vh / 2, vw, vh);
    g.strokeStyle = 'rgba(0,0,0,0.5)'; g.lineWidth = 0.8 / mmScale; g.strokeRect(cam.x - vw / 2 - 1.6 / mmScale, cam.y - vh / 2 - 1.6 / mmScale, vw + 3.2 / mmScale, vh + 3.2 / mmScale);
  }
  let mmDrag = false;
  const mmGo = (e, ease) => {
    const r = mm.getBoundingClientRect(), x = (e.clientX - r.left) / mmScale, y = (e.clientY - r.top) / mmScale;
    if (ease) flyTo(x, y, cam.s, 350); else { fly = null; cam.x = x; cam.y = y; applyCam(); }
  };
  mm.addEventListener('pointerdown', (e) => { mmDrag = true; mmGo(e, true); e.stopPropagation(); });
  mm.addEventListener('pointermove', (e) => { if (mmDrag && (e.buttons & 1)) mmGo(e, false); });
  window.addEventListener('pointerup', () => { mmDrag = false; });

  // Ease before the scene is drawn so viewport culling uses the current camera.
  function frame() {
    if (app.canvas.ownerDocument.hidden) return;
    drawGlow(); hover(); drawMinimap();
  }
  const isPulsing = () => glow.visible && !app.canvas.ownerDocument.hidden;
  return { stepFly, frame, flyTo, unitAt, isPulsing, relayout: () => { mmFor = null; } };
}
