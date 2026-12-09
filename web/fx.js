// Battlefield effects: powder smoke that drifts with the wind, muzzle flashes, missile volleys, cavalry dust and
// trampled ground. Rendering only: everything is derived from the engine's render buffer (position, facing,
// action, target) and the scenario's wind; nothing here feeds back into the simulation.
//
// Particles live in one ParticleContainer with a capped pool, and age in simulated time, so smoke hangs still
// while the battle is paused and drifts faster at higher replay speeds.

const MAX_PUFFS = 3500;

function hash(a, b) {
  let h = (Math.imul(a | 0, 0x27d4eb2d) ^ Math.imul(b | 0, 0x165667b1)) >>> 0;
  h = Math.imul(h ^ (h >>> 15), 0x85ebca6b) >>> 0;
  return ((h ^ (h >>> 13)) >>> 0) / 4294967296;
}

export function createFx(PIXI, layers, meta, weather, els) {
  const { below, above } = layers;
  // soft puff texture
  const c = document.createElement('canvas'); c.width = c.height = 64;
  const g = c.getContext('2d'), gr = g.createRadialGradient(32, 32, 0, 32, 32, 32);
  gr.addColorStop(0, 'rgba(255,255,255,0.9)'); gr.addColorStop(0.45, 'rgba(255,255,255,0.5)'); gr.addColorStop(1, 'rgba(255,255,255,0)');
  g.fillStyle = gr; g.fillRect(0, 0, 64, 64);
  const puffTex = PIXI.Texture.from(c);
  const smokePC = new PIXI.ParticleContainer({ dynamicProperties: { position: true, vertex: true, color: true, rotation: false } });
  const dustPC = new PIXI.ParticleContainer({ dynamicProperties: { position: true, vertex: true, color: true, rotation: false } });
  const flashG = new PIXI.Graphics();
  // trampled ground: a low-resolution canvas over the whole map, darkened where bodies have fought and marched
  const tm = Math.max(4, Math.max(meta.width, meta.height) / 1600); // metres per trample pixel
  const tw = Math.ceil(meta.width / tm), th = Math.ceil(meta.height / tm);
  const tc = document.createElement('canvas'); tc.width = tw; tc.height = th;
  const tg = tc.getContext('2d');
  const trampleSrc = new PIXI.CanvasSource({ resource: tc, scaleMode: 'linear' });
  const trample = new PIXI.Sprite(new PIXI.Texture({ source: trampleSrc }));
  trample.scale.set(tm); trample.alpha = 0.55;
  below.addChild(trample, dustPC);
  above.addChild(smokePC, flashG);

  // wind: the engine's bearing is the direction the wind blows toward
  const wb = ((weather?.wind_bearing ?? 90) * Math.PI) / 180, ws = Math.min(6, weather?.wind_speed ?? 2);
  const wind = [Math.sin(wb) * ws, -Math.cos(wb) * ws];
  // what each element shoots: musket smoke, cannon smoke, or a missile volley (no smoke)
  const kindOf = els.map((e) => {
    const w = (e.wpn || []).join(' ');
    if (e.kind === 'Artillery' || e.kind === 'Engine') return /scorpion/.test(w) ? 'missile' : 'cannon';
    if (/musket|rifle|carbine|firelock|matchlock|pistol|wheellock/.test(w)) return 'musket';
    if (/bow|sling|javelin|pilum|axe/.test(w)) return 'missile';
    return 'none';
  });
  const cav = els.map((e) => e.kind === 'Cavalry' || e.kind === 'Chariot' || e.kind === 'Elephant');

  const pool = [], dpool = [];
  let lastT = null, frame = 0, trampleDirty = 0;
  const prev = new Map(); // element -> [x, y, t]
  const lastStamp = new Map(); // element -> where its trampled trail last ended

  function spawn(list, pc, cap, x, y, vx, vy, size, life, tint, a0, age = 0) {
    let p;
    if (list.length < cap) { p = new PIXI.Particle({ texture: puffTex, anchorX: 0.5, anchorY: 0.5 }); p._d = {}; list.push(p); pc.addParticle(p); }
    else { // recycle the oldest
      p = list.shift(); list.push(p);
    }
    p.x = x; p.y = y; p.tint = tint;
    // a particle born part-way through a long step starts with that much age (and drift) already
    Object.assign(p._d, { vx, vy, age: 0, life, s0: size, a0 });
    p.scaleX = p.scaleY = size / 64; p.alpha = a0;
    if (age > 0) stepOne(p, age, list === pool ? 3.2 : 2.0);
  }

  function stepOne(p, dt, grow) {
    const d = p._d;
    if (d.age >= d.life) { p.alpha = 0; return; }
    d.age += dt;
    const k = Math.min(1, d.age / d.life);
    p.x += d.vx * dt; p.y += d.vy * dt;
    const s = d.s0 * (1 + grow * Math.sqrt(k));
    p.scaleX = p.scaleY = s / 64;
    p.alpha = d.a0 * (1 - k) * (1 - k) * Math.min(1, d.age / 2 + 0.3);
  }
  function step(dt, list, grow) {
    for (const p of list) {
      const d = p._d;
      if (d.age >= d.life) { p.alpha = 0; continue; }
      d.age += dt;
      const k = Math.min(1, d.age / d.life);
      p.x += d.vx * dt; p.y += d.vy * dt;
      const s = d.s0 * (1 + grow * Math.sqrt(k));
      p.scaleX = p.scaleY = s / 64;
      p.alpha = d.a0 * (1 - k) * (1 - k) * Math.min(1, d.age / 2 + 0.3);
    }
  }

  // advance effects by the simulated time since the last call; R is the engine render buffer
  function update(R, n, stride, simT, cam, on) {
    frame++;
    flashG.clear();
    if (!on) { smokePC.visible = dustPC.visible = flashG.visible = false; lastT = simT; return; }
    smokePC.visible = dustPC.visible = flashG.visible = true;
    let dt = lastT === null ? 0 : simT - lastT;
    if (dt < 0 || dt > 120) dt = 0;
    lastT = simT;
    step(dt, pool, 3.2); step(dt, dpool, 2.0);
    const px = 1 / cam.s;
    for (let i = 0; i < n; i++) {
      const o = i * stride;
      if (R[o + 11] < 0.5 || R[o + 6] >= 6) continue;
      const x = R[o], y = R[o + 1], f = R[o + 2], w = R[o + 3], d = R[o + 4], act = R[o + 12], tgt = R[o + 25];
      const fx = Math.sin(f), fy = -Math.cos(f), rx = Math.cos(f), ry = Math.sin(f);
      const kind = kindOf[i];
      // ---- fire
      if (act === 2 && tgt >= 0 && kind !== 'none') {
        const t = tgt * stride, tx = R[t], ty = R[t + 1];
        if (kind === 'musket' || kind === 'cannon') {
          const big = kind === 'cannon';
          const rate = big ? 0.5 : Math.min(3, w / 40); // puffs per simulated second
          const nSp = dt > 0 ? Math.min(12, Math.floor(rate * dt + hash(i, frame))) : 0;
          for (let k = 0; k < nSp; k++) {
            const u = (hash(i * 7 + k, frame) - 0.5) * w, fwd = d / 2 + (big ? 6 : 2);
            spawn(pool, smokePC, MAX_PUFFS, x + rx * u + fx * fwd, y + ry * u + fy * fwd,
              wind[0] * 0.8 + fx * (big ? 3 : 1), wind[1] * 0.8 + fy * (big ? 3 : 1),
              Math.max(big ? 26 : 14, (big ? 9 : 5) * px), big ? 110 : 70, big ? 0xf2efe8 : 0xf6f4ee, big ? 0.75 : 0.6, hash(i * 3 + k, frame + 7) * dt);
          }
          // muzzle flashes: flickering sparks along the firing front
          const nF = big ? 1 : Math.max(1, Math.min(10, Math.round((w * cam.s) / 14)));
          for (let k = 0; k < nF; k++) {
            if (hash(i * 13 + k, frame) > (big ? 0.35 : 0.45)) continue;
            const u = (hash(i * 31 + k, (frame / 3) | 0) - 0.5) * w, fwd = d / 2 + (big ? 4 : 1);
            const r = Math.max(big ? 3.5 : 1.4, (big ? 2.2 : 1.1) * px);
            flashG.circle(x + rx * u + fx * fwd, y + ry * u + fy * fwd, r).fill({ color: 0xffd26a, alpha: 0.9 });
            flashG.circle(x + rx * u + fx * fwd, y + ry * u + fy * fwd, r * 2.2).fill({ color: 0xffa83a, alpha: 0.25 });
          }
        } else {
          // a volley: streaks travelling along a shallow arc from the shooters to the target
          const dx = tx - x, dy = ty - y, L = Math.hypot(dx, dy) || 1, nx = -dy / L, ny = dx / L, bow = Math.min(60, L * 0.18);
          const nS = Math.max(2, Math.min(7, Math.round((w * cam.s) / 18)));
          for (let k = 0; k < nS; k++) {
            const u = (hash(i * 17 + k, 3) - 0.5) * w * 0.8, sx = x + rx * u + fx * d / 2, sy = y + ry * u + fy * d / 2;
            const ph = (simT * 0.35 + hash(i, k)) % 1, ph2 = Math.max(0, ph - 0.05);
            const at = (q) => { const b = 4 * q * (1 - q) * bow; return [sx + (tx - sx) * q + nx * b, sy + (ty - sy) * q + ny * b]; };
            const a = at(ph2), b = at(ph);
            flashG.moveTo(a[0], a[1]).lineTo(b[0], b[1]);
          }
          flashG.stroke({ width: Math.max(0.6, 1.1 * px), color: 0x3a2a18, alpha: 0.75 });
        }
      }
      // ---- dust and trampling from moving horse, and from any melee
      const pv = prev.get(i);
      let sp = 0;
      if (pv && simT > pv[2]) sp = Math.hypot(x - pv[0], y - pv[1]) / (simT - pv[2]);
      if (!pv || simT - pv[2] > 4) prev.set(i, [x, y, simT]);
      const melee = act === 4;
      if (dt > 0 && ((cav[i] && sp > 2.2) || melee)) {
        const nD = Math.min(6, Math.floor((melee ? 0.3 : 0.6) * dt * Math.min(4, w / 30) + hash(i, frame + 1)));
        for (let k = 0; k < nD; k++) {
          const u = (hash(i * 5 + k, frame) - 0.5) * w;
          const back = melee ? 0 : -d / 2 - 4;
          spawn(dpool, dustPC, 1200, x + rx * u + fx * back, y + ry * u + fy * back, wind[0] * 0.5, wind[1] * 0.5, Math.max(melee ? 14 : 20, 6 * px), 40, 0xc9ae80, 0.4, hash(i * 9 + k, frame) * dt);
        }
      }
      // trampled ground: a soft trail along the path a body has marched, darker where it has fought
      if (dt > 0) {
        const ls = lastStamp.get(i);
        if (!ls) lastStamp.set(i, [x, y]);
        else {
          const moved = Math.hypot(x - ls[0], y - ls[1]);
          if (melee) {
            const r = Math.max(1, (Math.max(w, d) / 2 + 6) / tm), a = Math.min(0.06, 0.004 * dt);
            const gr = tg.createRadialGradient(x / tm, y / tm, 0, x / tm, y / tm, r);
            gr.addColorStop(0, `rgba(90,68,40,${a})`); gr.addColorStop(1, 'rgba(90,68,40,0)');
            tg.fillStyle = gr; tg.fillRect(x / tm - r, y / tm - r, 2 * r, 2 * r); trampleDirty++;
          }
          // only horse churns a visible track; marching foot leaves none at this scale
          if (cav[i] && moved > Math.max(8, tm * 2)) {
            tg.lineCap = 'round'; tg.strokeStyle = `rgba(110,88,58,${cav[i] ? 0.055 : 0.02})`; tg.lineWidth = Math.max(1, (Math.min(w, 120) * 0.8) / tm);
            tg.beginPath(); tg.moveTo(ls[0] / tm, ls[1] / tm); tg.lineTo(x / tm, y / tm); tg.stroke();
            ls[0] = x; ls[1] = y; trampleDirty++;
          }
        }
      }
    }
    if (trampleDirty && frame % 10 === 0) { trampleSrc.update(); trampleDirty = 0; }
    smokePC.update(); dustPC.update();
  }

  function reset() {
    tg.clearRect(0, 0, tw, th); trampleSrc.update();
    for (const p of pool) p.alpha = 0;
    for (const p of dpool) p.alpha = 0;
    lastT = null; prev.clear(); lastStamp.clear();
  }
  function destroy() { for (const ch of [trample, dustPC, smokePC, flashG]) { ch.parent?.removeChild(ch); ch.destroy(); } }
  return { update, reset, destroy, stats: () => ({ smoke: pool.length, dust: dpool.length }) };
}
