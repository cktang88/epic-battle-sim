// Measure the worker and the display thread independently. They run in
// parallel, and app.render() returns before the GPU finishes its work.
export class PlaybackStats {
  reset() {
    this.since = this.start = null;
    this.clearSamples();
  }

  clearSamples() {
    this.sim = this.response = this.scene = this.submit = 0;
    this.requests = this.scenes = this.renders = 0;
  }

  constructor() { this.reset(); }

  tick(now, t) {
    if (this.start === null) {
      this.since = this.start = now;
      this.t = t;
      return;
    }
    const elapsed = now - this.start;
    if (elapsed < 1000) return;
    const result = {
      fps: this.renders * 1000 / elapsed,
      speed: (t - this.t) * 1000 / elapsed,
      simMs: this.requests ? this.sim / this.requests : null,
      responseMs: this.requests ? this.response / this.requests : null,
      sceneMs: this.scenes ? this.scene / this.scenes : null,
      submitMs: this.renders ? this.submit / this.renders : null,
    };
    this.clearSamples();
    this.start = now;
    this.t = t;
    return result;
  }

  delivered(sim, start, end) {
    // Count requests spanning two reporting windows, but discard requests
    // that started before a pause, speed change, reload or tab suspension.
    if (this.since === null || start < this.since) return;
    this.sim += sim;
    this.response += end - start;
    this.requests++;
  }

  prepared(ms) { this.scene += ms; this.scenes++; }
  presented(ms) { this.submit += ms; this.renders++; }
}

export function describeStats(reading) {
  const ms = value => value === null ? '—' : value.toFixed(1) + ' ms';
  return [
    Math.round(reading.fps) + ' FPS · ' + reading.speed.toFixed(1) + '× actual',
    'Simulation ' + ms(reading.simMs) + ' · Round trip ' + ms(reading.responseMs),
    'Scene ' + ms(reading.sceneMs) + ' · Pixi submit ' + ms(reading.submitMs),
  ].join('\n');
}
