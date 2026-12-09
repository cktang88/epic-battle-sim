"""inv_summary.py INV_TXT: list runs with any invariant violation (0 is the requirement)."""
import sys, json
n = 0
for l in open(sys.argv[1]):
    s, rest = l.split(' ', 1)
    path, js = rest.split(' ', 1)
    d = json.loads(js)
    bad = {k: v for k, v in d.items() if k not in ('disp_n', 'disp_worst', 'exempt', 'disp_worst_at', 'ticks') and v not in (0, 0.0, {}, [], '', None)}
    if bad: n += 1; print(path.split('/')[-1], s, str(bad)[:200])
print('invariants: runs with violations:', n)
