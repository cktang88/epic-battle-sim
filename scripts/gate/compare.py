"""compare.py OUT: paired per-battle battle fidelity, variant (OUT/v) vs defaults (OUT/b), over the chunks both have."""
import sys, re, glob, os
O = sys.argv[1]
def rd(f):
    r, b = {}, None
    for l in open(f):
        m = re.match(r'=== eval .*\[(\w+)\]', l)
        if m: b = m.group(1)
        m = re.search(r'BATTLE FIDELITY.*?([\d.]+)%', l)
        if m and b: r[b] = float(m.group(1))
    return r
V, B, n = {}, {}, 0
for f in sorted(glob.glob(f'{O}/v/c*.txt')):
    bf = f'{O}/b/' + os.path.basename(f)
    if not os.path.exists(bf): continue
    n += 1; v = rd(f); b = rd(bf)
    for k in v: V.setdefault(k, []).append(v[k]); B.setdefault(k, []).append(b[k])
m = lambda xs: sum(xs) / len(xs)
print(f'{n} paired chunks ({4*n} seeds); threshold for the sum: +-16 at 24 seeds')
s = 0
for k in sorted(V, key=lambda k: m(V[k]) - m(B[k])):
    s += m(V[k]) - m(B[k]); print(f'  {k:14s} {m(B[k]):5.1f} -> {m(V[k]):5.1f}  {m(V[k])-m(B[k]):+5.1f}')
print(f'  SUM {s:+.1f}   mean {m([m(B[k]) for k in B]):.1f} -> {m([m(V[k]) for k in V]):.1f}')
