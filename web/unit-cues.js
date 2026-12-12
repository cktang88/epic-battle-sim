// Record adjacent front segments and standards together. The two Graphics
// layers keep their original order relative to the soldiers and effects.
export function createUnitCues(unitG, symG, px, close) {
  let edge = null, palette = null;
  const triangles = [], bounds = [];

  function strokeFront() {
    if (edge === null) return;
    unitG.stroke({ width: (close ? 0.8 : 1.4) * px, color: edge, alpha: 0.85 });
    edge = null;
  }

  function front(color, x0, y0, x1, y1) {
    if (color !== edge) strokeFront();
    edge = color;
    unitG.moveTo(x0, y0).lineTo(x1, y1);
  }

  function finishStandards() {
    if (!triangles.length) return;
    symG.stroke({ width: px, color: palette.edge, alpha: 0.9 });
    for (const points of triangles) symG.poly(points);
    symG.fill({ color: palette.light ?? palette.fill, alpha: 0.95 })
      .stroke({ width: 0.6 * px, color: palette.edge, alpha: 0.9 });
    triangles.length = bounds.length = 0;
  }

  function standard(colors, x, y, sin, cos) {
    const ax = x + sin * (7 * px), ay = y - cos * (7 * px);
    const bx = x + cos * (4.5 * px) + sin * (5.5 * px), by = y + sin * (4.5 * px) - cos * (5.5 * px);
    // The third corner lies on the pole. Allow two screen pixels per
    // standard for its stroke and antialiasing. Only disjoint standards
    // can share a pass for poles, then fills, then outlines.
    const left = Math.min(x, ax, bx), right = Math.max(x, ax, bx);
    const top = Math.min(y, ay, by), bottom = Math.max(y, ay, by);
    if (colors !== palette || triangles.length === 64) finishStandards();
    for (let i = 0; i < bounds.length; i += 4) {
      if (right >= bounds[i] && left <= bounds[i + 1] && bottom >= bounds[i + 2] && top <= bounds[i + 3]) {
        finishStandards();
        break;
      }
    }
    palette = colors;
    const gap = 4 * px;
    bounds.push(left - gap, right + gap, top - gap, bottom + gap);
    symG.moveTo(x, y).lineTo(ax, ay);
    triangles.push([ax, ay, bx, by, x + sin * (4 * px), y - cos * (4 * px)]);
  }

  function flush() {
    strokeFront();
    finishStandards();
  }

  return { front, standard, flush };
}
