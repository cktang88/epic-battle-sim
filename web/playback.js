// The world uses fixed ticks. Rust's advance(seconds) rounds *up*, so only
// consume complete ticks and retain the fractional time across display frames.
export class PlaybackClock {
  constructor(dt) {
    this.dt = dt;
    this.pending = 0;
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
    return ticks;
  }
}
