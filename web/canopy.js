// Top-down broadleaf crowns. Bake a small set of height fields once, including
// their shadows, then stamp the static terrain. Nothing here runs in Pixi's
// animation loop. Sizes halve to avoid sampling individual leaves at map scale.
const SIZE = 96, COUNT = 24, CENTRE = 39, RADIUS = 32;
const levels = new Map();

function crown(g, slot) {
  let seed = Math.imul(slot + 11, 0x9e3779b1);
  const random = () => {
    seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5;
    return (seed >>> 0) / 4294967296;
  };
  const image = g.createImageData(SIZE, SIZE), height = new Float32Array(SIZE * SIZE);
  const shadow = new Float32Array(height.length);
  const aspect = 0.78 + 0.26 * random(), angle = 2 * Math.PI * random();
  const ca = Math.cos(angle), sa = Math.sin(angle);
  // Branches carry bunches of leaves at different heights. The highest
  // visible surface wins, including along the broken outline of the crown.
  const branches = 10 + Math.floor(6 * random());
  for (let b = 0; b < branches; b++) {
    const a = b * 2.39996 + angle;
    const d = Math.sqrt(b / branches) * (0.52 + 0.23 * random());
    const bx = d * Math.cos(a), by = d * Math.sin(a);
    const top = 0.86 - 0.48 * d * d + 0.18 * random();
    for (let n = 0; n < 36; n++) {
      const theta = 2 * Math.PI * random(), spread = Math.sqrt(random()) * 0.29;
      const u = bx + spread * Math.cos(theta), v = (by + spread * Math.sin(theta)) * aspect;
      const x = CENTRE + RADIUS * (u * ca - v * sa), y = CENTRE + RADIUS * (v * ca + u * sa);
      const radius = RADIUS * (0.055 + 0.13 * random());
      const z = RADIUS * (top - 0.46 * spread - 0.09 * random());
      for (let j = Math.max(0, Math.ceil(y - radius)); j <= y + radius; j++) {
        for (let i = Math.max(0, Math.ceil(x - radius)); i <= x + radius; i++) {
          const r2 = radius * radius - (x - i) ** 2 - (y - j) ** 2;
          if (r2 <= 0) continue;
          const k = j * SIZE + i;
          height[k] = Math.max(height[k], z + Math.sqrt(r2) * 0.72 + random() * 1.5);
        }
      }
    }
  }
  // Sun from map northwest, matching the roof and terrain lighting.
  for (let k = 0; k < height.length; k++) {
    if (!height[k]) continue;
    const d = Math.round(height[k] * 0.46);
    shadow[k + d * (SIZE + 1)] = 1;
  }
  // Small box blur softens the shadow as it reaches the ground.
  for (const stride of [1, SIZE]) {
    const src = shadow.slice();
    for (let k = stride * 2; k < src.length - stride * 2; k++)
      shadow[k] = (src[k - 2 * stride] + 2 * src[k - stride] + 3 * src[k] + 2 * src[k + stride] + src[k + 2 * stride]) / 9;
  }
  const warm = random(), tone = 0.87 + 0.25 * random();
  const pixels = image.data;
  for (let k = 0; k < height.length; k++) {
    const z = height[k], p = 4 * k;
    if (!z) {
      pixels[p] = 23; pixels[p + 1] = 31; pixels[p + 2] = 20; pixels[p + 3] = 109 * shadow[k];
      continue;
    }
    // Direct light, occlusion by taller neighbouring branches and fine
    // mottling. A cooler shadow palette keeps overlapping crowns legible.
    const slope = z - (height[k - 1] + height[k - SIZE]) * 0.5;
    let occlusion = 0;
    for (const d of [2, 5, 9, 14]) {
      if (k < (SIZE + 1) * d) break;
      occlusion = Math.max(occlusion, height[k - (SIZE + 1) * d] - z - d * 0.8);
    }
    const grain = random() - 0.5;
    const light = Math.max(0, (z - 13) * 0.037 + Math.min(2, slope) * 0.14 - occlusion * 0.115 + 0.29 * grain);
    const lit = light * tone;
    pixels[p] = 29 + (77 + 33 * warm) * lit;
    pixels[p + 1] = 48 + (95 + 13 * warm) * lit;
    pixels[p + 2] = 31 + (49 - 14 * warm) * lit;
    pixels[p + 3] = 255;
  }
  g.putImageData(image, slot * SIZE, 0);
}

function sheet(size) {
  if (levels.has(size)) return levels.get(size);
  const cv = document.createElement('canvas');
  cv.width = size * COUNT; cv.height = size;
  const g = cv.getContext('2d');
  if (size === SIZE) {
    for (let n = 0; n < COUNT; n++) crown(g, n);
  } else {
    g.drawImage(sheet(size * 2), 0, 0, cv.width, size);
  }
  levels.set(size, cv);
  return cv;
}

// px is metres per pixel. The caller supplies a stable world-space seed,
// so overlapping tiles and zoom levels agree on each tree's identity.
export function canopyPainter(g, px, radius) {
  let size = SIZE;
  while (size > 12 && size / 2 >= 3 * radius / px) size /= 2;
  const cv = sheet(size);
  return (x, y, r, seed) => {
    const offset = CENTRE * r / RADIUS, extent = SIZE * r / RADIUS;
    g.drawImage(cv, Math.floor(seed * COUNT) * size, 0, size, size,
      x - offset, y - offset, extent, extent);
  };
}
