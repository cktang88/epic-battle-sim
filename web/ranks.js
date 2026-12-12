// Mid-zoom ranks: between the formation-block view and the full soldier figures, each block is overlaid
// with a thinned sample of its real soldier positions (the engine's dots) as small light ticks facing the
// front, so a body reads as dense ranks of men. Rendering only.

// Each container uses a prefix of its particle pool. A few entering or leaving
// the viewport should only change the tail, even with tens of thousands visible.
export function updateParticles(pc, pool, count, fixedStaticAttributes = false) {
  const children = pc.particleChildren, before = children.length;
  if (before > count) children.length = count;
  for (let i = before; i < count; i++) children.push(pool[i]);
  // Pixi streams the dynamic attributes every draw. Ranks and cells keep
  // the same UVs per slot, so their static buffer only needs to grow.
  if (!fixedStaticAttributes || count > before) pc.update();
}

// Use the same packed slots for interpolated motion and rank ticks.
export function rankStep(s) {
  return Math.max(1, Math.round(Math.pow(2.0 / s, 2)));
}

export function createRanks(PIXI, layer) {
  const c = document.createElement('canvas'); c.width = 8; c.height = 4;
  const g = c.getContext('2d'); g.fillStyle = '#fff'; g.beginPath(); g.ellipse(4, 2, 3.6, 1.6, 0, 0, Math.PI * 2); g.fill();
  const tex = PIXI.Texture.from(c);
  const pc = new PIXI.ParticleContainer({ dynamicProperties: { position: true, rotation: true, color: true, vertex: true } });
  layer.addChild(pc);
  const pool = [];

  // D: dots (x, y, facing, side, flags, reach); E: element per dot; cols(i): unit colours; s: zoom (px/m)
  function update(on, D, E, dn, cols, s, bounds) {
    if (!on || !dn) { pc.visible = false; return; }
    pc.visible = true;
    // keep about one tick per 2.2 px of ground; ticks ~2 px wide
    const keep = rankStep(s);
    const sc = 3.2 / s / 8;
    let j = 0;
    // Sample first so a pan never changes which men represent their ranks.
    for (let k = 0; k < dn; k += keep) {
      const o = k * 6, x = D[o], y = D[o + 1];
      if (x < bounds.left || x > bounds.right || y < bounds.top || y > bounds.bottom) continue;
      const p = pool[j] || (pool[j] = new PIXI.Particle({ texture: tex, anchorX: 0.5, anchorY: 0.5 }));
      j++;
      p.x = x; p.y = y; p.rotation = D[o + 2];
      p.scaleX = sc; p.scaleY = sc;
      const C = cols(E[k] | 0), st = (D[o + 4] | 0) & 15;
      p.tint = C ? (st === 3 || st === 5 ? C.rankRouting : C.rank) : 0xdddddd;
      p.alpha = 0.95;
    }
    updateParticles(pc, pool, j, true);
  }
  return { update };
}
