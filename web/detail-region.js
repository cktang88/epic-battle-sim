// Return a new terrain tile only when the visible map needs one.
export function detailRegion(cam, screen, map, want, current, force = false) {
  const vw = screen.width / cam.s, vh = screen.height / cam.s;
  const vx0 = Math.max(0, cam.x - vw / 2), vy0 = Math.max(0, cam.y - vh / 2);
  const vx1 = Math.min(map.width, cam.x + vw / 2), vy1 = Math.min(map.height, cam.y + vh / 2);
  if (vx1 <= vx0 || vy1 <= vy0) return null;

  const x0 = Math.max(0, cam.x - vw * 0.7), y0 = Math.max(0, cam.y - vh * 0.7);
  const x1 = Math.min(map.width, cam.x + vw * 0.7), y1 = Math.min(map.height, cam.y + vh * 0.7);
  const w = x1 - x0, h = y1 - y0;
  // renderTerrain rounds both axes up. Fit whole pixels inside the limits
  // and guard against a floating-point round trip adding one extra pixel.
  const maxPx = 8e6, maxSide = 8192, safe = 1 - Number.EPSILON;
  let R = Math.min(want, 10, maxSide * safe / Math.max(w, h));
  if (Math.ceil(w * R) * Math.ceil(h * R) > maxPx) {
    const cap = Math.sqrt(maxPx / (w * h));
    R = Math.min(Math.floor(w * cap) / w, Math.floor(h * cap) / h) * safe;
  }
  // Compare with what can actually be drawn, even on a large high-DPI screen.
  if (!force && current && current.x0 <= vx0 && current.y0 <= vy0 &&
      current.x1 >= vx1 && current.y1 >= vy1 && current.R > R * 0.7) return null;
  return { x0, y0, x1, y1, R };
}
