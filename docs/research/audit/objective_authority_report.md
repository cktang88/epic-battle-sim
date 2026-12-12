# Who ordered the next attack at Pydna?

The [river guard](../../../scenarios/pydna.json) sends itself an immediate attack on
`mac_thracians` at 15:00 with pursuit disabled. Its parent `roman` has no attack order.
The [earlier audit](silence_audit.md#handoffs) traced the guard's next assignment to
`obj_taken_k`. It brought Perseus' horse into contact despite Livy 44.42.2
(`k_cav_never`). That account describes the horse escaping unhurt. It gives no order
for the guard to stand still.

## Where the sender disappears

[ScriptEntry](../../../crates/sim/src/scenario.rs) names the issuer in `from`, defaulting
to the recipient's parent. In [command.rs](../../../crates/sim/src/command.rs),
`dispatch_order` sends immediate orders straight to `set_order`. For delayed orders the
issuer affects courier travel and staff time. Neither [Message nor ActiveOrder](../../../crates/sim/src/world.rs)
retains the sender. The origin numbers establish precedence. The `from_parent` flag
records a cascade. When the objective falls, `leader_ai` looks up a live superior.
Level 2 permits that officer to send the guard onward even while holding, on the
assumption that the officer ordered the original attack.

## Command-phase comparison

A guard finishes an attack on a named outpost with pursuit disabled. The outpost
is gone, the guard is idle at its assigned station, and a fresh enemy stands 600 m
away. The table covers 36 cases. Immediate and delayed delivery agreed in every pair.

| Parent posture | Original sender | Level 1 | Level 2 (default) | Experimental level 3 |
|---|---|---|---|---|
| No order or Hold | Guard | Old attack remains | Parent redirects | Guard holds locally |
| No order or Hold | Parent | Old attack remains | Parent redirects | Parent redirects |
| Attack | Either | Parent redirects | Parent redirects | Parent redirects |

The [regression tests](../../../crates/sim/tests/objective_authority.rs) protect the
superior's ability to redirect a completed attack and prevent reassignment while
the original enemy stands or a new one is within reach. Both builds passed. The
isolated experiment also checked superseding withdrawals to the guard and its parent,
a cascade, reissued orders and pursuit enabled or unspecified.

In the temporary build only, an explicit self-addressed attack without pursuit ended
in a local Hold with its original precedence when the named enemy was gone and the
superior had no attack. Simply skipping redirection leaves the old Attack in force.
Ordinary initiative runs on Hold, after a Move or without orders.

## Scope and open evidence

Across 241 scripted attacks in the 15 training files, 146 name the immediate parent,
44 a higher ancestor, 22 another command outside the ancestor chain, 19 omit the
sender and ten name the recipient. Only three
self-addressed attacks explicitly disable pursuit. They are Pydna's `rom_guard`
and `rom_pael`, and Pharsalus' `cae_fourth`. The last acts on Caesar's prearranged
signal. Self-addressing alone cannot establish independent authority.

[Hydaspes](../../../scenarios/hydaspes.json) entries 24–26 (zero-based) named the
unknown sender `macedonian` for two moves and one attack. All three now name
`mac_army`, the same parent that courier dispatch used as its fallback. The loader
rejects unknown senders and still accepts omitted ones. All 15 training scenarios
and 61 test scenarios loaded with terrain through `Scenario::load` and `World::new`.
The [order design](../../design/engine_architecture.md#orders-and-movement-contracts)
calls for preserving issuer and authority separately through delivery and execution.

The experiment changed four of the 36 cases. No historical replay, score comparison
or invariant sweep tested it. The live engine has no level 3 behavior for this rule.

## A later order naming the same command

The default engine used to choose the nearest part of an enemy command as soon as a
follow-up courier set out. A replacement attack inherited that choice whenever it
named the same enemy. In the [two-group fixture](../../../crates/sim/tests/obj_next.rs)
the groups stand at x = 800 and 1,600 m. The replacement aimed 400 m short of the
command centre at x = 1,200 m, whether it arrived before or after the follow-up.

Now only an accepted follow-up selects the nearer group. A replacement clears
that choice and retains its own destination on the next target refresh. Both
delivery orders pass. This corrects the effect of a courier without deciding
who had authority to issue the Pydna order. The legacy timing remains available
with `obj_next_k=0`.
