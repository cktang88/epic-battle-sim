# Passage of lines: light troops give way to their own line; halt_feed_k re-gated

Tag pl_. Follows wall_assault_report.md (d19465c), which found the main cause of the Hastings stand-off: the
Norman infantry and knights pinned all afternoon against the backs of their own formed archer blocks. Two items:

1. a sourced passage of lines for missile men standing before their own advancing line (`screen_pass_k`,
   **adopted**);
2. the latent loose-body overlaps at Cannae that blocked `halt_feed_k` (**not reproducible on the current engine**;
   `halt_feed_k` re-gated and **kept at 0** for an audit rise).

## 1. Light troops give way to their own line (`screen_pass_k`)

### Root cause

`solid_for` makes every formed body solid to every formed friend unless one of them is passing lines
(`passing_lines`). The Norman archers stand in a formed `archer_block` (81-100 m wide, 2 deep) shooting about
170 m from the wall. The three archer commands cover the whole front from x 560 to 1450 with no interval wide
enough for an infantry or knight body. So `collide_len` stops the foot and horse at the archers' backs, and
nothing in the engine ever moves the archers out of the way. In seeds 2 and 3 (60 s snapshots), 59-64% of the
knights' steady body-minutes and 58-59% of the infantry's are spent in `Moving` or `Charging` without moving a
metre.

The probe in wall_assault_report.md made the archer blocks non-solid to friends. That has no source and leaves
bodies standing inside each other. The sources instead describe the light troops getting out of the way.

### Sources

- **Vegetius 2.17** [V, Latin, thelatinlibrary]: the ferentarii, archers and slingers "adversarios provocabant ante
  aciem praecedentes"; "si eorum virtute aut multitudine premebantur, revertebantur ad suos et post eos stabant";
  "excipiebant autem proelium gravis armatura".
- **Polybius 15.9.9-10** [V, Loeb on LacusCurtius]: the velites in the intervals of the hastati "to open the
  action" and, if forced back, to retire through the lanes to the rear.
- **William of Poitiers, Gesta Guillelmi II.17** [V, as read for wall_assault_report.md]: the foot came up behind
  the archers and crossbowmen; then "subveniunt equites et qui posteriores fuere fiunt primi" (the horse came up,
  and those who had been last became first).
- **Strategikon XII** and the Bayeux Tapestry [S]: light troops withdrawing through the heavy foot. Not
  re-verified here.

### Mechanism

Switch `screen_pass_k`, in movement.rs `screen_pass`, run at the start of the movement phase.

**Who gives way.** A formed body of light troops, meaning a unit type flagged `skirmisher` (in the data: "light
troops fall back before heavy contact"). It must be in the ranks, not in flight, not in hand contact, and not
already passing.

**When.** A formed friend is coming up behind it to close with the enemy. The friend must be:
- in mode `Attack`, acting `Moving` or `Charging`;
- not a light troop itself and not on a shooting style;
- not in contact;
- standing behind the light troops along its own front, with a step of a metre forward carrying its front into
  them.

**What happens.** The light troops fall back straight through that body to stand 1 m behind its rear rank.
- They do this as a passage of lines: `passing_base` is true while `screen_back` is set. The existing `solid_for`,
  `clear_step` and `relief_passing` exemptions apply, and the existing tail rule walks them clear of any line they
  end up standing in.
- They go at their own retiring pace (`Withdraw`).
- They step back facing the enemy rather than facing about. The first version faced about, and the audit's
  facing check counted it.
- At the point (or when broken, caught in contact or re-ordered) they take up their order again. If their order
  is to shoot, they come up behind the line and stand there. If a second line then comes up behind them, they
  give way to it in turn. That is WP's "qui posteriores fuere fiunt primi".

There are no new constants. The 1 m clearance and the one-metre look-ahead are the movement code's own contact
scale.

**Which bodies can change.** Only formed light troops change, so only Hastings (the Norman, Breton and
Franco-Flemish archer blocks) and Waterloo (formed riflemen and tirailleurs giving way to the columns and
cuirassiers behind them, e.g. "Charlet's tirailleurs gives way to 19e & 51e Ligne (column)") are affected. The
other 13 battles are byte-identical.

### Results

**Jam** (seeds 2 and 3, 60 s snapshots):

| | base | `screen_pass_k` |
|---|---|---|
| knights' steady minutes stuck | 59-64% | 8-9% |
| infantry's steady minutes stuck | 58-59% | 5-8% |
| infantry share of steady minutes in melee | 8-10% | 23-25% |

**Hastings, 16 seeds:**

| | base | `screen_pass_k` |
|---|---|---|
| battle fidelity | 63.6 | 64.8 |
| Norman wins | 8 | 8 |
| contact aspect (first version, which faced about) | 64.8 | 68.6 |
| `breton_rout` in its window | 38% | 94% |
| `k_horse_wall` | 0.95 | 0.99 |
| `k_long_assault` | 0.15 | 0.25 |

**Local A/B, 15 x 4 seeds** (on 9e98861): +9.6. Hastings +7.7, Waterloo +1.9, the other 13 identical.

**Pod A/B** on 746cd04 (adopted default against `screen_pass_k` 0): +8.5 at 4 seeds, +4.2 at 8, **+1.4 at 16 seeds** (threshold 20): neutral, not WORSE. At 16 seeds Hastings 63.6 -> 64.9 and Waterloo 75.9 -> 75.9; the other 13 battles are identical.

**Invariants:** inv 0 on 15 battles x seeds 1-4, with the switch alone and together with `halt_feed_k`. It was 0
again on Hastings and Waterloo seeds 1-4 at the landed defaults, after rebasing onto 4c36dd1 (Waterloo high_wall,
Thermopylae driven_k).

**Audit** (pod, seeds 1-4, 300 s snapshots, Hastings and Waterloo):

| metric | base | `screen_pass_k` |
|---|---|---|
| drift_idle | 0 | 0 |
| overlap | 0 | 0 |
| face | 74.0 | 73.1 |
| holes | 20.4 | 18.8 |
| face3 | 44.6 | 47.6 |
| idle_off | 5.2 | 6.8 |

I traced the face3 and idle_off rises to bodies the rule does not move:
- **face3.** Over Hastings seeds 1-4 the number of face3 body-snapshots is level, 1,351 -> 1,339. The rate rises
  because more bodies are now in contact, which takes them out of face3's denominator. The offenders are the same
  as at base: the knights' and fyrd's facing in the fight. Archers do not appear among them.
- **idle_off.** The rise is Breton and Flemish knights standing idle on the far side of the crest after the
  English army has broken (seed 4 at 14:00, for example). That is post-victory dispersal.

**Adopted:** default 1.

### Masked mechanism: the duke's rally

With the jam freed, the whole Norman army comes into contact in the first assault. In some seeds the Norman army
breaks at 11:00-12:00 on the share lost or fleeing (for example seed 2: 45% at 11:06). This is the historical
crisis: after the Breton flight "almost the whole line of the duke gave way" (WP II.17). It was then undone by
William riding among the fugitives bare-headed and rallying them, and the engine has no mechanism for that. The
engine's army break is final. That missing rally, not the passage of lines, is what now decides the Norman wins.

## 2. Latent loose-body overlaps and `halt_feed_k`

### The overlaps do not reproduce

wall_assault_report.md reported, with `halt_feed_k` 1:
- Cannae seed 2: friend_ovl 0 -> 102 (Velites 2 in the Triarii and Principes, "by march" and "by none");
- Cannae seed 3 with `wall_walk_k`: friend_ovl 8 (Numidian horse 2 by `give_way`).

I could not reproduce either:
- **At d19465c, the same code that report landed**, with `{"halt_feed_k":1}` and with
  `{"halt_feed_k":1,"wall_walk_k":0}`: `battlesim inv scenarios/cannae.json --seed 2` and `--seed 3` give
  friend_ovl 0. halt_feed does change the trajectory: disp_n 1,662,485 -> 1,513,423 and loose_room 56,347 ->
  42,313. Cannae seeds 1 and 4-8 are also 0.
- **On 9e98861** (after breach_once_k changed Cannae's trajectory), with halt_feed_k 1: inv 0 on all 15 battles x
  seeds 1-4.
- **On 9e98861 with halt_feed_k and screen_pass_k together**: inv 0 on all 15 battles x seeds 1-4.

The kw_ worktree's last commit has the same crates/ tree as d19465c. The most likely explanation is that the
measurement was taken on a build with another agent's uncommitted patch in it. At that time the main checkout's
binary differed from d19465c: Cannae s2 disp_n 1,871,573, which is the breach_once_k trajectory.

Without a failing case, no movement change was made for item 2. A speculative edit to `uncrowd` would be untested.

From reading the code, the class of failure is clear. A loose body of men is exempt while it marches (`transit`,
this tick or the last). Once it halts on ground its formed friends leave too small for its men, `uncrowd` walks
it out at its pace, one tick at a time. Every tick until it is clear counts. The onset label is "none" when uncrowd
finds no way within its 40 m search, or "give_way" when it moves but the body is still crowded. If the overlap
reappears, the fix belongs in the halt itself: a loose body should not end its march, or its fire stand-off, on
ground where `loose_room` is negative. Exempting it longer would only hide the overlap.

### Re-gate of `halt_feed_k`

| test | result |
|---|---|
| inv | 0 on 15 x seeds 1-4 (alone, and with `screen_pass_k`) |
| local A/B, 15 x 4 (alone) | -12.9, neutral at threshold 40; Hydaspes -13.2, Pydna -8.6, Hastings +6.8, Thermopylae +6.6 |
| Hydaspes, 16 seeds | 72.2 -> 68.6 (Indian wins 2 -> 4) |
| Pydna, 16 seeds | 86.0 -> 83.3 |
| pod A/B, both switches against both off | +6.9 at 4 seeds, -6.5 at 8, **+0.6 at 16 seeds** (threshold 20): neutral |

**Audit** (pod, 15 x seeds 1-4, 300 s snapshots):

| metric | base | `halt_feed_k` | both |
|---|---|---|---|
| drift_idle | 0 | 0 | 0 |
| overlap | 0 | 0 | 0 |
| face | 427.6 | 419.9 | 414.8 |
| holes | 88.6 | 80.4 | 79.5 |
| face3 | 187.6 (14.4%) | 196.0 (16.2%) | 197.2 (16.7%) |
| idle_off | 23.6 | 30.3 | 33.0 |

The idle_off rise is spread over Cannae (0.6 -> 2.5), Hydaspes (1.6 -> 3.7), Zama (1.2 -> 3.4) and Gaugamela. I did
not trace it.

**Not adopted:** it stays at 0. The overlap that blocked it is gone, and the A/B and invariants pass. But the
realism audit's face3 and idle_off are worse and untraced, and the rules block adoption on an audit rise. Next
step: trace the idle_off examples at Cannae, Zama and Hydaspes. If they are post-break idle bodies, as at Hastings
under `screen_pass_k`, the rise is not the switch's, and `halt_feed_k` can be adopted.

## Landing

| file | change |
|---|---|
| crates/sim/src/tuning.rs | `screen_pass_k` (default 1); halt_feed_k doc updated (stays 0) |
| crates/sim/src/world.rs | `Element::screen_back` |
| crates/sim/src/movement.rs | `screen_pass`; `passing_base` true while `screen_back` is set; step back facing the front |

Debug: `BSIM_DEBUG_GIVE=1` prints "screen t=... X gives way to Y". Each passage also logs a `screen_pass` event.

**Tests:** `cargo test --release -p battlesim` passes.

## What remains

1. **The duke's rally** of a giving-way army (WP II.17). This is what now decides Hastings.
2. **`halt_feed_k`**: trace the audit's idle_off and face3 rise.
3. **The loose-body halt-in-a-crowd class** (section 2). Nothing to fix until it reproduces.
4. **Knights behind their own infantry** (not missile men). WP has the horse come up through the foot too. Under
   this rule only light troops give way. The heavy foot does not, and no source found here says it opened its
   files for the horse.
