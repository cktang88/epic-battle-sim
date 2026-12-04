"""Apply outlines (map_frame.py outlines output) to a scenario's map.features, rewriting only the features that
change: untouched features keep their exact text, so a diff shows only the new and replaced shapes.

    python3 -I scripts/terrain/apply_outlines.py <scenario.json> <outlines_map.json> <ops.json>

ops.json is a list of
  {"op": "replace", "idx": i, "name": <outline name>, "note": ...}  feature i becomes a poly on that outline; its
        terrain and other keys are kept, the note goes in `outline_note`
  {"op": "delete", "idx": i}
  {"op": "insert", "at": i, "names": [...], "note_by_name": {...}}  new polys before feature i (later features paint
        over earlier ones, so woods go before roads and farms)
Indices are those of the file before the edit.
"""
import sys, json, re
sp, op_, ops = sys.argv[1], sys.argv[2], json.load(open(sys.argv[3]))
txt = open(sp).read(); outl = {f['name']: f for f in json.load(open(op_))}
m = re.search(r'\n(\s*)"features": ', txt); ind = m.group(1)
arr, end = json.JSONDecoder().raw_decode(txt, m.end())
def dump(a):
    s = json.dumps(a, indent=1, ensure_ascii=False)
    return s.replace('\n', '\n' + ind)
# raw text of each element, so untouched features keep their exact layout
raws = []; dec = json.JSONDecoder(); i = txt.index('[', m.end()) + 1
for _ in arr:
    while txt[i] in ' \n\t,': i += 1
    v, j = dec.raw_decode(txt, i); raws.append(txt[i:j]); i = j
el_ind = re.search(r'\n(\s*)\S', txt[txt.index('[', m.end()):]).group(1)
feats = list(arr); raw_of = {id(f): r for f, r in zip(feats, raws)}
def geom(o, keep):
    g = {k: v for k, v in keep.items() if k not in ('shape', 'c', 'size', 'r', 'pts', 'width')}
    g['terrain'] = keep.get('terrain', o['terrain']); g['shape'] = 'poly'; g['pts'] = o['pts']
    # key order: terrain, shape, pts first as in the file
    return {'terrain': g.pop('terrain'), 'shape': g.pop('shape'), 'pts': g.pop('pts'), **g}
dels = set()
for o in ops:
    if o['op'] == 'replace':
        f = feats[o['idx']]; n = geom(outl[o['name']], f)
        if o.get('terrain_from_outline'): n['terrain'] = outl[o['name']]['terrain']
        n = {'terrain': n.pop('terrain'), 'shape': n.pop('shape'), 'pts': n.pop('pts'), 'outline_note': o['note'], **n}  # before old keys: their lines stay
        feats[o['idx']] = n
    elif o['op'] == 'delete':
        dels.add(o['idx'])
ins = [o for o in ops if o['op'] == 'insert']
out = []
for i, f in enumerate(feats):
    for o in ins:
        if o['at'] == i:
            for nm in o['names']:
                ol = outl[nm]; out.append({'terrain': ol['terrain'], 'shape': 'poly', 'pts': ol['pts'], 'outline_note': o['note_by_name'].get(nm, o.get('note'))})
    if i not in dels: out.append(f)
def el(f):
    if id(f) in raw_of: return raw_of[id(f)]
    t = json.dumps(f, indent=1, ensure_ascii=False)
    t = re.sub(r'\[\s*(-?[\d.]+),\s*(-?[\d.]+)\s*\]', r'[\1, \2]', t)       # one point per line
    return t.replace('\n', '\n' + el_ind)
txt = txt[:m.end()] + '[\n' + ',\n'.join(el_ind + el(f) for f in out) + '\n' + ind + ']' + txt[end:]
json.loads(txt); open(sp, 'w').write(txt); print('features', len(arr), '->', len(out))
