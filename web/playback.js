// The world uses fixed ticks. Rust's advance(seconds) rounds *up*, so only
// consume complete ticks and retain the fractional time across display frames.
export class PlaybackClock {
  constructor(dt) {
    this.dt = dt;
    this.pending = 0;
    this.previous = null;
  }

  accrue(elapsedMS, speed) {
    // Bound catch-up after a pause, hidden tab or overload. Never skip a
    // simulation tick, even when the requested speed exceeds throughput.
    const seconds = Math.max(0, Math.min(250, elapsedMS)) * speed / 1000;
    this.pending = Math.min(this.pending + seconds, Math.max(this.dt, 120));
  }

  take() {
    const ticks = Math.floor(this.pending / this.dt + 1e-9);
    this.pending = Math.max(0, this.pending - ticks * this.dt);
    // Once the pending time is spent, finish this transition even if the
    // worker needs another frame to reply. Reusing the old pair would rewind.
    if (ticks) this.previous = null;
    return ticks;
  }

  received(before, frame, playing) {
    if (!playing || frame.trail) this.previous = null;
    else if (before.t !== frame.t) {
      this.previous = frame.t - before.t === this.dt ? before : null;
    }
    // Same-time inspection or zoom updates keep the current motion phase.
  }
}

// Render a fraction of the way between two *completed* ticks. Never predict
// through a collision or write back to either authoritative state. Coordinates
// and bearing are the only continuous fields shared by all three buffers.
function pose(out, now, prev, at, before, fraction) {
  for (let d = 0; d < 2; d++) {
    const start = prev[before + d];
    out[at + d] = start + (now[at + d] - start) * fraction;
  }
  const start = prev[before + 2];
  let angle = now[at + 2] - start;
  if (angle > Math.PI) angle -= 2 * Math.PI;
  if (angle < -Math.PI) angle += 2 * Math.PI;
  out[at + 2] = start + angle * fraction;
}

export class Motion {
  sample(prev, now, fraction, stride, cellStride) {
    if (!prev || fraction >= 1) return now;
    // Reuse the presentation buffers. A skip, regrouping or casualty must
    // never send a figure sliding from one unit to another.
    for (const name of ['R', 'L', 'D']) {
      const data = now[name];
      if (!data) { this[name] = null; continue; }
      if (this[name]?.length !== data.length) this[name] = new Float32Array(data.length);
      this[name].set(data);
    }
    this.E = now.E;
    this.t = prev.t + fraction * (now.t - prev.t);
    for (let i = 0; i < now.R.length; i += stride) {
      if (prev.R[i + 11] && now.R[i + 11]) pose(this.R, now.R, prev.R, i, i, fraction);
    }
    for (let i = 0; i < now.L.length; i += cellStride) {
      if (now.L[i + 7] && prev.L[i + 7] && now.L[i + 5] === prev.L[i + 5] && now.L[i + 6] === prev.L[i + 6]) {
        pose(this.L, now.L, prev.L, i, i, fraction);
      }
    }
    // Dots are packed in owner order. Match whole runs so that casualties
    // in one unit do not interrupt the smooth motion of every unit after it.
    if (now.E && prev.E) {
      for (let i = 0, j = 0; i < now.E.length && j < prev.E.length;) {
        const owner = now.E[i], start = i;
        while (i < now.E.length && now.E[i] === owner) i++;
        while (j < prev.E.length && prev.E[j] < owner) j++;
        const oldStart = j;
        while (j < prev.E.length && prev.E[j] === owner) j++;
        if (j - oldStart !== i - start) continue;
        for (let k = 0; k < i - start; k++) {
          pose(this.D, now.D, prev.D, 6 * (start + k), 6 * (oldStart + k), fraction);
        }
      }
    }
    return this;
  }
}
