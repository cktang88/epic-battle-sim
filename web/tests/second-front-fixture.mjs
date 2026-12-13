import assert from 'node:assert/strict';

export const legionScenario = new URL('../../scenarios/tests/second_front_legion.json', import.meta.url);

// The scenario starts at 10:00 and orders the flanking warband forward at
// 10:08. This event does not depend on when either side routs.
export function assertFlankOrder(events) {
  const orders = events.filter(e => e.kind === 'order' && e.cmd === 2);
  assert.deepEqual(orders.map(e => e.t), [480], 'deliver the scheduled flanking order exactly once');
  assert.match(orders[0].text, /second warband/);
}
