// Run the browser module worker unchanged in a Node thread. Only the four
// message/lifecycle methods used by connect() need a DOM-compatible adapter.
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';

if (!isMainThread) {
  globalThis.self = {
    postMessage(data, transfer) { parentPort.postMessage(data, transfer); },
  };
  await import(workerData);
  parentPort.on('message', data => self.onmessage({ data }));
}

export class NodeWorker extends Worker {
  constructor(url) {
    super(new URL(import.meta.url), { workerData: url.href });
    this.on('message', data => this.onmessage?.({ data }));
    this.on('error', error => this.onerror?.(error));
    this.on('messageerror', error => this.onmessageerror?.(error));
  }
}
