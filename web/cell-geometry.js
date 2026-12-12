// Zoom in screen pixels per metre. The texture's outer edge is a soft halo.
export const Z_MID = 0.42, Z_CLOSE = 1.3;
export const BLOB_SIZE = 64, BLOB_CORE = 40;

// Fade only the extra size, even when individual figures are hidden.
function overviewFade(zoom) {
  const t = Math.max(0, Math.min(1, (Z_CLOSE - zoom) / (Z_CLOSE - Z_MID)));
  return t * t * (3 - 2 * t);
}

// At deployment, before the lattice's first tick, draw the formation box.
// Retain the overview bounds for label clearance as its visible padding fades.
export function fallbackGeometry(zoom) {
  const fade = overviewFade(zoom);
  return (w, d, out = {}) => {
    const width = w * zoom, depth = d * zoom;
    out.boundsWidth = Math.max(width, 4);
    out.boundsDepth = Math.max(depth, width >= 14 ? 6.5 : 4.2);
    out.widthPx = width + fade * (out.boundsWidth - width);
    out.depthPx = depth + fade * (out.boundsDepth - depth);
    return out;
  };
}

export function cellGeometry(zoom) {
  const fade = overviewFade(zoom);
  const pad = 3 * fade / zoom, floor = 2.5 / zoom;
  return (cw, cd, out = {}) => {
    const scaleX = (cw + pad) / BLOB_CORE;
    const scaleY = (cd + pad + fade * Math.max(0, floor - cd)) / BLOB_CORE;
    // Sum of the texture's half-extents bounds its corners at every rotation.
    const radius = (BLOB_SIZE / 2) * (scaleX + scaleY);
    out.scaleX = scaleX;
    out.scaleY = scaleY;
    out.radius = radius;
    out.front = cd / 2;
    return out;
  };
}
