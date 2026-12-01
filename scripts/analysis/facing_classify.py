#!/usr/bin/env python3
"""Classify the physical aspect's facing-away samples by cause (facing_report.md).

Input: a directory of runs made with BSIM_DEBUG_FACE=1 (stderr in NAME_SEED.err, stdout in NAME_SEED.out).
Usage: facing_classify.py DIR"""
import sys, glob, collections, os, re


def ad(a,b):
    d=(a-b)%360; return min(d,360-d)
COL={'column','march','mass_column','cav_column','limbered','attack_column'}
def classify(r):
    f=float(r[13]); gf=float(r[14]); cf=float(r[16]); mf=float(r[17]); rel=float(r[18])
    brg=f+rel; act=r[8]; form=r[6]; vel=float(r[28])
    oncf = cf==cf and ad(f,cf)<=60
    if act in ('Melee','Lull') or r[29]=='1' or int(r[30])>0: return 'A fight: in contact with an enemy'
    if act=='Moving' and vel<0.2: return 'B stuck: Moving but not moving (movement blockage)'
    if r[24]=='1': return 'C screened, faces command front' if oncf else 'D screened, off command front'
    if any(c in form for c in ('column','march','limbered')) and act=='Moving': return 'E march column on the move'
    if ad(gf,f)>20:
        return 'F wheeling toward it' if ad(gf,brg)<=60 else 'G turning elsewhere'
    tb=r[25]
    if tb!='NaN' and float(tb)<=60 and r[26]=='0': return 'H faces its own target (another enemy)'
    if act in ('Moving','Charging','Pursuing'):
        return 'I moving: '+('on command front' if oncf else 'other heading')
    if oncf:
        return 'J holds command front, enemy on '+('flank' if abs(rel)<120 else 'rear')
    if act=='Idle': return 'K idle off command front (stale)'
    return 'L other: '+act
def main(d):
    tot=collections.Counter(); per=collections.defaultdict(collections.Counter)
    sub=collections.defaultdict(collections.Counter)
    den={}
    for p in sorted(glob.glob(d+'/*.err')):
        b=os.path.basename(p)[:-4]; bat=b.rsplit('_',1)[0]
        n=0
        for l in open(p):
            if not l.startswith('FACE\t'): continue
            r=l.rstrip('\n').split('\t'); n+=1
            c=classify(r); tot[c]+=1; per[bat][c]+=1
            sub[c][(r[5],r[21],r[8])]+=1
        out=open(p[:-4]+'.out').read()
        m=re.search(r'phys_facing\s+value=([\d.]+)',out)
        z=float(m.group(1)) if m else 0
        den[b]=(n, n/(z*0.1) if z>0 else 0, z)
    N=sum(tot.values())
    D=sum(x[1] for x in den.values())
    print(f'samples facing away {N}, eligible {D:.0f}, share {100*N/D:.1f}%')
    for c,v in sorted(tot.items()):
        print(f'{v:7d} {100*v/N:5.1f}% of hits {100*v/D:5.1f}% of eligible  {c}')
        for k,vv in sub[c].most_common(4): print('            ',vv,k)
    print()
    for bat in sorted(per):
        h=sum(per[bat].values()); dd=sum(x[1] for k,x in den.items() if k.rsplit('_',1)[0]==bat)
        print(f'{bat:14s} {100*h/max(dd,1):5.1f}%  '+', '.join(f'{c[:22]} {100*v/max(dd,1):.1f}' for c,v in per[bat].most_common(4)))
main(sys.argv[1])
