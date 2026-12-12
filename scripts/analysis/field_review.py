#!/usr/bin/env python3
"""Make an offline movement review from 30 s CLI recordings with BSIM_SNAP_OUTLINE=1.

    python3 -B scripts/analysis/field_review.py runs/ review.html

Use scenario stems as trailing arguments for a subset. Each SCENE.snap needs
its matching SCENE.log. Selected examples cannot estimate prevalence.
"""
import argparse
from collections import deque
from itertools import combinations
import json
import math
from pathlib import Path
import re
import sys

if __package__:
    from . import realism_audit as geom
    from .movement_review import position
else:
    import realism_audit as geom
    from movement_review import position

SCENARIOS = Path(__file__).resolve().parents[2] / 'scenarios'
STEP, SAMPLES = 30, 9
KINDS = ('Overlap', 'Heading changes', 'Little progress', 'Approach')


def turn(a, b):
    return round(abs((b['f'] - a['f'] + 180) % 360 - 180), 1)


def penetration(cells):
    """Peak internal SAT depth. Parallel cells share both separating axes."""
    if len(cells) < 2:
        return 0
    angle = cells[0][2]
    if any(c[2] != angle for c in cells):
        boxes = [geom.box(*c) for c in cells]
        return max(0, max(-geom.sgap(a, b) for a, b in combinations(boxes, 2)))
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    peak = 0
    for a, b in combinations(cells, 2):
        x, y = a[0] - b[0], a[1] - b[1]
        along = (a[3] + b[3])/2 - abs(c*x + s*y)
        if along > peak:
            peak = max(peak, min(along, (a[4] + b[4])/2 - abs(s*x - c*y)))
    return peak


def stalled(e):
    return (e['a'] == 'Moving' and not e['k']
            and math.dist(position(e), (e['gx'], e['gy'])) > max(20, math.hypot(e['w'], e['d'])/2))


def consider(window, best):
    """Only compare units observable in all nine consecutive snapshots."""
    def keep(kind, score, frame):
        if kind not in best or score > best[kind][0]:
            best[kind] = score, i, frame, list(window)

    for i in window[0]:
        try:
            track = [row[i] for row in window]
        except KeyError:
            continue
        a, mid, b = track[0], track[4], track[-1]
        if any(e['st'] in geom.FLEE for e in track):
            continue
        if len(mid['cl']) > 1 and geom.kind(mid) == 'solid' and mid['fm'] not in geom.ALL_ROUND:
            peak = penetration(mid['cl'])
            if peak > 0.25:
                keep('Overlap', (peak, mid['m']), 4)
        turns = [j for j in range(1, SAMPLES) if track[j]['delta'] > 165]
        if turns:
            keep('Heading changes', (len(turns), a['m']), turns[0])
        if stalled(a) and all(stalled(e) and (e['gx'], e['gy']) == (a['gx'], a['gy']) for e in track):
            path = sum(e['step'] for e in track[1:])
            if path <= 4:
                keep('Little progress', (math.dist(position(b), (b['gx'], b['gy'])), -path), 4)
        if b['k'] and not any(e['k'] for e in track[:-1]):
            net = math.dist(position(a), position(b))
            if net >= 20:
                keep('Approach', (net, b['m']), 8)


def checked_units(snap, previous, sides):
    units = {}
    for e in snap['els']:
        i = e['i']
        if e['m'] <= 0 or e['st'] in ('Gone', 'Surrendered'):
            continue
        if type(i) is not int or i in units or e['s'] not in sides:
            raise ValueError(f'invalid side or duplicate unit #{i} at {snap["t"]} s')
        if not e.get('cl') or any(len(c) != 5 or min(c[3:]) <= 0 or not all(map(math.isfinite, c))
                                  for c in e['cl']):
            raise ValueError(f'invalid cl for #{i} at {snap["t"]} s, use BSIM_SNAP_OUTLINE=1')
        prev = previous.get(i, e)
        if (prev['n'], prev['s']) != (e['n'], e['s']):
            raise ValueError(f'identity changed for #{i}')
        e['step'] = math.dist(position(prev), position(e))
        e['delta'] = turn(prev, e)
        e['time'] = int(snap['t'])
        units[i] = e
    return units


def select(lines, scene, winner):
    start = sum(int(v)*scale for v, scale in zip(scene['start'].split(':'), (3600, 60, 1)))
    duration = round(scene['duration_h']*3600)
    sides = {s['id']: s['name'] for s in scene['sides']}
    window, best, end, expected = deque(maxlen=SAMPLES), {}, None, 0
    for line in lines:
        row = json.loads(line)
        if end is not None:
            raise ValueError('records after end')
        if row['type'] == 'event':
            continue
        if row['type'] == 'end':
            end = row
            continue
        minutes = (start + expected)//60
        clock = f'{minutes//60%24:02}:{minutes%60:02}'
        if row['type'] != 'snap' or row['t'] != expected or row['clock'] != clock:
            raise ValueError(f'expected a snapshot at {expected} s ({clock})')
        window.append(checked_units(row, window[-1] if window else {}, sides))
        if len(window) == SAMPLES:
            consider(window, best)
        expected += STEP
    if not end or end['t'] != duration or expected != duration + STEP:
        raise ValueError('recording incomplete or duration differs from scenario')
    if (end['winner'] or '-') != winner or winner not in {*sides, '-'}:
        raise ValueError('log and recording disagree on winner')
    # A complete run can have no qualifying episodes. Keep the battle in
    # the index so improvements or short runs cannot silently remove it.
    return dict(name=scene['name'], start=start, samples=expected//STEP, sides=sides,
                winner=winner, features=scene['map']['features'],
                clips=[episode(k, *best[k][1:]) for k in KINDS if k in best])


def polygon(cells):
    return [xy for cell in cells for xy in geom.corners(geom.box(*cell))]


def pack(cell):
    return [round(n*10) for n in cell]


def shares(unit):
    boxes = [geom.box(*c) for c in unit['cl']]
    patches, fraction = [], 0
    for a, b in combinations(boxes, 2):
        if geom.sgap(a, b) < -1e-6:
            patches.append([[round(x, 5), round(y, 5)] for x, y in geom.common_polygon(a, b)])
            fraction = max(fraction, geom.area_common(a, b) / (4*min(a[6]*a[7], b[6]*b[7])))
    return patches, min(1, fraction)


def episode(kind, i, at, rows):
    track = [row[i] for row in rows]
    first = track[0]
    points = [xy for e in track for xy in [*polygon(e['cl']), position(e)]]
    xx, yy = zip(*points)
    cx, cy = (max(xx)+min(xx))/2, (max(yy)+min(yy))/2
    # Both views have a fixed 3:2 aspect, with a constant scale over the clip.
    width = max(120, (max(xx)-min(xx))*1.45, (max(yy)-min(yy))*2.2)
    close = max(30, max(max(abs(x-e['x']), 1.5*abs(y-e['y']))
                        for e in track for x, y in polygon(e['cl']))*2.4)
    frames = []
    for row, e in zip(rows, track):
        neighbors = []
        for j, other in row.items():
            if j == i:
                continue
            # Conservative clipping in world space. Include each visible cell,
            # even if the unit's center is outside both views.
            cells = []
            for c in other['cl']:
                radius = math.hypot(c[3], c[4])/2
                if any(abs(c[0]-x) <= span/2 + radius and abs(c[1]-y) <= span/3 + radius
                       for x, y, span in [(cx, cy, width), (e['x'], e['y'], close)]):
                    cells.append(pack(c))
            if cells:
                neighbors.append([j, other['s'], other['n'], geom.kind(other) == 'loose', cells])
        patches, share = shares(e)
        goal = [e['gx'], e['gy']]
        frames.append(dict(t=e['time'], x=round(e['x'], 1), y=round(e['y'], 1),
                           f=round(e['f'], 1), action=e['a'], state=e['st'], mode=e['md'],
                           form=e['fm'], men=int(e['m']), contact=[v[0] for v in e['k']],
                           support=e['sh'], goal=goal, gap=round(math.dist(position(e), goal), 1),
                           depth=round(penetration(e['cl']), 4), share=round(share*100, 3),
                           cells=list(map(pack, e['cl'])), neighbors=neighbors, patches=patches))
    return dict(kind=kind, unit=i, name=first['n'], side=first['s'], command=first['c'],
                at=at, view=[cx, cy, width], close=close, frames=frames,
                path=round(sum(e['step'] for e in track[1:]), 1),
                net=round(math.dist(position(first), position(track[-1])), 1),
                turns=sum(e['delta'] > 165 for e in track[1:]))


def read(root, scene_path):
    stem = scene_path.stem
    log = (root / f'{stem}.log').read_text(encoding='utf-8')
    winner = re.findall(r'^  winner: (\S+)$', log, re.MULTILINE)
    if len(winner) != 1:
        raise ValueError(f'need a completed log for {stem}')
    scene = json.loads(scene_path.read_text(encoding='utf-8'))
    with (root / f'{stem}.snap').open('rb') as stream:
        return dict(id=stem, **select(stream, scene, winner[0]))


PAGE = r"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Battlefield movement · Recorded formations</title>
<style>
:root{color-scheme:light;--ink:#152f3d;--paper:#f9f8f4;--soft:#49616b;--line:#cbd6d4;--teal:#00645e;--red:#ad2041}
*{box-sizing:border-box}
body{margin:0;background:var(--paper);color:var(--ink);font:15px/1.45 system-ui,sans-serif;font-variant-numeric:tabular-nums}
main{max-width:1500px;padding:23px clamp(16px,3.7vw,52px) 42px;margin:auto}
header,.bar,.tools,.key,.controls,.split,.switch{display:flex;align-items:center;gap:12px}
header,.bar,.split{justify-content:space-between}
header{border-top:3px solid var(--ink);border-bottom:1px solid var(--line);padding:16px 0}
h1,h2{font-family:Georgia,serif;font-weight:500;line-height:1.1;letter-spacing:-.025em;margin:0}
h1{font-size:clamp(30px,3vw,44px)}h2{font-size:clamp(31px,2.7vw,40px)}
h3{font-size:20px;line-height:1.25;letter-spacing:-.02em;margin:7px 0}
p{margin:5px 0}.muted,article p,.key,details,footer{color:var(--soft)}.muted{font-size:13px}
.label,nav h3{color:var(--teal);font-size:11px;font-weight:730;text-transform:uppercase;letter-spacing:.13em}
.layout{display:grid;grid-template-columns:180px minmax(0,1fr);gap:clamp(14px,2vw,32px);margin-top:20px}
nav{padding-right:14px;border-right:1px solid var(--line)}nav h3{margin:4px 0 12px 8px}
button,select{color:inherit;background:transparent;font:inherit;font-weight:570;border:1px solid var(--line);border-radius:5px;cursor:pointer;padding:7px 12px}
button:hover{background:#e9eeea}button:focus-visible,select:focus-visible,input:focus-visible{outline:3px solid #206da4;outline-offset:2px}
button[aria-pressed=true],.solid{background:var(--ink);border-color:var(--ink);color:white}
.solid:hover{background:var(--teal)}button:disabled{opacity:.42;cursor:default}
nav button{display:block;width:100%;text-align:left;font-size:14px;border:0;padding:9px 8px}
nav button[aria-pressed=true]{background:#d7e9e4;color:#064f4a}
nav button span{font-size:11px;margin-right:9px;opacity:.72}
select{display:none}.bar .time{font:650 21px/1.3 ui-monospace,monospace}
#date{margin:3px 0}.tools{margin:17px 0 12px;justify-content:space-between;flex-wrap:wrap}
.switch{gap:4px;flex-wrap:wrap;font-size:13px}.switch button{padding:7px 10px}
#events button[aria-pressed=true]{background:var(--teal);border-color:var(--teal)}
.content{display:grid;grid-template-columns:minmax(0,1fr) minmax(245px,26%);gap:21px;align-items:start}
.viewer{min-width:0}
#map{width:100%;aspect-ratio:3/2;display:block;box-shadow:0 0 0 1px #b7c4c2;background:#f2f1e9}
.key{flex-wrap:wrap;font-size:12px;gap:6px 15px;margin-top:11px}
.key span,.key label{display:inline-flex;gap:6px;align-items:center}
.key i{width:13px;height:11px;border-radius:1px;border-bottom:2px solid #193740}
.key label{cursor:pointer}.key input{margin:0}
input{accent-color:var(--teal);cursor:pointer}.controls{margin:14px 0 4px;gap:7px}
.controls button{font-size:13px;padding:7px 10px}.controls .solid{min-width:64px}
input[type=range]{min-width:20px;flex:1}
#note{margin:12px 0;padding:10px 0 0;border-top:1px solid var(--line);color:var(--ink);font-size:14px}
article{border-top:2px solid var(--ink);padding-top:12px}article p{font-size:14px}
.stat{margin:12px 0;padding:11px 0;border-top:1px solid var(--line);border-bottom:1px solid var(--line)}
.stat b{font-size:22px;font-weight:680}
dl{display:grid;grid-template-columns:auto minmax(0,1fr);gap:6px 9px;font-size:13px;margin:10px 0}
dt{color:var(--soft)}dd{text-align:right;overflow-wrap:anywhere;font-weight:600;margin:0}
.warning{color:var(--red)}details{margin-top:19px;border-top:1px solid var(--line);padding-top:14px;font-size:14px}
summary{font-weight:640;color:var(--ink);cursor:pointer}
details p{margin:11px 0}details b{color:var(--ink)}
footer{margin-top:16px;font-size:12px;overflow-wrap:anywhere}.right{text-align:right}
#navigation button{font-weight:560}
@media(max-width:1120px){.layout{grid-template-columns:1fr}nav{display:none}select{display:block}header{flex-wrap:wrap}.content{gap:16px}}
@media(max-width:780px){.content{grid-template-columns:1fr}.layout{margin-top:13px}.bar{flex-wrap:wrap}.tools{margin:9px 0}
main{padding-top:12px}header .right{text-align:left}header{padding:10px 0;gap:8px}
article{padding-top:8px}.switch button{padding:6px 8px}.controls button{padding:7px}.muted{font-size:12px}
#map{margin-top:5px}#note{font-size:13px}.key{gap:6px 12px}.stat{max-width:460px}}
</style></head>
<body><main>
<header><div><div class="label">Recorded formations <span id="run"></span></div><h1>Battlefield movement</h1></div>
<div class="right"><b id="total"></b><div class="muted">One sample every 30 seconds · No interpolation</div></div>
<select id="choose" aria-label="Select a battle"></select></header>
<div class="layout"><nav aria-label="Battle list"><h3>Choose a battle</h3><div id="navigation"></div></nav>
<section>
<div class="bar"><div><h2 id="battle"></h2><div id="date" class="muted"></div></div>
<div class="right"><div class="time" id="clock"></div><div id="count" class="muted"></div></div></div>
<p id="empty" hidden>No four-minute window met the selection rules in this complete recording. The criteria below explain what was checked.</p>
<div id="observations">
<div class="tools"><div id="events" class="switch" role="group" aria-label="Episode"></div>
<div class="switch" role="group" aria-label="Map scale"><button id="area">Fixed area</button><button id="detail">Unit detail</button></div></div>
<div class="content"><div class="viewer">
<svg id="map" viewBox="0 0 900 600" role="img" aria-label="Recorded formation cells"></svg>
<div class="key">
<span><i style="background:#50b5a9"></i>Selected unit</span><span><i style="background:#d8355d"></i>Internal overlap</span>
<span><i style="background:#acc6db"></i>Same side</span><span><i style="background:#edbd87"></i>Other side</span>
<label><input type="checkbox" id="others" checked>Neighbors</label>
<label><input type="checkbox" id="trail" checked>Earlier centers</label>
</div>
<div class="controls"><button id="play" class="solid">Play</button>
<button id="prev" aria-label="Previous sample">−30 s</button><input type="range" id="sample" min="0" max="8" value="0" aria-label="Sample within episode">
<button id="next" aria-label="Next sample">+30 s</button><button id="focus">Key sample</button></div>
<div class="split muted"><span id="begin"></span><span>Battle clock</span><span id="finish"></span></div>
<p id="note"></p></div>
<article><div class="label" id="id"></div><h3 id="unit"></h3><p id="side"></p>
<div class="stat"><div class="label">At this sample</div><div class="split"><b id="action"></b><span id="bearing"></span></div>
<dl id="readings"></dl></div>
<div class="label">Across nine samples</div><dl id="whole"></dl>
<p id="description"></p></article></div></div>
<details><summary>How to interpret these recordings</summary>
<p><b>Each scene is a sample of the simulation.</b> The nine views are 30 seconds apart. Playback skips directly between observations. The path between them is unknown. The dots mark earlier recorded centers. Fixed area keeps one map position and scale. Unit detail keeps the scale constant while following the recorded center.</p>
<p><b>Read the geometry.</b> Every rectangle is a recorded cell. Its dark edge faces forward. A cell can represent a whole body or part of one. Loose formations include empty space between people. Red shows intersections within the selected unit. The percentage is the largest pair intersection divided by the area of its smaller cell. Depth is the maximum penetration from the separating axis test. The maxima can come from different pairs. Positions and sizes round to 0.1 m and angles to 0.1°. Tiny intersections can reflect rounding.</p>
<p><b>Why these examples?</b> Each category shows at most one four-minute window per battle. The unit must be present, alive and outside flight states throughout. Overlap selects the largest internal penetration above 0.25 m at the middle sample of an eligible close-order unit. Heading changes selects the window with the most intervals differing by more than 165°, using the shorter angular distance.</p>
<p><b>Little progress</b> selects nine Moving samples with no recorded contact, the same rounded goal and at most 4 m of summed center displacement. Distance to the goal exceeds both 20 m and half a unit diagonal. Among these windows the remaining distance is largest. A waypoint, queue or transient action could explain a pause. The snapshots cannot identify its cause.</p>
<p><b>Approach</b> selects the largest net displacement of at least 20 m with no contact recorded in the first eight samples and contact in the ninth. This need not be the unit’s first contact of the battle. Entering contact between observations is possible. The examples illustrate behavior and do not estimate its frequency or historical accuracy.</p>
<p><b>Map context.</b> The grid uses map meters. Faint terrain shapes come from scenario features and omit elevation. Point at a neighboring cell to see its unit. The contact list uses the simulation’s recorded unit IDs. The displayed order mode belongs to the individual unit. Goal coordinates are rounded to whole meters. </p>
</details><footer id="source"></footer>
</section></div></main>
<script id="data" type="application/json">__DATA__</script>
<script>
'use strict';
const terrains={river:'#b5d7df',stream:'#b5d7df',sea:'#add0dc',shallows:'#cee3e3',light_woods:'#d3dfcc',forest:'#c7d7c3',marsh:'#ccdbd1',cliff:'#cbbeab',road:'#dfccad',town:'#d4c6b2',wall:'#a5a196',hedge:'#9db29c'};
const esc=v=>String(v).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
function time(seconds){
  return [Math.floor(seconds/3600)%24,Math.floor(seconds/60)%60,seconds%60].map(v=>String(v).padStart(2,'0')).join(':');
}
function shape(data,clip,j,detail,neighbors,trail){
  const frame=clip.frames[j];
  const [cx,cy,width]=detail?[frame.x,frame.y,clip.close]:clip.view, scale=900/width;
  const px=x=>450+scale*(x-cx),py=y=>300+scale*(y-cy);
  const points=coords=>coords.map(([x,y])=>px(x).toFixed(3)+','+py(y).toFixed(3)).join(' ');
  const content=[];
  for(const item of data.features){
    const fill=terrains[item.terrain]||'#e6dfd1';
    if(item.shape==='poly') content.push(`<polygon points="${points(item.pts)}" fill="${fill}"/>`);
    if(item.shape==='line') content.push(`<polyline points="${points(item.pts)}" fill="none" stroke="${fill}" stroke-width="${item.width*scale}"/>`);
    if(item.shape==='rect'){
      const [x,y]=item.c,[w,h]=item.size;
      content.push(`<rect x="${px(x-w/2)}" y="${py(y-h/2)}" width="${w*scale}" height="${h*scale}" fill="${fill}"/>`);
    }
    if(item.shape==='circle') content.push(`<circle cx="${px(item.c[0])}" cy="${py(item.c[1])}" r="${item.r*scale}" fill="${fill}"/>`);
  }
  const grid=[1,2,5,10,20,25,50,100,200,250,500,1000,2000].find(n=>n*scale>=96)||5000;
  content.push('<g stroke="#667977" stroke-width="1" opacity=".22">');
  for(let x=Math.ceil((cx-width/2)/grid)*grid;x<cx+width/2;x+=grid) content.push(`<path d="M${px(x)} 0v600"/>`);
  for(let y=Math.ceil((cy-width/3)/grid)*grid;y<cy+width/3;y+=grid) content.push(`<path d="M0 ${py(y)}h900"/>`);
  content.push('</g>');
  function cells(id,side,name,loose,rects,selected){
    const fill=selected?'#50b5a9':(side===clip.side?'#acc6db':'#edbd87');
    content.push(`<g fill="${fill}" stroke="${selected?'#1d5255':'#667c80'}" stroke-width="${selected?1.35:.8}" opacity="${selected ? 1 : loose ? .44 : .73}"><title>#${id} ${esc(name)} · ${esc(data.sides[side])}</title>`);
    for(const packed of rects){
      const [x,y,f,w,d]=packed.map(n=>n/10), angle=f*Math.PI/180;
      const c=Math.cos(angle),s=Math.sin(angle);
      const corners=[[-1,1],[1,1],[1,-1],[-1,-1]].map(([u,v])=>[x+(c*u*w+s*v*d)/2,y+(s*u*w-c*v*d)/2]);
      content.push(`<polygon points="${points(corners)}"/>`);
      content.push(`<polyline points="${points(corners.slice(0,2))}" fill="none" stroke="#132f3e" stroke-width="${selected?2.7:1.3}"/>`);
    }
    content.push('</g>');
  }
  if(neighbors) for(const other of frame.neighbors) cells(...other,false);
  cells(clip.unit,clip.side,clip.name,false,frame.cells,true);
  content.push('<g pointer-events="none" opacity=".85" fill="#d8355d">');
  for(const patch of frame.patches) content.push(`<polygon points="${points(patch)}"/>`);
  content.push('</g>');
  if(trail) for(const prev of clip.frames.slice(0,j)){
    content.push(`<circle cx="${px(prev.x)}" cy="${py(prev.y)}" r="4" fill="#22435b" stroke="white" stroke-width="1.4"><title>${time(data.start+prev.t)}</title></circle>`);
  }
  content.push(`<circle cx="${px(frame.x)}" cy="${py(frame.y)}" r="5.5" fill="#113340" stroke="white" stroke-width="2"><title>Selected unit center</title></circle>`);
  content.push(`<g font-family="system-ui,sans-serif" font-size="18" font-weight="600" fill="#183845"><rect x="10" y="10" width="183" height="34" rx="4" fill="white" opacity=".9"/><text x="20" y="33">${grid} m grid · N ↑</text></g>`);
  return content.join('');
}
function explain(clip){
  const key=clip.frames[clip.at];
  if(clip.kind==='Overlap') return `At the key sample, two cells shared ${key.share.toFixed(1)}% of the smaller cell’s area. Red marks all shared ground inside this unit. The percentage describes a single pair.`;
  if(clip.kind==='Heading changes') return `The bearing differed by over 165° in ${clip.turns} of eight intervals. Thirty seconds separate each observation. The turn’s path, speed and cause are unknown.`;
  if(clip.kind==='Little progress') return `All nine actions read Moving. The sampled centers cover ${clip.path.toFixed(1)} m in four minutes. The rounded goal stays fixed. A queue or a waypoint may explain the pause. This alone cannot establish a bug.`;
  return `The center finishes ${clip.net.toFixed(1)} m from its start. Only the ninth sample lists contact. Step back one sample to compare positions before that observation.`;
}
const $=id=>document.getElementById(id);
const put=(id,value)=>{$(id).textContent=value};
const payload=JSON.parse($('data').textContent), battles=payload.battles;
const slug=e=>e.kind.toLowerCase().replaceAll(' ','-');
let data,clip,j,detail,timer;
function stop(){
  clearInterval(timer); timer=null; put('play','Play');
}
function list(id,rows){
  $(id).innerHTML=rows.map(([k,v])=>'<dt>'+esc(k)+'</dt><dd>'+esc(v)+'</dd>').join('');
}
function draw(){
  $('detail').setAttribute('aria-pressed',String(detail));
  $('area').setAttribute('aria-pressed',String(!detail));
  $('map').innerHTML=shape(data,clip,j,detail,$('others').checked,$('trail').checked);
}
function display(sample){
  j=sample;
  const f=clip.frames[j], last=j===clip.frames.length-1;
  if(last) stop();
  $('sample').value=j;
  $('prev').disabled=j===0; $('next').disabled=last;
  $('focus').disabled=j===clip.at;
  put('count','Sample '+(j+1)+' of 9'+(j===clip.at?' · Key sample':''));
  put('clock',time(data.start+f.t));
  put('action',f.action); put('bearing',((f.f+360)%360).toFixed(1)+'°');
  list('readings',[
    ['State',f.state],['Order mode',f.mode],['Strength',f.men.toLocaleString('en-US')],
    ['Cell count',f.cells.length],['Center (m)',f.x.toFixed(1)+', '+f.y.toFixed(1)],
    ['Goal (m)',f.goal.join(', ')],['Goal distance',f.gap.toFixed(1)+' m'],['Support halt',f.support?'Yes':'No'],
    ['Contact IDs',f.contact.length?'#'+f.contact.join(', #'):'None'],
    ['Peak depth',f.depth.toFixed(2)+' m'],['Largest pair',f.share.toFixed(1)+'%']
  ]);
  if(f.depth>.25) $('readings').lastElementChild.className='warning';
  put('description','Formation · '+f.form.replaceAll('_',' ')+'   /   Command · '+clip.command);
  $('map').setAttribute('aria-label',clip.name+' at '+time(data.start+f.t)+', '+f.cells.length+' cells, peak internal depth '+f.depth.toFixed(2)+' meters');
  draw();
}
function scaleView(value){
  detail=value; draw();
}
function selectClip(item){
  stop(); clip=item; detail=clip.kind==='Overlap';
  $('events').querySelectorAll('button').forEach((btn,i)=>btn.setAttribute('aria-pressed',String(data.clips[i]===clip)));
  put('id','Selected unit #'+clip.unit); put('unit',clip.name); put('side',data.sides[clip.side]);
  put('begin',time(data.start+clip.frames[0].t)); put('finish',time(data.start+clip.frames[8].t));
  list('whole',[['Net displacement',clip.net.toFixed(1)+' m'],['Sum of steps',clip.path.toFixed(1)+' m'],['Changes >165°',clip.turns+' of 8']]);
  put('note',explain(clip));
  display(clip.at);
}
function route(){
  stop();
  const [battle,key]=location.hash.slice(1).split('/');
  data=battles.find(b=>b.id===battle)||battles[0];
  $('choose').value=data.id;
  $('navigation').querySelectorAll('button').forEach((btn,i)=>btn.setAttribute('aria-pressed',String(battles[i]===data)));
  put('battle',data.name.split(',')[0]);
  put('date',data.name.split(', ').slice(1).join(', ')+' · Simulated winner · '+(data.sides[data.winner]||'None'));
  put('source',[payload.label,data.id+'.snap',data.samples.toLocaleString('en-US')+' checked snapshots',data.id+'.log',data.id+'.json'].filter(Boolean).join('  ·  '));
  $('events').replaceChildren();
  $('observations').hidden=!data.clips.length;
  $('empty').hidden=!!data.clips.length;
  if(!data.clips.length){
    put('clock','');put('count','');
    return;
  }
  data.clips.forEach(item=>{
    const btn=document.createElement('button');btn.textContent=item.kind;
    btn.onclick=()=>{location.hash=data.id+'/'+slug(item)};
    $('events').append(btn);
  });
  selectClip(data.clips.find(e=>slug(e)===key)||data.clips[0]);
}
put('run',payload.label?' / '+payload.label:'');
put('total',battles.length+' battles · '+battles.reduce((n,b)=>n+b.clips.length,0)+' four-minute episodes');
for(const [n,b] of battles.entries()){
  const name=b.name.split(',')[0],btn=document.createElement('button');
  btn.innerHTML='<span>'+String(n+1).padStart(2,'0')+'</span>'+esc(name);
  btn.onclick=()=>{location.hash=b.id};
  $('navigation').append(btn);$('choose').append(new Option(name,b.id));
}
$('choose').onchange=e=>{location.hash=e.target.value};
$('area').onclick=()=>scaleView(false);$('detail').onclick=()=>scaleView(true);
$('others').onchange=draw;$('trail').onchange=draw;
$('prev').onclick=()=>{stop();display(j-1)};
$('next').onclick=()=>{stop();display(j+1)};
$('focus').onclick=()=>{stop();display(clip.at)};
$('sample').oninput=e=>{stop();display(Number(e.target.value))};
$('play').onclick=()=>{
  if(timer){stop();return}
  if(j===8) display(0);
  put('play','Pause');timer=setInterval(()=>display(j+1),950);
};
window.addEventListener('hashchange',route);
route();
</script></body></html>"""


def page(battles, label):
    encoded = json.dumps(dict(label=label, battles=battles), ensure_ascii=False,
                         separators=(',', ':'), allow_nan=False).replace('<', r'\u003c')
    return PAGE.replace('__DATA__', encoded)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('scenes', nargs='*', help='optional scenario stems')
    parser.add_argument('--label', default='', help='provenance, e.g. seed and engine commit')
    args = parser.parse_args()
    available = {p.stem: p for p in sorted(SCENARIOS.glob('*.json'))}
    names = args.scenes or list(available)
    if len(set(names)) != len(names) or not set(names) <= available.keys():
        parser.error('use distinct scenario stems from scenarios/')
    if args.output.suffix.lower() != '.html':
        parser.error('expected an HTML output path')
    battles = []
    try:
        for name in names:
            result = read(args.directory, available[name])
            battles.append(result)
            print(f"{name}  {result['samples']} samples  {len(result['clips'])} episodes", file=sys.stderr)
        args.output.write_text(page(battles, args.label), encoding='utf-8')
    except (KeyError, OSError, ValueError, TypeError) as error:
        parser.error(f'{name} — {error}')


if __name__ == '__main__':
    main()
