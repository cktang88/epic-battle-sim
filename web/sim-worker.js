import { engine } from './engine.js';

let run;
self.onmessage = async ({ data }) => {
  try {
    if (data.module) {
      run = engine((await WebAssembly.instantiate(data.module)).exports);
      self.postMessage({ ready: true });
      return;
    }
    const frame = run(data);
    const transfer = Object.values(frame).filter(ArrayBuffer.isView).map(a => a.buffer);
    for (const sample of frame.trail || []) transfer.push(sample.R.buffer);
    self.postMessage(frame, transfer);
  } catch (error) {
    self.postMessage({ error: error.message });
  }
};
