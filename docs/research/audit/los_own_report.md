# Line of sight: only the viewer's own feature is skipped (los_own_k)

Base: origin/main 784f473. Code: `terrain.rs` (`Terrain::los_k`, unit test `los_own_tests`; `los` keeps the old rule),
`tuning.rs` (`los_own_k`, default 1), the three sight calls in `morale.rs` and `tactics.rs` pass the switch. Found in the Waterloo outline work
(land_cover.md 7.6, k_bulow_lobau).

## 1. The fault

`Terrain::los` walks the sight line in cell steps and lets each cell with a sight-blocking ground (`block_h > 0`:
forest, light_woods, town, orchard, ...) cut the visibility by its `los_atten`. A cell was exempt when its ground
*type* equalled the type under the viewer or under the target:

```rust
// Obstacle cover only counts if it isn't the cell the viewer/target occupies (edge of wood).
if ki != ka && ki != kb {
```

The intent (the comment) is the edge of a wood: a man standing in a wood sees out of it, and is seen in it. The
test compares types, not features, so a man in *any* wood saw through *every* other wood of the same type along the
line, and a body in a village through every village. At Waterloo, a Prussian gun in the Bois de Paris saw Lobau's
men through the Bois du Ranson and the old misplaced wood quadrilateral (land_cover.md 7.6: k_bulow_lobau needed
both the old wood and no wood under the arrival points to return to 16:34).

## 2. The fix

Skip only the run of the viewer's own ground type that starts at the viewer and goes out along the line, and the
run of the target's type that ends at the target. Once the line has left the viewer's feature, a later patch of the
same type screens like any other ground. A concave wood that the line leaves and re-enters screens on re-entry:
the trees there are between the two men. No new constant. `los_own_k` 0 restores the old rule.

Unit test (`los_own_tests`): a viewer 55 m inside wood A, open ground, wood B of the same type 100 m deep, open
ground, a target at 555 m. Old rule: visibility 1.0. New rule: below 0.05. With wood B removed, both see each
other (1.0 both ways), as before.

## 3. Gate

- **A/B, 15 battles x 24 seeds (local, seeds 1-24, fastrel binary, `BSIM_TUNE={"los_own_k":1}` against `{}`):**
  summed delta -0.34 (threshold +-16): not WORSE. Austerlitz 77.13 -> 76.89, Waterloo 81.52 -> 81.42; the other
  13 battles bit-identical at every seed (fidelity and every checkpoint equal in the eval JSON). The pod was
  unreachable (HTTP 404), so the A/B ran locally in 4-seed chunks.
- **Invariants:** `battlesim inv` on 15 battles x seeds 1-4 with the switch on: 0 on every count.
- **Realism audit**, seeds 1-4, the two battles that change (main's scenarios):

| metric | Waterloo base | switch on | diff (base sd) | Austerlitz base | switch on | diff (base sd) |
|---|---|---|---|---|---|---|
| face3_pct | 25.07 | 27.62 | +2.55 (2.49) | 27.15 | 27.48 | +0.33 (2.55) |
| face2_pct | 33.25 | 34.57 | +1.32 (3.10) | 35.62 | 35.25 | -0.38 (1.80) |
| idle_off | 0.24 | 0.24 | -0.00 (0.03) | 0.36 | 0.42 | +0.05 (0.22) |
| holes | 3.39 | 3.19 | -0.20 (0.63) | 2.29 | 0.98 | -1.30 (0.24) |
| spread | 11.07 | 10.77 | -0.30 (0.51) | 14.22 | 13.60 | -0.62 (1.86) |
| drift | 0.14 | 0.16 | +0.02 (0.04) | 0.16 | 0.14 | -0.02 (0.05) |

  Within the seed spread except Austerlitz holes, which is better. Waterloo face3 +2.6 points is one sd: watch it.

## 4. What changed in the two battles

Waterloo, 16 seeds (main's scenario): 81.79 -> 81.75. The largest checkpoint moves are under two standard errors
(picton_killed 0.43 -> 0.29, dp_donzelot_ridge 0.77 -> 0.64; k_plancenoit 0.74 -> 0.69). Austerlitz: villages and
woods of one type now screen each other; no checkpoint moved beyond noise at 24 seeds.

## 5. Open

- Feature identity by connected component (a flood fill of the map's features) would also exempt a concave wood's
  far lobe; the run along the line is the physical rule (trees between the men screen), so it is not done.
- The skip applies to the first and last runs only; a viewer at the edge of a wood looking *along* its edge sees
  through the whole wood. Unchanged from before.

## 6. Landing note

The gated build carried the switch as a `Terrain` field; the revert guard refused it because the field had to be
added to two test constructors that a recent commit (8aefbf5) wrote. The landed form passes the switch to
`Terrain::los_k` from the three callers instead. Waterloo and Austerlitz seeds 1-2, eval JSON: the landed binary at
its defaults is byte-identical to the gated binary with `{"los_own_k":1}`.
