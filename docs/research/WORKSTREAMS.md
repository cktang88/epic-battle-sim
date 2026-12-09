# Workstreams: who is on what (read before starting work)

Parallel sessions each own one workstream. Before starting something new, check this list: do not take up a
battle, mechanism or switch another session owns. If your work turns up something in another session's area,
write it in the "Handoffs" list below instead of doing it. The coordinator keeps this file and assigns the next
workstream when one finishes.

## Active (2026-12-09, re-aimed 07:20 UTC at disposition and contact: audit/where_points_go.md)

| Session | Workstream | Owns (do not touch elsewhere) | Report |
|---|---|---|---|
| S1 disposition audit (was forward selection; screen stopped 2026-12-09) | Suite-wide: every disposition check with facing or position z > 2 classified (fugitives sampled as the command / engine facing at the halt or in contact / grading frame), then general fixes. See audit/where_points_go.md A | Disposition sampling in the scorer; engine facing when halted or out of contact; grading-frame corrections (sourced) outside Hastings, Zama, Cannae (hand those off) | audit/disposition_audit_report.md |
| S2 Hastings | Shield wall endurance: gap creep, fugitives' route, answering fire, leader deaths | Hastings scenario; router_geo_k, lead_size_k, hold_station_k, helpless_geo_k, barred_act closing | audit/circ_hastings_report.md (Deep pass 6) |
| S3 Zama / army break | The army-break rule with an untouched reserve; the second line's elite rating; then strike_room_k | Army-break rule (morale.rs army terms); Zama scenario; strike_room_k | audit/army_break_report.md |
| S4 Cannae | The frontal exchange, the crescent's give, the pocket | Cannae scenario; melee exchange inputs (fatigue per striker, crush, depth); near_level_k, klisis_k | audit/cannae_exchange_report.md |
| S5 detached manoeuvres | Reserve and flank strokes that never land or land early (Hydaspes Coenus, Cannae Hasdrubal, Pharsalus fourth line, Gaugamela baggage, Austerlitz guard, Agincourt rear, Cynoscephalae tribune): hold, release, route, speed. where_points_go.md C | Trigger/release of reserve and flanking orders; route-finding and march of detached commands; those checkpoints (Cannae and Zama scenario files: coordinate with S3/S4) | audit/detached_manoeuvre_report.md |
| S6 approach tempo | Why first contact comes 25-90 min early across the suite: deployment time, dressing halts, skirmish screens, march rate in battle order (sourced). where_points_go.md B | Approach and deployment pace (movement.rs advance speeds, dressing halts, skirmish-screen phase); first-contact checks | audit/approach_tempo_report.md |

## Done

| Workstream | Result |
|---|---|
| S6 Austerlitz, Hydaspes, Leuctra | Austerlitz turn now waits for the centre to be won (a816a73): 24 seeds 74.6 -> 75.6. Left wing melted by the army drain (handed to S3). Hydaspes' worst checkpoints are grading clock/frame mismatches. Leuctra: own-fugitive disorder breaks heavy foot before contact (unowned). audit/austerlitz_hydaspes_leuctra_report.md |
| S5 Cowpens (Deep pass 3) | British companies break at ~18% loss in contact because contact withholds all recovery even from winners. `win_rec_k` (at 0) fixes that: +2.4 at old defaults, -2.7 at current (Americans then break at ~20%). BSIM_DEBUG_ROUTLOSS added. audit/circ_cowpens_report.md |
| Combined switches (coordinator) | Group 1 + footing on by default (70fa4d7): mean 78.6 -> 79.5. Everything on at once: -41. audit/combined_switches_report.md |

## Handoffs (found by one session, belongs to another or to nobody yet)

- (from S6, for S3) Austerlitz: the standing army drain (m_army_drain x side demoralization, ~1.0 before the break
  and ~1.8 after) routs the Allied left 4-6 km from the centre within 5-15 min, out of contact (Rjazan Musketeers
  0.62 -> 0 in 7 min); with break_news_k the left is never beaten (Austerlitz 72.6). `break_word_k` (landed at 0,
  a863293: the break's shock, drain and retreat go by sight or the chief's courier) is yours to measure or drop
  (austerlitz_hydaspes_leuctra_report.md 1.4).
- (from S6, unowned) Leuctra: heavy hoplites disordered by their own fugitives break before a frontal charge
  (combat.rs era_k 0.35 on p_break; s from steadiness incl. cohesion); 3 of 5 Cleombrotus misses.

- `lat_push_k` breaks a friend-overlap invariant (Waterloo s3, `give_way`): unowned.
- (from S4) Cannae's hastati lose the shove on striker density: `push_men` takes `engaged_men`, so Gauls at a 0.8 m
  file push with 2.5 men a metre against the hastati's 1.1 (cannae_exchange_report.md 2-3). With `pack_push_k` 1 the
  hastati hold but stay ~16% short, so the crescent never gives. `strike_room_k` (S3) is the lever; Cannae wants it.
