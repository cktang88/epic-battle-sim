// Mid-zoom ranks: between the formation-block view and the full soldier figures, each block is overlaid
// with a thinned sample of its real soldier positions (the engine's dots) as small light ticks facing the
// front, so a body reads as dense ranks of men. Rendering only.

export function createRanks(PIXI, layer) {
  const c = document.createElement('canvas'); c.width = 8; c.height = 4;
  const g = c.getContext('2d'); g.fillStyle = '#fff'; g.beginPath(); g.ellipse(4, 2, 3.6, 1.6, 0, 0, Math.PI * 2); g.fill();
  const tex = PIXI.Texture.from(c);
  const pc = new PIXI.ParticleContainer({ dynamicProperties: { position: true, rotation: true, color: true, vertex: true } });
  layer.addChild(pc);
  const pool = [];
  const bgr = (c) => ((c & 255) << 16) | (c & 0xff00) | ((c >> 16) & 255);
  const mix = (a, b, t) => {
    const ar = (a >> 16) & 255, ag = (a >> 8) & 255, ab = a & 255, br = (b >> 16) & 255, bg = (b >> 8) & 255, bb = b & 255;
    return (Math.round(ar + (br - ar) * t) << 16) | (Math.round(ag + (bg - ag) * t) << 8) | Math.round(ab + (bb - ab) * t);
  };

  // D: dots (x, y, facing, side, flags, reach); E: element per dot; cols(i): unit colours; s: zoom (px/m)
  function update(on, D, E, dn, cols, s) {
    if (!on || !dn) { pc.visible = false; return; }
    pc.visible = true;
    // keep about one tick per 2.2 px of ground; ticks ~2 px wide
    const keep = Math.max(1, Math.round(Math.pow(2.0 / s, 2)));
    const want = Math.ceil(dn / keep);
    while (pool.length < want) { const p = new PIXI.Particle({ texture: tex, anchorX: 0.5, anchorY: 0.5 }); pool.push(p); }
    if (pc.particleChildren.length !== want) { pc.particleChildren.length = 0; for (let k = 0; k < want; k++) pc.particleChildren.push(pool[k]); }
    const sc = 3.2 / s / 8;
    let j = 0;
    for (let k = 0; k < dn && j < want; k += keep, j++) {
      const p = pool[j], o = k * 6, C = cols(E[k] | 0);
      p.x = D[o]; p.y = D[o + 1]; p.rotation = D[o + 2];
      p.scaleX = sc; p.scaleY = sc;
      const st = (D[o + 4] | 0) & 15;
      p.tint = bgr(C ? mix(C.fill, 0xffffff, st === 3 || st === 5 ? 0.35 : 0.78) : 0xdddddd);
      p.alpha = 0.95;
    }
    for (; j < want; j++) pool[j].alpha = 0;
    pc.update();
  }
  return { update };
}
