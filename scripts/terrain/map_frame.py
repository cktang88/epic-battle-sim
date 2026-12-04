#!/usr/bin/env python3
"""A scenario's map frame on the earth, both ways: map (x east, y south, metres) <-> longitude/latitude.

    python3 -I scripts/terrain/map_frame.py <battle> corners
    python3 -I scripts/terrain/map_frame.py <battle> to-map LON LAT [LON LAT ...]
    python3 -I scripts/terrain/map_frame.py <battle> to-ll X Y [X Y ...]
    python3 -I scripts/terrain/map_frame.py <battle> outlines FILE.json [--tol M]

It uses the same georeference as make_dem.py (sites/<battle>.json): the rigid fit of the landmarks, or the
anchor and the given bearing, plus the thin-plate residual warp where the site has one (Waterloo), so a
feature placed from a lon/lat outline sits on the same ground as the DEM under it.

`outlines` reads {"features": [{"terrain": ..., "ll": [[lon, lat], ...], ...other keys kept}, ...]} and
prints each as a scenario `poly` feature in map coordinates (rounded to 1 m, Douglas-Peucker simplified to
--tol metres, default 5), with the `ll` outline replaced by `pts`. Outlines are digitised from the sourced
(period) maps; see docs/research/land_cover.md for each one's source and tag.
"""
import json, math, os, sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import make_dem  # noqa: E402  (fit_rigid, residual_warp: the DEM's own georeference)


def load_site(battle):
    one = os.path.join(HERE, 'sites', battle + '.json')
    if os.path.exists(one):
        return json.load(open(one))
    return json.load(open(os.path.join(HERE, 'sites.json')))[battle]


class Frame:
    def __init__(self, battle):
        site = load_site(battle)
        self.P, to_e, self.rot, self.res, E, _ = make_dem.fit_rigid(site['landmarks'], site.get('bearing'))
        self.warped = site.get('warp') is not None
        if self.warped:
            to_e = make_dem.residual_warp(site['landmarks'], to_e, E, float(site['warp'].get('smoothing', 0.0)))
        self.to_e = to_e
        sc = json.load(open(os.path.join(make_dem.ROOT, site['scenario'])))
        self.W, self.H = float(sc['map']['width']), float(sc['map']['height'])

    def to_ll(self, x, y):
        e = self.to_e(np.asarray(x, float), np.asarray(y, float))
        lon, lat = self.P(e[..., 0], e[..., 1], inverse=True)
        return lon, lat

    def to_map(self, lon, lat):
        """Inverse of to_ll: exact for the rigid fit; Newton on the warp (its stretch is 0.8-1.2, so a few
        steps from the rigid inverse converge to well under a centimetre)."""
        lon, lat = np.atleast_1d(np.asarray(lon, float)), np.atleast_1d(np.asarray(lat, float))
        ex, ey = self.P(lon, lat)
        tgt = np.stack([ex, ey], -1)
        # rigid inverse first guess from two probes of to_e (translation + rotation)
        o = self.to_e(np.array([0.0]), np.array([0.0]))[0]
        ux = self.to_e(np.array([1000.0]), np.array([0.0]))[0] - o
        uy = self.to_e(np.array([0.0]), np.array([1000.0]))[0] - o
        J = np.array([ux, uy]).T / 1000.0
        xy = (tgt - o) @ np.linalg.inv(J).T
        for _ in range(20):
            f = self.to_e(xy[:, 0], xy[:, 1]) - tgt
            if np.abs(f).max() < 1e-3:
                break
            h = 1.0
            jx = (self.to_e(xy[:, 0] + h, xy[:, 1]) - self.to_e(xy[:, 0] - h, xy[:, 1])) / (2 * h)
            jy = (self.to_e(xy[:, 0], xy[:, 1] + h) - self.to_e(xy[:, 0], xy[:, 1] - h)) / (2 * h)
            for i in range(len(xy)):
                xy[i] -= np.linalg.solve(np.array([jx[i], jy[i]]).T, f[i])
        return xy


def dp(pts, tol):
    """Douglas-Peucker simplification of a closed ring (first point kept)."""
    pts = np.asarray(pts, float)
    if len(pts) < 4 or tol <= 0:
        return pts

    def rec(a, b):
        p, q = pts[a], pts[b]
        seg = pts[a + 1:b]
        if len(seg) == 0:
            return [a]
        d = q - p
        n = math.hypot(*d)
        dist = np.abs(d[0] * (seg[:, 1] - p[1]) - d[1] * (seg[:, 0] - p[0])) / n if n > 0 else np.hypot(*(seg - p).T)
        k = int(np.argmax(dist))
        if dist[k] > tol:
            return rec(a, a + 1 + k) + rec(a + 1 + k, b)
        return [a]
    far = int(np.argmax(np.hypot(*(pts - pts[0]).T)))
    keep = rec(0, far) + rec(far, len(pts) - 1) + [len(pts) - 1]
    out = pts[sorted(set(keep))]
    if len(out) > 1 and np.allclose(out[0], out[-1]):
        out = out[:-1]
    return out


def main():
    a = sys.argv[1:]
    if len(a) < 2:
        sys.exit(__doc__)
    fr = Frame(a[0])
    cmd = a[1]
    if cmd == 'corners':
        for x, y in ((0, 0), (fr.W, 0), (fr.W, fr.H), (0, fr.H)):
            lon, lat = fr.to_ll(x, y)
            print(f'{x:8.0f} {y:8.0f}  lon {float(lon):.6f} lat {float(lat):.6f}')
    elif cmd == 'to-map':
        v = list(map(float, a[2:]))
        for x, y in fr.to_map(v[0::2], v[1::2]):
            print(f'{x:.1f} {y:.1f}')
    elif cmd == 'to-ll':
        v = list(map(float, a[2:]))
        for x, y in zip(v[0::2], v[1::2]):
            lon, lat = fr.to_ll(x, y)
            print(f'{float(lon):.6f} {float(lat):.6f}')
    elif cmd == 'outlines':
        tol = float(a[a.index('--tol') + 1]) if '--tol' in a else 5.0
        src = json.load(open(a[2]))
        out = []
        for f in src['features']:
            ll = np.array(f['ll'], float)
            xy = dp(fr.to_map(ll[:, 0], ll[:, 1]), tol)
            g = {k: v for k, v in f.items() if k != 'll'}
            g.setdefault('shape', 'poly')
            g['pts'] = [[int(round(x)), int(round(y))] for x, y in xy]
            out.append(g)
        print(json.dumps(out, ensure_ascii=False))
    else:
        sys.exit(__doc__)


if __name__ == '__main__':
    main()
