#!/usr/bin/env python3
# Run from the repo root. Needs the per-run results of an 8-seed eval (the bug hunt dumped them with an
# instrumentation patch to /tmp/claude-0/bh_scoring/raw/<battle>.json: [{"checks": [{"id", "value"}...]}...]).
"""Classify disposition keyframes that test the scenario file or the script, not the sim:
 S1 deployment: at <= start + 5 min;
 S2 scripted destination before contact: pos within 100 m of a script/initial target of the command or of a
    command above or below it, issued at or before `at`; `at` earlier than the command's first sourced
    contact (engagement keyframes, contact checkpoints: earliest time naming it or a relative); and in the
    bug hunt's 8 seeds the keyframe's rms z stayed below 0.25 in every run (the sim reached the scripted spot;
    march timing did not bind)."""
import json, glob, math, os, sys
def clk(s): h, m = s.split(':'); return int(h) * 60 + int(m)
res = {}
for f in sorted(glob.glob('scenarios/*.json')):
    b = os.path.basename(f)[:-5]
    s = json.load(open(f)); st = clk(s['start'])
    par, kids = {}, {}
    def walk(c, p=None):
        par[c['id']] = p; kids.setdefault(c['id'], [])
        if p: kids[p].append(c['id'])
        for ch in c.get('children', []) or []: walk(ch, c['id'])
    for c in s['oob']: walk(c)
    def rel(c):
        out = {c}; x = c
        while par.get(x): x = par[x]; out.add(x)
        st_ = [c]
        while st_:
            y = st_.pop()
            for k in kids.get(y, []): out.add(k); st_.append(k)
        return out
    cent = {}
    def walk3(c):
        sx = sy = sm = 0.0
        for u in c.get('units', []):
            ln = u.get('line') or ([u['at'], u['at']] if u.get('at') else None)
            if ln:
                w = u.get('count', 1) * u.get('men', 1)
                sx += w * (ln[0][0] + ln[-1][0]) / 2; sy += w * (ln[0][1] + ln[-1][1]) / 2; sm += w
        for ch in c.get('children', []) or []:
            a = walk3(ch); sx += a[0]; sy += a[1]; sm += a[2]
        if sm: cent[c['id']] = (sx / sm, sy / sm)
        return (sx, sy, sm)
    for c in s['oob']: walk3(c)
    targets = []
    def walk2(c):
        o = c.get('initial')
        if o and isinstance(o.get('target'), list): targets.append((c['id'], st, o['target']))
        for ch in c.get('children', []) or []: walk2(ch)
    for c in s['oob']: walk2(c)
    for e in s['script']:
        t = e['order'].get('target')
        if isinstance(t, list) and len(t) == 2 and not isinstance(t[0], list):
            targets.append((e['to'], clk(e['at']) if e.get('at') else st, t))
    contact = {}
    for c in s['checkpoints']:
        if c['kind'] == 'engagement':
            t = clk(c['at']) if c['state'] == 'first_contact' else clk(c.get('from', s['start']))
            if c['state'] == 'not_engaged': continue
            for side in ('a', 'b'):
                for x in ([c[side]] if isinstance(c[side], str) else c[side]):
                    contact[x] = min(contact.get(x, 9999), t)
        if c['kind'] == 'contact' and not c.get('never') and c.get('from'):
            contact[c['command']] = min(contact.get(c['command'], 9999), clk(c['from']))
    raw = {}
    rp = os.path.join(os.environ.get('RAW_DIR', 'raw'), b + '.json')
    if os.path.exists(rp):
        for run in json.load(open(rp)):
            for ch in run['checks']:
                raw.setdefault(ch['id'], []).append(ch['value'])
    out = []
    for c in s['checkpoints']:
        if c['kind'] != 'disposition' or c.get('aspect'): continue
        at = clk(c['at'])
        if at <= st + 5:
            out.append((c['id'], 'deploy', '')); continue
        if not c.get('pos'): continue
        R = rel(c['command'])
        d = min([math.dist(c['pos'], t) for (cm, ti, t) in targets if cm in R and ti <= at] or [1e9])
        first = min([contact.get(x, 9999) for x in R] + [9999])
        zs = raw.get(c['id'], [])
        home = math.dist(c['pos'], cent[c['command']]) if c['command'] in cent else 1e9
        if home <= 100 and at < first and zs and max(zs) < 0.25 and min(zs) >= 0:
            out.append((c['id'], 'deploy', 'on its starting ground (%.0f m), before contact, max z %.2f' % (home, max(zs)))); continue
        if d <= 100 and at < first and zs and max(zs) < 0.25 and min(zs) >= 0:
            out.append((c['id'], 'script', 'target %.0f m, first contact %s, max z %.2f' % (d, '%02d:%02d' % divmod(first, 60) if first < 9999 else '-', max(zs))))
    res[b] = out
json.dump(res, sys.stdout, indent=1)
