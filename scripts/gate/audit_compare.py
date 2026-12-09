"""audit_compare.py OUT: realism (--cells) counters summed over battles, defaults vs variant, with 2 standard errors
of the paired per-run difference, and the formation audit's suite lines for both sides."""
import json, glob, sys, math
O = sys.argv[1]
def rd(side):
    d = {}
    for f in glob.glob(f'{O}/snap_{side}/*.aud'):
        try: d[f.split('/')[-1][:-4]] = json.loads(open(f).read().strip().splitlines()[0])
        except Exception: pass
    return d
B, V = rd('b'), rd('v')
keys = sorted({k for r in B.values() for k, x in r.items() if isinstance(x, (int, float))})
print('realism (sum over battles of the mean over seeds; positive = more of the fault):')
for k in keys:
    ds = [V[n][k] - B[n][k] for n in B if n in V and k in B[n] and k in V[n]]
    if len(ds) < 2: continue
    mu = sum(ds) / len(ds); sd = math.sqrt(sum((x - mu) ** 2 for x in ds) / (len(ds) - 1)); nb = len(ds) / 4
    bs = sum(B[n][k] for n in B if n in V and k in B[n]) / 4
    print(f'  {k:12s} {bs:9.3f} {mu*nb:+9.3f}  2se {2*sd/math.sqrt(len(ds))*nb:8.3f}')
for side in 'bv':
    print(f'formation ({"defaults" if side=="b" else "variant"}):')
    for l in open(f'{O}/snap_{side}/formation.txt'):
        if any(w in l for w in ('FAR', 'CLUTTERED', 'MISFACED', 'pooled', 'SUITE')): print('  ' + l.rstrip())
