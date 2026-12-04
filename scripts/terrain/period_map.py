#!/usr/bin/env python3
"""Period maps in a scenario's map frame, and wood outlines traced from them.

    python3 -I scripts/terrain/period_map.py render <battle> --cache DIR --out FRAME.png [--res 2.5] SOURCE
        SOURCE is one of
          --arcgis URL EPSG   an ArcGIS MapServer (export) in a projected CRS, e.g. Wallonia's Ferraris (1777) and
                              Vandermaelen (1846-54): https://geoservices.wallonie.be/arcgis/rest/services/
                              CARTES_ANCIENNES/FERRARIS/MapServer 31370
          --wms URL LAYER     a WMS 1.3.0 layer in EPSG:4326, e.g. IGN's Etat-major 1:40,000 (1820-66):
                              https://data.geopf.fr/wms-r/wms GEOGRAPHICALGRIDSYSTEMS.ETATMAJOR40
          --worldfile IMG TFW [--downscale K]   a scan with a WGS84 world file (archive.org's Digital Map Project
                              scans carry one, e.g. Craan's 1816 Waterloo plan); K = TFW pixel size / IMG pixel size
    python3 -I scripts/terrain/period_map.py woods FRAME.png RES MASK.npy   [--dark 0.55 --win 20 --dens 0.35 --tex 0.06]
        wood mask: dark, brown-grey, textured pixels (an engraved plan's tree stamps) at high density; coloured troop
        blocks (saturated) are not counted. Writes MASK.npy and MASK.png (the mask over the map) to check by eye.
    python3 -I scripts/terrain/period_map.py trace <battle> MASK.npy RES SPEC.json OUT.json
        SPEC: [{"name", "terrain", "seeds": [[x, y], ...], "clip": {"xmin"|"xmax"|"ymin"|"ymax": m},
                "exclude": [[x0, y0, x1, y1], ...], "src", "tag"}]
        each feature is the mask components under its seed points (map metres), closed 15 m, every ring >= 1 ha
        traced and simplified to 6 m, written as lon/lat outlines for map_frame.py outlines.

The frame is the DEM's georeference (map_frame.Frame: sites/<battle>.json), so a traced outline lands on the same
ground as the elevation under it. Which features to trace, and what they were in the battle's year, is decided from
the sources (docs/research/land_cover.md section 7), never from the mask alone.
"""
import json, os, sys, urllib.request

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import map_frame  # noqa: E402

Image.MAX_IMAGE_PIXELS = None


def grid(fr, res):
    nx, ny = int(fr.W / res), int(fr.H / res)
    gx, gy = np.meshgrid((np.arange(nx) + .5) * res, (np.arange(ny) + .5) * res)
    return fr.to_ll(gx, gy)


def get(url, path):
    if not os.path.exists(path):
        d = urllib.request.urlopen(url, timeout=180).read()
        if not (d.startswith(b'\x89PNG') or d.startswith(b'\xff\xd8')):
            sys.exit('not an image: ' + url + ' ' + d[:200].decode('latin1'))
        open(path, 'wb').write(d)
    return np.array(Image.open(path).convert('RGB'))


def render(a):
    fr = map_frame.Frame(a[0])
    opt = lambda k, d=None: a[a.index(k) + 1] if k in a else d
    cache, out, res = opt('--cache'), opt('--out'), float(opt('--res', 2.5))
    os.makedirs(cache, exist_ok=True)
    lon, lat = grid(fr, res)
    o = np.full(lon.shape + (3,), 255, np.uint8)
    if '--arcgis' in a:
        url, epsg = a[a.index('--arcgis') + 1], a[a.index('--arcgis') + 2]
        from pyproj import Transformer
        X, Y = Transformer.from_crs('EPSG:4326', f'EPSG:{epsg}', always_xy=True).transform(lon, lat)
        tile, rr = 2000, 2.0
        x0, y1 = X.min() - 50, Y.max() + 50
        cols, rows = int(np.ceil((X.max() + 50 - x0) / (tile * rr))), int(np.ceil((y1 - Y.min() + 50) / (tile * rr)))
        for r in range(rows):
            for c in range(cols):
                bx, by = x0 + c * tile * rr, y1 - r * tile * rr
                t = get(f'{url}/export?bbox={bx},{by - tile * rr},{bx + tile * rr},{by}&bboxSR={epsg}&imageSR={epsg}'
                        f'&size={tile},{tile}&format=png24&transparent=false&f=image', os.path.join(cache, f'arcgis_{epsg}_{r}_{c}.png'))
                ci, ri = ((X - bx) / rr).astype(int), ((by - Y) / rr).astype(int)
                ok = (ci >= 0) & (ci < tile) & (ri >= 0) & (ri < tile)
                o[ok] = t[ri[ok], ci[ok]]
    elif '--wms' in a:
        url, layer = a[a.index('--wms') + 1], a[a.index('--wms') + 2]
        td, px = float(opt('--tile-deg', 0.01)), 1000
        for i, lo in enumerate(np.arange(lon.min() - .001, lon.max() + .001, td)):
            for j, la in enumerate(np.arange(lat.min() - .001, lat.max() + .001, td)):
                t = get(f'{url}?SERVICE=WMS&VERSION=1.3.0&REQUEST=GetMap&LAYERS={layer}&STYLES=&CRS=EPSG:4326'
                        f'&BBOX={la},{lo},{la + td},{lo + td}&WIDTH={px}&HEIGHT={px}&FORMAT=image/png',
                        os.path.join(cache, f'wms_{layer}_{td}_{i}_{j}.png'))
                sel = (lon >= lo) & (lon < lo + td) & (lat >= la) & (lat < la + td)
                o[sel] = t[((la + td - lat[sel]) / td * px).astype(int).clip(0, px - 1), ((lon[sel] - lo) / td * px).astype(int).clip(0, px - 1)]
    elif '--worldfile' in a:
        img, tfw = a[a.index('--worldfile') + 1], a[a.index('--worldfile') + 2]
        A, D, B, E, C, F = [float(v) for v in open(tfw).read().split()]
        k = float(opt('--downscale', 1.0))
        M = np.linalg.inv(np.array([[A, B], [D, E]]))
        im = np.array(Image.open(img).convert('RGB'))
        cr = np.einsum('ij,...j->...i', M, np.stack([lon - C, lat - F], -1)) / k
        c, r = cr[..., 0].astype(int), cr[..., 1].astype(int)
        ok = (c >= 0) & (c < im.shape[1]) & (r >= 0) & (r < im.shape[0])
        o[ok] = im[r[ok], c[ok]]
    else:
        sys.exit(__doc__)
    Image.fromarray(o).save(out)
    print('wrote', out, o.shape)


def woods(a):
    from scipy import ndimage
    fp, res, out = a[0], float(a[1]), a[2]
    opt = lambda k, d: float(a[a.index(k) + 1]) if k in a else d
    dark, win, dens, tex = opt('--dark', .55), opt('--win', 20), opt('--dens', .35), opt('--tex', .06)
    im = np.array(Image.open(fp).convert('RGB')).astype(float) / 255
    L, sat = im.mean(-1), im.max(-1) - im.min(-1)
    brown = (sat < 0.2) & (im[..., 0] >= im[..., 1]) & (im[..., 1] >= im[..., 2] - 0.02)
    k = max(3, int(win / res))
    m = ndimage.uniform_filter(((L < dark) & brown).astype(float), k)
    v = np.sqrt(np.maximum(ndimage.uniform_filter(L ** 2, k) - ndimage.uniform_filter(L, k) ** 2, 0))
    mask = (m > dens) & (v > tex)
    it = int(10 / res) + 1
    mask = ndimage.binary_opening(ndimage.binary_closing(mask, iterations=it), iterations=it)
    lab, n = ndimage.label(mask)
    sz = ndimage.sum(mask, lab, range(1, n + 1))
    keep = ndimage.binary_fill_holes(np.isin(lab, 1 + np.nonzero(sz * res * res >= 3000)[0]))
    np.save(out, keep)
    o = (im * 255).astype(np.uint8)
    o[keep] = (o[keep] * 0.5 + np.array([0, 160, 0]) * 0.5).astype(np.uint8)
    Image.fromarray(o).save(out.replace('.npy', '.png'))
    print('wood share of the frame', round(float(keep.mean()), 3))


def trace(a):
    from scipy import ndimage
    import matplotlib
    matplotlib.use('Agg')
    import matplotlib.pyplot as plt
    battle, m, res, spec, out = a[0], np.load(a[1]), float(a[2]), json.load(open(a[3])), a[4]
    fr = map_frame.Frame(battle)
    lab, _ = ndimage.label(m)
    H, W = m.shape
    yy, xx = np.mgrid[0:H, 0:W] * res + res / 2
    area = lambda p: abs(np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1])) / 2
    feats = []
    for s in spec:
        ids = {int(lab[int(y / res), int(x / res)]) for x, y in s['seeds']} - {0}
        if not ids:
            sys.exit(f"no wood under the seeds of {s['name']}")
        sub = ndimage.binary_fill_holes(ndimage.binary_closing(np.isin(lab, list(ids)), iterations=int(15 / res)))
        for k, c in s.get('clip', {}).items():
            sub &= {'xmin': xx >= c, 'xmax': xx <= c, 'ymin': yy >= c, 'ymax': yy <= c}[k]
        for x0, y0, x1, y1 in s.get('exclude', []):   # boxes the plan shows as something else (a walled garden)
            sub &= ~((xx >= x0) & (xx <= x1) & (yy >= y0) & (yy <= y1))
        cs = plt.contour((np.arange(W) + .5) * res, (np.arange(H) + .5) * res, ndimage.gaussian_filter(sub.astype(float), 1.0), levels=[0.5])
        plt.close()
        rings = sorted((q for q in cs.allsegs[0] if len(q) > 10 and area(q) >= 1e4), key=area, reverse=True)
        for j, q in enumerate(rings):
            p = map_frame.dp(q, 6.0)
            lon, lat = fr.to_ll(p[:, 0], p[:, 1])
            f = {k: v for k, v in s.items() if k not in ('seeds', 'clip', 'exclude')}
            if j:
                f['name'] = f"{s['name']} ({j + 1})"
            f['ll'] = [[round(float(x), 7), round(float(y), 7)] for x, y in zip(lon, lat)]
            feats.append(f)
            print(f['name'], len(p), 'points', round(area(p) / 1e4, 1), 'ha')
    json.dump({'battle': battle, 'features': feats}, open(out, 'w'), indent=1, ensure_ascii=False)


if __name__ == '__main__':
    if len(sys.argv) < 3 or sys.argv[1] not in ('render', 'woods', 'trace'):
        sys.exit(__doc__)
    {'render': render, 'woods': woods, 'trace': trace}[sys.argv[1]](sys.argv[2:])
