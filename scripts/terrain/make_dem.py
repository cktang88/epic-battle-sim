#!/usr/bin/env python3
"""Real elevation for a scenario map: crop Copernicus GLO-30 to the map frame and write it as the
scenario's base elevation (scenarios/terrain/<battle>.u16 + map.dem in the scenario JSON).

    python3 -I scripts/terrain/make_dem.py <battle> --cache DIR [--write] [--png OUT.png]

Steps (all parameters per battle in scripts/terrain/sites.json, with their sources):
 1. Georeference. The map frame (x east, y south, metres, origin at the north-west corner) is
    placed on the earth by a rigid fit (rotation + translation, no scale) of sourced landmarks
    (their map coordinates in the scenario, their latitude/longitude from the cited source) in an
    azimuthal-equidistant projection centred on the anchor (the first landmark). The fit's anchor,
    bearing of map north, and each landmark's residual are recorded in map.dem.georef.
 2. Elevation. Copernicus DEM GLO-30 (ESA / Airbus, (c) DLR e.V. 2010-2014 and (c) Airbus 2014-2018,
    provided under COPERNICUS by the European Union and ESA; public tiles on AWS Open Data):
    1 arc-second, pixel-is-point, EGM2008 heights.
 3. Ground, not canopy or roofs. GLO-30 is a surface model: it carries woods and buildings. Pixels
    whose footprint is more than `mask_frac` ESA WorldCover 2021 (10 m) tree cover (class 10) or
    built-up (class 50), dilated by `mask_dilate` pixels for mixed edge pixels, are replaced by the
    harmonic (Laplace) surface spanning the surrounding open ground. Modern woods and houses are
    not the battle's (the scenario's own features carry the period woods and buildings).
 4. Resample to the map frame at `dem_cell` metres by cubic spline (scipy map_coordinates, order 3),
    then a Gaussian of `smooth_m` metres for the DEM's pixel-level noise (GLO-30 relative vertical
    accuracy is ~2 m at 90% for slopes under 20%: Copernicus DEM Product Handbook v5.0 sec. 2.3).
 5. Quantise to u16 (offset + scale * q) and write; the engine (crates/sim/src/terrain.rs DemSpec)
    interpolates it to its cells with Catmull-Rom bicubic.
Run Python that reads the downloaded files with -I; downloads go to their own --cache directory.
"""
import argparse, json, math, os, re, sys, urllib.request

import numpy as np
import tifffile
from pyproj import Proj
from scipy import ndimage, sparse
from scipy.sparse.linalg import spsolve

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))


def fetch(url, path):
    if os.path.exists(path):
        return path
    tmp = path + '.part'
    req = urllib.request.Request(url, headers={'User-Agent': 'battlesim-terrain/0.1'})
    try:
        with urllib.request.urlopen(req, timeout=300) as r, open(tmp, 'wb') as f:
            while True:
                b = r.read(1 << 20)
                if not b:
                    break
                f.write(b)
    except urllib.error.HTTPError as e:
        if e.code in (403, 404):
            return None  # no tile (open sea)
        raise
    os.replace(tmp, path)
    return path


def hemi(v, p, n, w):
    return f"{p if v >= 0 else n}{abs(v):0{w}d}"


def glo30_tile(lat, lon, cache):
    name = f"Copernicus_DSM_COG_10_{hemi(lat, 'N', 'S', 2)}_00_{hemi(lon, 'E', 'W', 3)}_00_DEM"
    return fetch(f"https://copernicus-dem-30m.s3.amazonaws.com/{name}/{name}.tif", os.path.join(cache, name + '.tif'))


def worldcover_tile(lat, lon, cache):
    la, lo = 3 * math.floor(lat / 3), 3 * math.floor(lon / 3)
    name = f"ESA_WorldCover_10m_2021_v200_{hemi(la, 'N', 'S', 2)}{hemi(lo, 'E', 'W', 3)}_Map"
    return fetch(f"https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/{name}.tif", os.path.join(cache, name + '.tif')), la, lo


def read_window(path, r0, r1, c0, c1):
    """Rows r0..r1, cols c0..c1 (exclusive) of a tiled GeoTIFF, reading only the tiles needed."""
    with tifffile.TiffFile(path) as tf:
        pg = tf.pages[0]
        H, W = pg.shape[:2]
        r0, r1, c0, c1 = max(r0, 0), min(r1, H), max(c0, 0), min(c1, W)
        out = np.zeros((r1 - r0, c1 - c0), dtype=pg.dtype)
        th, tw = pg.tilelength, pg.tilewidth
        ntx = (W + tw - 1) // tw
        fh = tf.filehandle
        for ty in range(r0 // th, (r1 - 1) // th + 1):
            for tx in range(c0 // tw, (c1 - 1) // tw + 1):
                k = ty * ntx + tx
                fh.seek(pg.dataoffsets[k])
                data = fh.read(pg.databytecounts[k])
                tile = pg.decode(data, k)[0].reshape(th, tw)
                ya, xa = ty * th, tx * tw
                rr0, rr1 = max(r0, ya), min(r1, ya + th)
                cc0, cc1 = max(c0, xa), min(c1, xa + tw)
                out[rr0 - r0:rr1 - r0, cc0 - c0:cc1 - c0] = tile[rr0 - ya:rr1 - ya, cc0 - xa:cc1 - xa]
        return out, (r0, c0)


def fit_rigid(lms, bearing=None):
    """Map frame -> local metric frame of the anchor (the first landmark): a least-squares rotation +
    translation over the weighted landmarks, or, with `bearing` (true bearing of map north, deg),
    that rotation and the anchor pinned exactly (the others then only report residuals)."""
    la0, lo0 = lms[0]['ll']
    P = Proj(proj='aeqd', lat_0=la0, lon_0=lo0, ellps='WGS84')
    E = np.array([P(l['ll'][1], l['ll'][0]) for l in lms])
    M = np.array([(l['map'][0], -l['map'][1]) for l in lms], float)
    w = np.array([l.get('w', 1.0) for l in lms], float)
    if bearing is not None:
        w = np.zeros(len(lms)); w[0] = 1.0
    ce = (E * w[:, None]).sum(0) / w.sum()
    cm = (M * w[:, None]).sum(0) / w.sum()
    if bearing is not None:
        t = math.radians(-bearing)
        R = np.array([[math.cos(t), -math.sin(t)], [math.sin(t), math.cos(t)]])
    else:
        U, S, Vt = np.linalg.svd(((M - cm) * w[:, None]).T @ (E - ce))
        R = (U @ Vt).T
        if np.linalg.det(R) < 0:
            sys.exit('landmark fit is a reflection: check the map coordinates')
    rot = math.degrees(math.atan2(R[1, 0], R[0, 0]))
    rigid = lambda x, y: (np.stack([x, -y], -1) - cm) @ R.T + ce
    to_e = rigid
    res = []
    for l, e in zip(lms, E):
        p = to_e(np.array(l['map'][0], float), np.array(l['map'][1], float))
        res.append({'name': l['name'], 'resid_m': round(float(np.hypot(*(p - e))), 0)})
    return P, to_e, rot, res, E, M


def residual_warp(lms, to_e, E, smoothing):
    """Thin-plate spline through the rigid fit's landmark residuals: map -> earth then carries each
    landmark exactly onto its surveyed position (a schematic map frame, not a survey)."""
    from scipy.interpolate import RBFInterpolator
    Mxy = np.array([l['map'] for l in lms], float)
    d = E - to_e(Mxy[:, 0], Mxy[:, 1])
    rbf = RBFInterpolator(Mxy, d, kernel='thin_plate_spline', smoothing=smoothing)

    def warp(x, y):
        pts = np.stack([np.ravel(x), np.ravel(y)], -1)
        return to_e(x, y) + rbf(pts).reshape(np.shape(x) + (2,))
    return warp


def frame_stretch(warp, W, H, step=250.0):
    """Range of the warp's local stretch (singular values of its Jacobian) over the map."""
    xs, ys = np.meshgrid(np.arange(step, W, step), np.arange(step, H, step))
    h = 5.0
    ex = (warp(xs + h, ys) - warp(xs - h, ys)) / (2 * h)
    ey = (warp(xs, ys + h) - warp(xs, ys - h)) / (2 * h)
    sv = []
    for a, b in zip(ex.reshape(-1, 2), ey.reshape(-1, 2)):
        sv.extend(np.linalg.svd(np.array([a, -b]).T, compute_uv=False))
    return float(min(sv)), float(max(sv))


def harmonic_fill(z, mask):
    """Replace z[mask] by the solution of Laplace's equation with the unmasked pixels as boundary."""
    idx = -np.ones(z.shape, np.int64)
    ys, xs = np.nonzero(mask)
    n = len(ys)
    if n == 0:
        return z
    idx[ys, xs] = np.arange(n)
    H, W = z.shape
    rows, cols, vals = [], [], []
    b = np.zeros(n)
    for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
        yy, xx = ys + dy, xs + dx
        ok = (yy >= 0) & (yy < H) & (xx >= 0) & (xx < W)
        # neighbour off the array: Neumann (ignored); count only real neighbours on the diagonal
        rows.append(np.arange(n)[ok]); cols.append(np.arange(n)[ok]); vals.append(np.full(ok.sum(), 1.0))
        yy, xx, i = yy[ok], xx[ok], np.arange(n)[ok]
        j = idx[yy, xx]
        unk = j >= 0
        rows.append(i[unk]); cols.append(j[unk]); vals.append(np.full(unk.sum(), -1.0))
        np.add.at(b, i[~unk], z[yy[~unk], xx[~unk]])
    A = sparse.csr_matrix((np.concatenate(vals), (np.concatenate(rows), np.concatenate(cols))), shape=(n, n))
    out = z.copy()
    out[ys, xs] = spsolve(A.tocsc(), b)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('battle')
    ap.add_argument('--cache', required=True)
    ap.add_argument('--write', action='store_true', help='write the .u16 and map.dem into the scenario')
    ap.add_argument('--png')
    ap.add_argument('--bearing', type=float, help='override sites.json bearing (exploration)')
    a = ap.parse_args()
    site = json.load(open(os.path.join(HERE, 'sites.json')))[a.battle]
    # one file per battle, sites/<battle>.json, supersedes the battle's draft entry in sites.json
    one = os.path.join(HERE, 'sites', a.battle + '.json')
    if os.path.exists(one):
        site = json.load(open(one))
    scen_path = os.path.join(ROOT, site['scenario'])
    sc = json.load(open(scen_path))
    W, H = float(sc['map']['width']), float(sc['map']['height'])
    cell = float(site.get('dem_cell', 15.0))
    os.makedirs(a.cache, exist_ok=True)

    bearing = a.bearing if a.bearing is not None else site.get('bearing')
    P, to_e, rot, res, E, M = fit_rigid(site['landmarks'], bearing)
    stretch = None
    if site.get('warp') is not None:
        to_e = residual_warp(site['landmarks'], to_e, E, float(site['warp'].get('smoothing', 0.0)))
        stretch = frame_stretch(to_e, W, H)
        print(f'  thin-plate residual warp: local stretch {stretch[0]:.3f}..{stretch[1]:.3f} over the map', file=sys.stderr)
    nx, ny = int(round(W / cell)) + 1, int(round(H / cell)) + 1
    gx, gy = np.meshgrid(np.arange(nx) * cell, np.arange(ny) * cell)
    en = to_e(gx, gy)
    lon, lat = P(en[..., 0], en[..., 1], inverse=True)
    pad = 0.004
    la_lo, la_hi, lo_lo, lo_hi = lat.min() - pad, lat.max() + pad, lon.min() - pad, lon.max() + pad

    # 2. mosaic of GLO-30 over the bbox on the finest lon spacing among its tiles
    tiles = [(la, lo) for la in range(math.floor(la_lo), math.floor(la_hi) + 1) for lo in range(math.floor(lo_lo), math.floor(lo_hi) + 1)]
    dlat = 1 / 3600
    dlon = None
    parts = []
    for la, lo in tiles:
        p = glo30_tile(la, lo, a.cache)
        if p is None:
            continue
        with tifffile.TiffFile(p) as tf:
            sx = tf.pages[0].tags['ModelPixelScaleTag'].value[0]
        dlon = sx if dlon is None else min(dlon, sx)
        parts.append((la, lo, p, sx))
    if not parts:
        sys.exit('no GLO-30 tiles')
    n_r = int(math.ceil((la_hi - la_lo) / dlat)) + 1
    n_c = int(math.ceil((lo_hi - lo_lo) / dlon)) + 1
    top, left = la_hi, lo_lo
    dsm = np.full((n_r, n_c), np.nan, np.float32)
    rr, cc = np.meshgrid(np.arange(n_r), np.arange(n_c), indexing='ij')
    glat, glon = top - rr * dlat, left + cc * dlon
    for la, lo, p, sx in parts:
        # tile pixel (i, j) centre at (la + 1 - i/3600, lo + j*sx)
        r0 = int(math.floor((la + 1 - la_hi) * 3600)) - 2
        r1 = int(math.ceil((la + 1 - la_lo) * 3600)) + 3
        c0 = int(math.floor((lo_lo - lo) / sx)) - 2
        c1 = int(math.ceil((lo_hi - lo) / sx)) + 3
        win, (wr0, wc0) = read_window(p, r0, r1, c0, c1)
        if win.size == 0:
            continue
        fi = (la + 1 - glat) * 3600 - wr0
        fj = (glon - lo) / sx - wc0
        inside = (glat <= la + 1) & (glat >= la) & (glon >= lo) & (glon < lo + 1) & (fi >= 0) & (fi <= win.shape[0] - 1) & (fj >= 0) & (fj <= win.shape[1] - 1)
        v = ndimage.map_coordinates(win.astype(np.float64), [fi[inside], fj[inside]], order=1)
        dsm[inside] = v
    if np.isnan(dsm).any():
        # outside every tile (open sea): sea level
        dsm = np.where(np.isnan(dsm), 0.0, dsm)

    # 3. ground: mask woods and built-up from WorldCover and fill harmonically
    mask_classes = site.get('mask_classes', [10, 50])
    mfrac = np.zeros_like(dsm)
    if mask_classes:
        wcd = 1 / 12000
        wct = {}
        for la in range(3 * math.floor(la_lo / 3), 3 * math.floor(la_hi / 3) + 1, 3):
            for lo in range(3 * math.floor(lo_lo / 3), 3 * math.floor(lo_hi / 3) + 1, 3):
                p, tla, tlo = worldcover_tile(la, lo, a.cache)
                if p is None:
                    continue
                r0 = int(math.floor((tla + 3 - la_hi) / wcd)) - 4
                r1 = int(math.ceil((tla + 3 - la_lo) / wcd)) + 4
                c0 = int(math.floor((lo_lo - tlo) / wcd)) - 4
                c1 = int(math.ceil((lo_hi - tlo) / wcd)) + 4
                win, (wr0, wc0) = read_window(p, r0, r1, c0, c1)
                m = np.isin(win, mask_classes).astype(np.float64)
                # mean of the 10 m mask over each DEM pixel's footprint (box of dlat x dlon)
                ky, kx = max(1, round(dlat / wcd)), max(1, round(dlon / wcd))
                mb = ndimage.uniform_filter(m, size=(ky, kx), mode='nearest')
                fi = (tla + 3 - glat) / wcd - wr0 - 0.5
                fj = (glon - tlo) / wcd - wc0 - 0.5
                ok = (fi >= 0) & (fi <= mb.shape[0] - 1) & (fj >= 0) & (fj <= mb.shape[1] - 1)
                mfrac[ok] = ndimage.map_coordinates(mb, [fi[ok], fj[ok]], order=1)
    mask = mfrac > site.get('mask_frac', 0.3)
    if site.get('mask_max_z') is not None:
        # woods on the hills stay in the surface (a harmonic fill there would erase the relief): mask the plain only
        mask &= dsm < float(site['mask_max_z'])
    if site.get('mask_dilate', 1) > 0:
        mask = ndimage.binary_dilation(mask, iterations=site.get('mask_dilate', 1))
    ground = harmonic_fill(dsm.astype(np.float64), mask)

    # 4. resample to the map frame, smooth
    fi = (top - lat) / dlat
    fj = (lon - left) / dlon
    z = ndimage.map_coordinates(ground, [fi, fj], order=3, mode='nearest')
    sm = site.get('smooth_m', 20.0)
    if sm > 0:
        z = ndimage.gaussian_filter(z, sm / cell, mode='nearest')

    # 4b. where a national bare-earth lidar DTM exists (England: Environment Agency LIDAR Composite DTM 1 m, Open
    # Government Licence, WCS), use it instead: buildings and woods are already filtered out by the survey
    wcs = site.get('dtm_wcs')
    if wcs:
        from pyproj import Transformer
        tr = Transformer.from_crs(4326, wcs['crs'], always_xy=True)
        ee, nn = tr.transform(lon, lat)
        e0, e1 = math.floor(ee.min()) - 50, math.ceil(ee.max()) + 50
        n0, n1 = math.floor(nn.min()) - 50, math.ceil(nn.max()) + 50
        path = os.path.join(a.cache, f"{a.battle}_dtm_{e0}_{n0}_{e1}_{n1}.tif")
        url = (f"{wcs['url']}?service=WCS&version=2.0.1&request=GetCoverage&CoverageId={wcs['coverage']}"
               f"&format=image/tiff&subset=E({e0},{e1})&subset=N({n0},{n1})")
        fetch(url, path)
        dtm = tifffile.imread(path).astype(np.float64)
        if dtm.shape != (n1 - n0, e1 - e0):
            sys.exit(f'dtm {dtm.shape} is not the {n1 - n0} x {e1 - e0} m subset asked for')
        bad = ~(dtm > -1000)
        if bad.any():
            dtm = harmonic_fill(np.where(bad, np.nanmean(np.where(bad, np.nan, dtm)), dtm), bad)
        # 1 m pixels, row 0 at the subset's north edge (pixel-is-area): pre-filter to the sample spacing, sample
        dtm = ndimage.gaussian_filter(dtm, cell / 2.0, mode='nearest')
        z = ndimage.map_coordinates(dtm, [n1 - nn - 0.5, ee - e0 - 0.5], order=1, mode='nearest')
        if sm > 0:
            z = ndimage.gaussian_filter(z, sm / cell, mode='nearest')
        mask = np.zeros(1, bool)
        print(f"  ground from {wcs['name']} ({e1 - e0} x {n1 - n0} m at 1 m)", file=sys.stderr)

    # 4c. United States: USGS 3D Elevation Program (3DEP) bare-earth DTM (lidar where flown; public domain), from the
    # national ImageServer as a lat/lon raster at ~`res_m` posting
    t3 = site.get('dtm_3dep')
    if t3:
        r3 = float(t3.get('res_m', 3.0))
        b = (lo_lo, la_lo, lo_hi, la_hi)
        nxp = int(math.ceil((lo_hi - lo_lo) * 111320 * math.cos(math.radians((la_lo + la_hi) / 2)) / r3))
        nyp = int(math.ceil((la_hi - la_lo) * 111320 / r3))
        path = os.path.join(a.cache, f"{a.battle}_3dep_{b[0]:.5f}_{b[1]:.5f}_{b[2]:.5f}_{b[3]:.5f}_{nxp}x{nyp}.tif")
        url = (t3.get('url', 'https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer/exportImage')
               + f"?bbox={b[0]},{b[1]},{b[2]},{b[3]}&bboxSR=4326&imageSR=4326&size={nxp},{nyp}&format=tiff&pixelType=F32"
               "&interpolation=RSP_BilinearInterpolation&f=image")
        fetch(url, path)
        dtm = tifffile.imread(path).astype(np.float64)
        if dtm.shape != (nyp, nxp):
            sys.exit(f'3dep {dtm.shape} is not the {nyp} x {nxp} raster asked for')
        bad = ~(dtm > -1000)
        if bad.any():
            dtm = harmonic_fill(np.where(bad, np.nanmean(np.where(bad, np.nan, dtm)), dtm), bad)
        dtm = ndimage.gaussian_filter(dtm, max(cell / 2.0 / r3, 0.5), mode='nearest')
        # pixel-is-area: row 0 at the bbox's north edge
        fi = (la_hi - lat) / (la_hi - la_lo) * nyp - 0.5
        fj = (lon - lo_lo) / (lo_hi - lo_lo) * nxp - 0.5
        z = ndimage.map_coordinates(dtm, [fi, fj], order=1, mode='nearest')
        if sm > 0:
            z = ndimage.gaussian_filter(z, sm / cell, mode='nearest')
        mask = np.zeros(1, bool)
        print(f"  ground from USGS 3DEP ({nxp} x {nyp} at ~{r3} m)", file=sys.stderr)

    # 5. quantise
    off = math.floor(float(z.min())) - 1.0
    scale = max(0.01, math.ceil((float(z.max()) - off + 1.0) / 65000.0 * 1000) / 1000)
    q = np.clip(np.round((z - off) / scale), 0, 65535).astype('<u2')
    zq = off + scale * q.astype(np.float64)
    print(f'{a.battle}: {nx} x {ny} samples at {cell} m; elevation {z.min():.1f}..{z.max():.1f} m; masked {mask.mean() * 100:.1f}% of DEM pixels; '
          f'map north = true bearing {(-rot) % 360:.2f}; quantisation error max {np.abs(zq - z).max():.4f} m', file=sys.stderr)
    for r in res:
        print(f"  landmark {r['name']:24} residual {r['resid_m']:5.0f} m", file=sys.stderr)
    anchor = site['landmarks'][0]
    dem = {
        'file': f"terrain/{a.battle}.u16", 'nx': nx, 'ny': ny, 'cell': cell, 'scale': scale, 'offset': off,
        'source': ('Copernicus DEM GLO-30 (ESA/Airbus; produced using Copernicus WorldDEM-30 (c) DLR e.V. 2010-2014 and (c) Airbus '
                   '2014-2018 provided under COPERNICUS by the European Union and ESA), EGM2008 heights; woods and built-up '
                   f"(ESA WorldCover 2021 v200 classes {mask_classes}, >{site.get('mask_frac', 0.3)} of a pixel, dilated "
                   f"{site.get('mask_dilate', 1)} px) replaced by the harmonic surface over the open ground; cubic-spline resampled to "
                   f"{cell} m, Gaussian {sm} m. scripts/terrain/make_dem.py {a.battle}; sites.json has the landmarks and their sources."),
        'georef': {'anchor': {'name': anchor['name'], 'map': anchor['map'], 'lat': anchor['ll'][0], 'lon': anchor['ll'][1], 'src': anchor.get('src', '')},
                   'map_north_true_bearing': round((-rot) % 360, 2), 'fit': (site.get('bearing_note', 'anchor pinned, bearing given') if bearing is not None else f"least-squares rotation + translation on {len(site['landmarks'])} landmarks"),
                   'residuals_m': {r['name']: r['resid_m'] for r in res}},
    }
    if stretch:
        dem['georef']['warp'] = (f"thin-plate spline through the rigid fit's residuals (smoothing {site['warp'].get('smoothing', 0.0)}): every landmark "
                                 f"lands on its surveyed ground; local stretch of the map frame {stretch[0]:.2f}..{stretch[1]:.2f}. "
                                 + site['warp'].get('why', ''))
    dem = {**dem,
    }
    if t3:
        dem['source'] = ("USGS 3D Elevation Program (3DEP) bare-earth DTM (public domain; the national 3DEPElevation ImageServer, "
                         f"sampled at ~{t3.get('res_m', 3.0)} m); Gaussian pre-filter {cell / 2} m, sampled at {cell} m, Gaussian {sm} m. "
                         f"scripts/terrain/make_dem.py {a.battle}; sites/{a.battle}.json has the landmarks and their sources.")
    if wcs:
        dem['source'] = (f"{wcs['name']}; bare earth (the survey's own filtering removes buildings and vegetation); Gaussian "
                         f"pre-filter {cell / 2} m, sampled at {cell} m, Gaussian {sm} m. scripts/terrain/make_dem.py {a.battle}; "
                         f"sites/{a.battle}.json has the landmarks and their sources.")
    if os.environ.get('DEM_DUMP'):
        np.save(os.environ['DEM_DUMP'], zq)
    if a.png:
        import matplotlib
        matplotlib.use('Agg')
        import matplotlib.pyplot as plt
        fig, ax = plt.subplots(1, 2, figsize=(22, 22 * H / W / 2 + 2))
        for k, (arr, title) in enumerate(((dsm, 'GLO-30 surface (lat/lon grid)'), (zq, 'ground in map frame'))):
            if k == 0:
                ax[k].imshow(np.where(mask, np.nan, arr), cmap='terrain')
            else:
                ax[k].imshow(arr, cmap='terrain', extent=[0, W, H, 0])
                ax[k].contour(gx, gy, arr, levels=np.arange(math.floor(arr.min()), arr.max(), site.get('contour', 2.5)), colors='k', linewidths=0.4)
                for f in sc['map'].get('features', []):
                    pts = f.get('pts')
                    if f.get('shape') == 'rect':
                        c, s_ = f['c'], f['size']
                        pts = [[c[0] - s_[0] / 2, c[1] - s_[1] / 2], [c[0] + s_[0] / 2, c[1] - s_[1] / 2], [c[0] + s_[0] / 2, c[1] + s_[1] / 2], [c[0] - s_[0] / 2, c[1] + s_[1] / 2], [c[0] - s_[0] / 2, c[1] - s_[1] / 2]]
                    if pts:
                        p_ = np.array(pts)
                        ax[k].plot(p_[:, 0], p_[:, 1], '-', lw=0.8, color={'road': 'w', 'stream': 'b', 'river': 'b'}.get(f['terrain'], 'm'))
                def walk(c):
                    for g in c.get('groups', []):
                        if 'at' in g:
                            ax[k].plot(g['at'][0], g['at'][1], 'o', ms=2, color='r' if c.get('side', '') == sc['sides'][0]['id'] else 'b')
                    for ch in c.get('children', []):
                        ch.setdefault('side', c.get('side'))
                        walk(ch)
                for c in sc['oob']:
                    walk(c)
                for l in site['landmarks']:
                    ax[k].plot(*l['map'], 'k*')
                    ax[k].text(l['map'][0], l['map'][1], l['name'], fontsize=8)
            ax[k].set_title(title)
        plt.savefig(a.png, dpi=80, bbox_inches='tight')
    if a.write:
        os.makedirs(os.path.join(ROOT, 'scenarios', 'terrain'), exist_ok=True)
        q.tofile(os.path.join(ROOT, 'scenarios', dem['file']))
        txt = open(scen_path).read()
        line = json.dumps(dem, ensure_ascii=False)
        m0 = re.search(r'^(\s*)"dem": ', txt, re.M)
        if m0:  # a dem value laid out over several lines (a json.dump with indent): put it on one line first
            v, end = json.JSONDecoder().raw_decode(txt, m0.end())
            txt = txt[:m0.end()] + json.dumps(v, ensure_ascii=False) + txt[end:]
        m = re.search(r'^(\s*)"dem": .*\n', txt, re.M)
        if m:
            txt = txt[:m.start()] + f'{m.group(1)}"dem": {line},\n' + txt[m.end():]
        else:
            m = re.search(r'^(\s*)"heights": ', txt, re.M)
            txt = txt[:m.start()] + f'{m.group(1)}"dem": {line},\n' + txt[m.start():]
        open(scen_path, 'w').write(txt)
        json.loads(txt)
        print(f"wrote scenarios/{dem['file']} ({q.nbytes} bytes) and map.dem in {site['scenario']}", file=sys.stderr)
    else:
        print(json.dumps(dem, indent=1))


if __name__ == '__main__':
    main()
