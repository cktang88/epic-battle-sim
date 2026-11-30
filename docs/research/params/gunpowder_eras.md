# Gunpowder eras: troop types, artillery by period, fire over friends

Scope: what the engine and libraries offer for pike-and-shot (c. 1600-1660), linear warfare (c. 1700-1790),
Napoleonic (1792-1815) and ACW armies, and the sourced values behind the new `early_modern` and `linear`
libraries. Grades: [V] read in a retrieved source (see artillery.md, musket_fire.md); [M] from memory of the
named book, page to be checked. No web source was read in this pass.

## 1. Library coverage (audit, Nov 2026)

| Era | Library | Foot | Horse | Guns | Formations |
|---|---|---|---|---|---|
| 1600-1660 | **early_modern** (new) | pike_and_shot_foot, pikeman, musketeer_matchlock, spanish_tercio, dragoon_17c (dismounted) | cuirassier_17c, harquebusier | gun_saker, gun_demiculverin, gun_regimental_3 | battalia, pike_stand, shot_sleeve, tercio, cav_deep6, cav_3deep |
| 1700-1790 | **linear** (new) | prussian_musketeer/grenadier_1757, austrian_fusilier/grenadier_1757, british_foot_1750, french_foot_1757, russian_musketeer_1757, grenzer, jaeger_1757 | cuirassier_1757, dragoon_1757, hussar_1757, cossack_1757 | bat_gun_3pdr, field_6pdr_1757, field_12pdr_1757 (+7-pdr howitzers), brummer_battery | line4 (+ common line3, column, square, march, skirmish, open_order) |
| 1775-1815 | napoleonic | line/light/guard foot of five nations, rifles, AWI types | cuirassier, dragoon, lancer, light_cav | 3/6/9/12-pdr foot, horse art | common |
| 1861-65 | acw | rifle-musket foot, dismounted cav | acw_cav | Napoleon 12-pdr, rifled | common |

Before this pass a 1643 scenario had to borrow Napoleonic flintlock line infantry and Gribeauval guns
(2 shots/min, mobile, bayonets, squares); a 1757 one the Napoleonic library (no grenadier, jaeger, hussar,
battalion-gun or Brummer types; no Frederician doctrines).

**Selecting them:** `"libraries": ["early_modern"], "era": "early_modern"` for 1600-1660;
`"libraries": ["linear"], "era": "early_modern"` for 1700-1790. Both are self-contained (only `common`
is needed); they can be combined with `napoleonic` (ids do not collide). Doctrine presets:
`swedish_1631`, `ecw_foot_1643`, `royalist_horse_1643`, `spanish_1643`; `prussian_1757`,
`prussian_cavalry_1757`, `austrian_1757`, `british_platoon_1759`, `french_1757`.

## 2. Small arms by period

| Weapon | Battle rof /min | Misfire dry / rain | Notes |
|---|---|---|---|
| Matchlock musket (1600-1660) | 0.7 | 0.25 / 0.7 | ~1 shot per 1.5 min in action; fire by ranks (countermarch) keeps fire continuous (Parker 1988 pp. 18-20 [M]; Roberts, Matchlock Musketeer [M]); lit match fails in rain (Hughes, Firepower p. 9 [M]) |
| Firelock (dragoons, 1640s) | 0.9 | 0.2 / 0.55 | |
| Flintlock 1700-1815 | 2.0 x drill | 0.15 / 0.55 | Prussian iron ramrod: drill 1.3 -> ~2.6/min (Duffy, Army of Frederick pp. 89-90 [M]); misfire ~1 in 6 (Ross 1979 [V via musket_fire.md]) |
| Rifle (Baker, jaeger, long rifle) | 0.7-1.0 | 0.12 | aimed fire at 200-300 yd (Haythornthwaite 1979; Hughes p. 31 [M]): `eff_range` 230-250 m with `eff_range_k` |
| Horse pistols (17th c.) | 2 shots per fight | 0.2 | caracole (Roberts 1956) |

Fire systems are expressed with existing fields: countermarch / caracole = `fire_ranks` = all ranks
(every rank fires in turn at its reload rate); platoon fire = doctrine `controlled_volleys` 6 (stays under
word of command), French fire by ranks = 1.

## 3. Artillery by period

| Piece | Max / effective (m) | Case-shot (m) | rof /min | Crew | Mobility |
|---|---|---|---|---|---|
| Saker (5-6 lb), 1640s | 1,400 / ~600 | 250 | 0.3 (15-20 /h) | 6 | hired teams, placed before battle: walk 0.45 m/s, setup 10 min |
| Demi-culverin (9-10 lb) | 1,700 / ~700 | - | 0.2 (10-12 /h) | 9 | 16-20 horses/oxen: walk 0.3 m/s, setup 15 min |
| Swedish regimental 3-pdr | 900 / 400 | 300 | 1.0 ("8 shots to the musketeer's 6") | 4 | kept pace with the foot |
| Battalion 3-pdr, 1750s | 900 / 400 | 320 | 2.0 | 6 | moved by hand with the line |
| 6-pdr 1757 / Gribeauval | 1,300 / 640-825 | 420-450 | 1.5 (canister 2) | 8 | |
| 12-pdr 1757 / 1805 | 1,600-1,700 / 825 | 550 | 1.2 | 12-13 | 12-horse team |
| Prussian 12-pdr Brummer (Leuthen) | 2,000 / ~1,000 | 550 | 1.0 | 14 | slow: setup 3 min |
| 7-pdr howitzer | 1,200 | - | 1.0 | 9 | shell lobbed over friends |

Sources: ranges [V] napoleonguide table (artillery.md S1); 17th-c. point-blank/random ranges Norton 1628,
Eldred 1646 [M]; rates Hughes, Open Fire ch. 1 and Firepower p. 33 [M]; Gustavus's guns Roberts vol. 2
pp. 232-235 [M]; Brummer: Duffy, Frederick the Great: A Military Life (Leuthen) [M]. Muzzle velocities
(`mv`): 6-12 pdr 430-450 m/s, 3-pdr 420, Brummer 480, 17th-c. 380-390 (Hughes, Firepower pp. 14-16 [M]).

## 4. Fire over friends, plunging fire, reverse slopes (engine)

- **Bug (mask_exact):** `fire_clear` sampled each ray every 6 m, so a 2-3 m deep line was missed by most
  rays and a battery 100 m behind its own two-deep line fired straight through it
  (tests/guns_over_crest.json, level pair: 26% losses on the target in base). `mask_exact=1` clips the ray
  against each friend's box exactly.
- **traj_k:** per-weapon line of fire. Shell / indirect never masked; roundshot follows its arc (max ordinate
  g R^2 / 8 v^2: ~1 m at 400 m, ~4 m at 800 m, ~9 m at 1,200 m for a 6-pdr) from a 1.1 m muzzle and must
  clear heads by 1 m + 2 mrad; canister and musketry along the chord. Result: on level ground a gun cannot
  fire over its own line within ~1,200 m (as the drill books forbade), from a crest it can (Butterberg at
  Leuthen; Hughes, Open Fire). Guns masked in part fire in part. A battery's howitzers no longer fire shell
  on top of the whole battery's canister.
- **rev_slope_k:** the bounding part of a roundshot's path is lost where ground falls away faster than the
  ball descends (descent angle 4H/R + height difference / R), and a plunging ball only kills over 2 m /
  descent angle. Wellington's reverse slopes (Muir 1998 pp. 30-32 [M]; Hughes, Open Fire [M]).
- **prone_k:** the existing `reverse_slope` doctrine flag was never read by the engine. Now foot under it lie
  down when only guns are within 250 m and they are standing still: roundshot and musketry x 1/(1+3k),
  canister x 1/(1+k).
- Bodies wholly behind a crest are already out of terrain LOS and not fired at.

## 5. Known gaps

- Single battalions under a 16-gun battery break in ~15 min with ~15-20% loss (reverse_slope test) because of
  the constant unanswered-fire drain; Waterloo battalions endured hours. A morale question (unans_harm_k).
- 17th-c. dragoons have no mount/dismount transition; the library models the dismounted body.
- No caracole manoeuvre (approach, fire, wheel away): the 17th-c. horse simply charges or fires.
- Page references marked [M] need checking against the books.
