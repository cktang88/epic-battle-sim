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
      // A near-threshold display interval can deliver two ticks together
      // followed by none. Keep a pair for short batches, snap after stalls.
      const span = frame.t - before.t;
      this.previous = span > 0 && span <= 3 * this.dt && span % this.dt === 0 ? before : null;
    }
    // Same-time inspection or zoom updates keep the current motion phase.
  }

  // Stay one tick behind the clock regardless of the last request size.
  // Waiting for a worker can spend the whole delay. Stop at the latest pose.
  fraction(t) {
    if (!this.previous) return 1;
    return Math.min(1, 1 + (this.pending - this.dt) / (t - this.previous.t));
  }
}

// Render a fraction of the way between two completed snapshots. Never predict
// through a collision or write back to either authoritative state. Coordinates
// and bearing are the only continuous fields shared by all three buffers.
function pose(out, now, prev, at, before, fraction) {
  const x = prev[before], y = prev[before + 1];
  out[at] = x + (now[at] - x) * fraction;
  out[at + 1] = y + (now[at + 1] - y) * fraction;
  const start = prev[before + 2];
  let angle = now[at + 2] - start;
  if (angle > Math.PI) angle -= 2 * Math.PI;
  if (angle < -Math.PI) angle += 2 * Math.PI;
  out[at + 2] = start + angle * fraction;
}

// render_with_indices in dots.rs emits sorted owner IDs. Skip blocks of
// equal IDs before checking the tail of each run one figure at a time.
function runEnd(owners, start) {
  const owner = owners[start];
  let end = start + 1;
  while (end + 15 < owners.length && owners[end + 15] === owner) end += 16;
  while (end < owners.length && owners[end] === owner) end++;
  return end;
}

export class Motion {
  // figureStep is 0 for hidden figures, 1 for all figures or the same global
  // sampling interval used to draw ranks. Unsampled slots retain now's pose.
  sample(prev, now, fraction, stride, cellStride, figureStep = 1) {
    if (!figureStep || !now.D) this.D = this.E = null;
    if (!prev || fraction >= 1) return now;
    // Reuse the presentation buffers. A skip, regrouping or casualty must
    // never send a figure sliding from one unit to another.
    for (const name of ['R', 'L', 'D']) {
      if (name === 'D' && !figureStep) continue;
      const data = now[name];
      if (!data) { this[name] = null; continue; }
      if (this[name]?.length !== data.length) {
        // Casualties change the packed length frequently. Keep the backing
        // store and expose exactly the live prefix, including after regrowth.
        const buffer = this[name]?.buffer;
        this[name] = buffer && buffer.byteLength >= data.byteLength
          ? new Float32Array(buffer, 0, data.length) : new Float32Array(data.length);
      }
      this[name].set(data);
    }
    this.E = this.D ? now.E : null;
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
    if (this.E && prev.E) {
      for (let i = 0, j = 0; i < now.E.length && j < prev.E.length;) {
        const owner = now.E[i], start = i;
        i = runEnd(now.E, i);
        while (j < prev.E.length && prev.E[j] < owner) j = runEnd(prev.E, j);
        const oldStart = j;
        if (prev.E[j] === owner) j = runEnd(prev.E, j);
        if (j - oldStart !== i - start) continue;
        if (figureStep === 1) {
          for (let k = 0; k < i - start; k++) {
            pose(this.D, now.D, prev.D, 6 * (start + k), 6 * (oldStart + k), fraction);
          }
        } else {
          // Align to the full packed array, even when a preceding owner lost
          // figures or the first rank tick falls partway through this run.
          const first = Math.ceil(start / figureStep) * figureStep;
          for (let k = first; k < i; k += figureStep) {
            pose(this.D, now.D, prev.D, 6 * k, 6 * (oldStart + k - start), fraction);
          }
        }
      }
    }
    return this;
  }
}
