# a1 (`m_loss_k`) against the breakpoint data: a docs-only proposal

Status: proposal. No engine change. Asked for by the Hastings phase pass (circ_hastings_report.md, phase section),
which found that the English shield-wall bodies break at 11-25% loss after 15-30 min of melee.

## 1. What the engine has

- tuning.rs: drain per minute = `m_loss_k` x (loss rate / `m_loss_ref`), with `m_loss_k` 0.03 and `m_loss_ref`
  0.01 (1% of the body's men per minute). It is documented as UNSOURCED, the engine's tuned value.
- Recovery: `rec_k0` 0.02/min toward the target (morale_cohesion.md 9.1, 7), cut under fire or face to face.
- Rout: front morale < `th_rout` 0.25. Waver: < `th_waver` 0.38. A fyrd body starts at about 0.89 (Hastings
  traces, seed 1 E5 at 09:52).

## 2. The rate law integrates to a breakpoint

A drain linear in the loss rate, with no recovery, integrates to a term in cumulative loss alone:
∫ m_loss_k (dL/dt) / m_loss_ref dt = (m_loss_k / m_loss_ref) x L, whatever the duration. With today's values that is
3.0 morale per unit loss fraction. The margin from 0.89 to `th_rout` 0.25 is 0.64. So the loss term alone breaks a
body at L = 0.64 / 3.0 = **21% loss**. Recovery adds to that for slow losses and nothing for fast ones.

The rate form is a breakpoint hypothesis in Helmbold's sense: a side "gives up the battle when its personnel
casualty fraction reaches a certain level" (Helmbold, *Decision in Battle: Breakpoint Hypotheses and Engagement
Termination Data*, RAND R-772-PR, 1971, abstract [V], rand.org/pubs/reports/R0772.html). Given a breakpoint B and the
start margin, `m_loss_k` is derived, not tuned:

    m_loss_k = (M0 - th_rout) x m_loss_ref / B

## 3. The breakpoint data that could be reached

- Helmbold R-772 (1971). Abstract read [V]. The full text (DTIC AD0729769) returned 403 here, and the archive copy
  was blocked by the proxy. Not read.
- A secondary reading of R-772's figures (defense-and-freedom.blogspot.com, "Breakpoints in land battles", May
  2016) [S, a blog's reading of unlabeled figures; low confidence]. It reports 1,080 battles:
  - winning defenders lost up to 20% in about 90% of battles, and 20-25% in about 5%;
  - failed attackers lost under 40% in over 90%;
  - in 612 attacker wins, about 90% of the losing defenders lost up to about 40%.
- morale_cohesion.md section 2 (already in the repo): ancient line 15-25% (low confidence), Napoleonic 25-40%,
  Clark's WWII battalions 40% mean over a range of 1-100%.
- Helmbold, *Personnel Attrition Rates in Historical Land Combat Operations* (CAA, April 1996, DTIC ADA308506),
  which uses CDB90. Only its chapter list was read (dupuyinstitute.org, 2024-04-04) [S]. No numbers.

These are whole-engagement fractions. They already include everything that happened in those battles: flank
attacks, shock, the press, fatigue and the news of other bodies.

## 4. What this says about Hastings

- B = 21% from a1 alone lies inside every range above (defender 10-25%, ancient 15-25%). **On this evidence a1 is
  not the outlier.** A held defender breaking at 20% is the data's own centre.
- The bodies break earlier (E5 at 16.6%, E3 at 19.8%, two of eight by cohesion collapse at 10.7-24.8%) because the
  other terms stack on top. In the eight pre-army-break routs, the loss term L is 28% of the drain. The press (U,
  26%), push and shock (X, 16%), flank (F, 9%), suppression (S, 8%) and contagion (C, 6%) add the rest.
- The breakpoint data are cumulative fractions measured with all of those effects included. Calibrating L alone
  to B, then adding the other terms, double counts. Either:
  - (a) derive L to B and make the other terms describe only what the breakpoint data do not (an enemy in the
    rear, a broken front), or
  - (b) derive the sum: the expected total drain of a body in an ordinary held fight (loss + push + suppression)
    at its breakpoint equals the margin.
- What breaks the wall at Hastings is how fast its losses come, not how many. The sources' wall stood about seven
  hours (William of Poitiers; Florence: "from the third hour until dusk"). The traced bodies lose 16-20% in 15-30
  min, a rate of about 0.6-1%/min. Under a breakpoint law the question is the casualty rate (combat.rs lethality,
  another agent's area), not a1.

## 5. Proposal

1. Read R-772's tables (Helmbold's defender/attacker x winner/loser casualty-fraction distributions) and CDB90
   (`casualty fraction at termination`, defender and attacker, by era), when a route to DTIC exists.
2. Put option (b) behind a switch: `m_loss_k` = margin x `m_loss_ref` / B_def. B_def is the median losing-defender
   fraction from R-772 for pre-gunpowder engagements, if R-772 splits them out. If it does not, use the
   all-battle figure and document the era gap.
3. The other terms keep their own sources but are checked against the same data. A body in an ordinary frontal
   fight should not break, on average, below the losing-defender median.

No values are changed by this document.
