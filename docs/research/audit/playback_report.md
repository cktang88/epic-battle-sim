# Playback at 60× and 100×

**The limiting work changes with zoom and graphics hardware.** At 100×, the opening of Waterloo used
3.02 ms of worker time per virtual display frame at overview and 7.47 ms at close zoom. Of that,
the WASM ticks took 2.85 and 6.55 ms respectively. On the main thread, building the front lines and
flags alone previously took 4.73 ms at a 1920 × 1080 overview. Batching cut that to 2.31 ms in a
separate CPU test. The display thread and worker overlap. Adding their times would overstate the cost.

The Cloud machine uses software graphics. It can verify the rendering paths, but these measurements
cannot establish a frame rate or the faster backend on Apple silicon.

## On a Mac

The viewer requests WebGPU in a secure context when the browser exposes it. Both WebGPU and WebGL
can use the M2 GPU. The Rust battle and figure simulation still runs on the CPU in WebAssembly.
[Safari 26](https://webkit.org/blog/17333/webkit-features-in-safari-26-0/) added WebGPU, and
[Chrome supports it on macOS](https://developer.chrome.com/docs/web-platform/webgpu/overview).
Use HTTPS or localhost for [secure-context APIs](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API).

The bundled PixiJS 8.10.2 can choose WebGL when no WebGPU adapter is available. If initialization fails
after a successful WebGPU probe, the viewer starts a fresh WebGL application when the browser supports
WebGL. A high-performance power preference is a hint. The API name alone cannot establish that a
hardware adapter was used.
[Pixi recommends WebGL for production](https://pixijs.com/8.x/guides/components/renderers) and
warns about browser differences with WebGPU. The viewer allows a strict WebGL override for comparison.

1. [Start the viewer](../../../README.md#web-viewer) and open `/web/?s=waterloo` in one foreground
   tab. Open **Settings**, confirm **Pixi renderer** says **WebGPU** and leave the panel open during
   each run. Closing it stops the meter.
2. Set **Seed** to 1, enable **Soldier figures**, choose a **Figure budget** of 80,000 and set
   **Resolution** to **Device**. Keep the browser, window size and other settings the same.
3. Click **Restart scenario**, wait for 11:00, then choose **Fit**, **60×** and **Play**. Leave
   the camera still. After warm-up, record the one-second **FPS** and **× actual** readings from
   about 11:05 to 11:15 on the battle clock. Restart and repeat at **100×**.
4. In the same tab open `/web/?s=waterloo&renderer=webgl`, reopen **Settings** and verify **WebGL**.
   Repeat both speeds. If both URLs showed WebGL, the comparison is inconclusive. Otherwise compare
   median readings at each speed and repeat in reverse renderer order.
5. If the worker keeps up and draws are slow, compare **Resolution → 1×**. At device scale 2, this
   reduces the canvas pixel count by 75% at the cost of sharpness. A large gain points toward pixel
   work. If the worker falls behind at close zoom, try a smaller figure budget and restart the scenario.

FPS counts Pixi submissions. Actual speed divides completed simulation seconds by elapsed real time.
Simulation measures the WASM ticks per request. Round trip includes those ticks, packing, delivery
and scheduling. Scene measures preparation per draw. Pixi submit measures CPU time inside
`app.render()`. GPU completion and compositing happen outside this measurement.

## Matched engine timing

Linux Cloud, four available CPU cores, Node 24.22.3, release WASM. The reference was the build
at `b5f8e42`, before the playback work. Each build used the same 80-unit, 76,000-figure synthetic
deployment, fixed steps, render exports, event reads and summaries. Measurements are medians of
four warmed runs per speed, each covering 60 virtual display frames. The runs use separate Node
processes and reverse the build order. No browser, worker, canvas or GPU was involved.

| Playback | Reference | Updated | Throughput |
|---|---:|---:|---:|
| 60× | 270.56 ms | 161.79 ms | 1.67× |
| 100× | 441.76 ms | 300.48 ms | 1.47× |

At each speed SHA-256 matched across the two builds for all event batches, the two summaries and the
final unit, cell, figure, owner and fallen buffers. Final WASM memory was 13.75 MiB versus 15.625 MiB.
The process memory ranges overlapped. This is a comparison of engine and packing throughput.
The 60× and 100× settings specify simulated seconds per real second.

```sh
node scripts/analysis/wasm_boundary.mjs --matched web/battlesim.wasm /path/to/reference.wasm
```

## Worker timing

The [lightweight benchmarks](../../../README.md#lightweight-playback-checks) run the actual module worker.
The first 60 or 100 simulated seconds need 30 or 50 requests with a two-second tick. Each row below
reports independent medians across five runs. The first two time columns divide the work by all 60
virtual frames, including frames with no request. The last column is the median of each run's 95th
percentile request latency. Measurements exclude rendering and sleeping.

| Scene | Speed | View | WASM ticks per frame | Round trip per frame | p95 per request |
|---|---:|---|---:|---:|---:|
| Waterloo, 344 units | 60× | Overview | 1.96 ms | 2.25 ms | 7.65 ms |
| Waterloo | 60× | Close | 3.72 ms | 5.70 ms | 14.55 ms |
| Waterloo | 100× | Overview | 2.85 ms | 3.02 ms | 5.77 ms |
| Waterloo | 100× | Close | 6.55 ms | 7.47 ms | 12.36 ms |
| Synthetic contact, 80 units | 60× | Overview | 1.06 ms | 1.34 ms | 9.52 ms |
| Synthetic contact | 60× | Close | 2.53 ms | 3.17 ms | 7.45 ms |
| Synthetic contact | 100× | Overview | 0.92 ms | 1.05 ms | 1.60 ms |
| Synthetic contact | 100× | Close | 4.07 ms | 4.87 ms | 7.27 ms |

Waterloo's opening had no melee. The contact case starts two lines 12 m apart, with 65 units in
melee and 402 fallen markers after 100 s. Peak Node process RSS including the worker ranged from
200 to 216 MiB for Waterloo and from 162 to 181 MiB for contact. At 60 Hz the display interval is
16.67 ms. One Waterloo close run at 100× had a p95 request time of 28.48 ms. Sustained fighting,
other CPU work and scheduling can delay replies.

## Why the frame pacing changed

- The old browser loop rounded fractional advances upward. The new clock retains fractions, bounds
  catch-up and sends at most one request at a time. A hidden tab contributes no elapsed time on resume.
- Poses stay one tick behind completed work during ordinary playback. At 100×, alternating 19 and
  21 ms display intervals used to produce a four-second jump and a stop for constant motion.
  Interpolating between completed snapshots over batches of up to three ticks preserves the expected
  1.9 and 2.1 second movements. Longer stalls and explicit jumps snap to the completed state. At very
  high speeds such as 300× on a 40–45 Hz screen, batches crossing that cutoff may still look uneven.
- At overview zoom the engine records casualties and skips individual figure springs. On return to
  detail the survivors are placed from current cells. Cosmetic poses can differ. The worker tests
  compare combat state, events and losses across zoom changes.
- Packing is cached per state, and the worker transfers independent buffers. Interpolation reuses
  storage when a casualty changes array length. Mid-zoom ranks interpolate only the figures sampled
  for display. In a 78,022-figure CPU probe at one pixel per metre this cut 0.58 ms to 0.19 ms.

## Graphics evidence

In an early Chromium/SwiftShader check pinned to one CPU at 1100 × 720, the paused scene at time zero
still took a median 399.6 ms between animation frames while continuously drawing. Stopping the ticker
gave 16.7 ms. Disabling panel backdrop blur alone gave 245.7 ms. This small, noisy test isolated a
software rendering bottleneck even with zero simulation steps. The viewer now skips unchanged canvas
renders, hides inactive blur filters and disables backdrop blur during playback.

Following [Pixi's performance guidance](https://pixijs.com/8.x/guides/concepts/performance-tips),
the viewer culls offscreen particles, reuses one atlas and pooled particles, groups adjacent front
strokes and batches only nonoverlapping standards of the same palette. The 4.73 to 2.31 ms measurement
above used 2,118 front segments and 270 standards, 24 warmups and 90 interleaved samples of recording
and tessellation. It excludes the hardware draw. Tests compare Pixi geometry and overlapping paint order.
On large high-DPI displays the terrain cache now compares with the achievable tile resolution, avoiding
a fresh eight-million-pixel raster each frame. Reloading releases the effects textures and the index
buffers Pixi 8.10.2 retains for smoke and dust. Recheck that workaround on a Pixi upgrade.

Routine checks use Node workers, Pixi's own geometry and buffer code and optional native canvas pixels.
[Lightpanda](https://lightpanda.io/) runs JavaScript without graphical rendering. For an actual WebGPU
pixel test see [webgpu_smoke.mjs](../../../scripts/analysis/webgpu_smoke.mjs) for temporary package
setup. The offscreen Pixi renderer used Dawn via the npm package `webgpu@0.6.2` and SwiftShader 5.0.0.
It compiled the shaders and verified 512 pixels across four antialiased particle layouts and their
cleared frames without launching a browser. The optional
[Playwright check](../../../scripts/analysis/viewer_playback.py) covers controls and worker replacement
in a real browser. It requires an existing local server.
