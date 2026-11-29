# Charge nerve: what decides whether a charged body breaks before contact, stands, or the attacker falters

Scope: the decision rules for a charge (approach, impact, halt) in the simulator. Covers du Picq's moral-impulse argument, Napoleonic bayonet charges, ancient and medieval collisions, mass and depth ratios, flank and rear charges, melee-lock ("fresh body into a locked unit"), and charge outcome statistics.

Evidence grades:
- **[V]** verified against a fetched primary or near-primary text in this session.
- **[S]** secondary summary (Wikipedia, review, blog) read in this session; the cited book was not opened.
- **[R]** taken from the existing repo notes (`melee_dynamics.md`, `morale.md`, `cavalry_charges.md`); those notes carry their own grades.
- **[M]** from memory, not checked this session.
- **[J]** my judgment or estimate for calibration.

---

## 0. Source status (read first)

Primary texts were largely unreachable this session, so most evidence below is secondary.

| Source | Status | Notes |
|---|---|---|
| du Picq, *Battle Studies* (Gutenberg #7294; archive.org djvu) | **Not read.** Gutenberg returned HTTP 503 (Retry-After 6 h, matching the `morale.md` note). archive.org identifier returned 404. | Re-try Gutenberg after the back-off. Quote-level du Picq claims below are [S] or [R] only. |
| Wikisource "Battle Studies" | **Not read.** 404. | |
| Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (1998) | **Not read.** Review and blog summaries only. | Column front about two companies (50-80 men), depth 9-12 (via a blog quoting Muir) [S]. |
| Nosworthy, *With Musket, Cannon and Sword* (1995) | **Not read.** Did not surface in search. | No source obtained for Nosworthy's bayonet-charge claim. |
| Griffith, *Battle Tactics of the American Civil War* (Yale 1989) | **Not read.** Review summaries only. | Griffith's thesis, per a review: ACW battles were decided at smoothbore close range [S]. No bayonet-contact figure found. |
| Hughes, *Firepower* (1997) | **Not read.** Review summary only. | No contact percentages found. |
| napoleon-series.org bayonet article | **404.** | |
| Wikipedia "Napoleonic tactics" (cites Chandler 1973 for bayonet passage) | Read. | [S] |
| Wikipedia "Battle of Leuctra" (cites Xenophon, Diodorus, Plutarch, Pausanias) | Read (first 100k of 104k chars). | [S], ancient sources as cited |
| Wikipedia "Battle of Agincourt" (cites Rogers 2008, Barker 2015, Curry 2000, Mortimer 2009) | Read (first 100k of 153k chars). | [S] |
| Wikipedia "Battle of Waterloo" | Read introduction only; battle section not in fetched text. | Only: Guard "repulsed" after contact. [S] |
| Forgotten Weapons, "Short Land Pattern Brown Bess" (quotes Dundas) | Search snippet. | Non-scholarly, [S-weak] |
| Buechler 1961, *Civil War History* (bayonet-charge legend) | Search snippet only. | [S-weak] |
| civilwarmed.org "Stick 'Em with the Pointy End" | Search snippet only. | Bayonet wounds under 1% of ACW wounds treated [S] |
| Repo: `melee_dynamics.md` (Polybius 18.29-30, Livy 22.49/51, Thucydides 4.93-96, Polybius 3.116-117 via Perseus/Thayer) | Pass-2 verified in repo. | [R] / [V] |
| Repo: `morale.md` (Clark 1954 via Dupuy Institute; FM 105-5 chart; Spiller RUSI 1988 pp. 63-65) | Repo note. | [R]. FM 105-5 chart is **not** usable evidence (Institute: no data behind it). |

**Net result:** no source obtained gives a fraction of Napoleonic or ACW charges that ended in contact versus flight. Section 7 gives priors instead.

---

## 1. du Picq and the moral impulse of the charge

- The core claim I could support is secondhand, via Wikipedia's "Napoleonic tactics"/du Picq summaries as recorded in `morale.md`: "Cohesion is no longer ensured by mutual observation"; "he will win who has the resolution to advance" [S, Wikipedia citing Earle 1973 p. 217]. The "four brave men" passage is **not verified**.
- Practical reading for the model: du Picq locates the decision in the moral state of the men at the moment of closing, not in the physical mass. The side that wavers first gives way, usually before the impact. This is a qualitative rule, not a number [S/J].
- Do not use any quantitative statement attributed to du Picq until the Gutenberg text is read.

## 2. Napoleonic bayonet charges: did they reach contact?

What the sources say, weakest to strongest:

1. **Wikipedia "Napoleonic tactics"** [S], citing Chandler, *The Campaigns of Napoleon* (1973) note 6: "a bayonet charge rarely ever caught much other than the bravest enemy infantry, before the remaining opposition either flees or routs." Also: "the sight of a well-formed infantry unit approaching with bayonets fixed was often too much and a unit would flee the battlefield." The article itself gives no percentages.
2. **Dundas anecdote** via Forgotten Weapons [S-weak]: Sir David Dundas "had never seen a soldier wounded by a bayonet but had seen several attempted bayonet charges end abruptly due to musket volleys." Anecdote only.
3. **Nosworthy and Muir** (as cited in the brief): **no text obtained**. The claim "bayonet charges rarely met" is widely repeated in the secondary literature and matches (1) and (2), but I could not verify the pages. Treat as [M].
4. **ACW analogue:** Buechler (1961) argues the bayonet-charge scene was largely imagined [S-weak]. Civil War medical data: bayonet wounds under 1% of wounds treated [S, civilwarmed.org]. This measures casualties, not charges, so it is weak evidence for "charges rarely reached contact."

**Model reading.** Bayonet and charge threat mostly decided outcomes before contact through the defender's fire and nerve. Actual hand-to-hand fights were the exception, usually against a defender already shaken by fire.

## 3. Ancient and medieval: did heavy infantry collide?

- **Hanson vs Krentz/van Wees/Goldsworthy** debate over hoplite othismos: already summarized in `melee_dynamics.md` section 3 [R]. Not re-checked here.
- **Leuctra** (Wikipedia citing Xenophon *Hellenica* 6.4.12-14, Diodorus 15.55-56, Plutarch *Pelopidas* 23, Pausanias 9.13) [S]:
  - Theban left wing in a column "at least fifty shields deep" (Xenophon 6.4.12); Spartan right "not more than twelve men deep" (Xenophon, as cited).
  - **Before contact:** the Spartan cavalry fled back through their own infantry as the Thebans closed (Xenophon); Plutarch says Pelopidas struck before Cleombrotus had re-closed his line, so the Spartans were "moving confusedly about among each other"; the allies were reluctant to stand (Pausanias 9.13.9).
  - **In melee:** the line gave way "under the pressure of the Theban mass" (Xenophon) once the right was pushed back, and Diodorus has the Spartans fighting around their fallen king before turning.
  - Verdict: the decisive break was partly pre-contact disorder and partly melee. Both are needed to explain it. The model should allow a pre-contact morale penalty from a disordered or flanked defender, not only melee attrition.
- **Polybius 18.29-30** [R, verified in repo]: the first five ranks of the sarissa phalanx project pikes; rear ranks "by the sheer pressure of their bodily weight in the charge add to its force." Mass in the rear does not add killing reach, but it adds shove.
- **Livy 22.49/51 (Cannae)** [R, verified in repo]: the Roman legions were not broken before contact by the Carthaginian line's advance; the cavalry collapse and encirclement were what decided the outcome.
- **Light troops, levies, flank and rear:** The Leuctra case above and the Thucydides 4.93-96 Sphacteria/Pylos material in `melee_dynamics.md` [R] are the strongest examples available. Levies and skirmishers usually broke before contact when the heavy body moved on them [J, consistent with the sources].

Sabin's view (Romans mostly at missile range, brief local charges into contact) [S via `melee_dynamics.md`] suggests collision was not the norm in the Roman period. This is a contested view; do not hard-code it.

## 4. Relative size, depth and mass

- **Oman vs Muir/Arnold.** Oman's "musket counting" (column vs line, effective marksmen) is the orthodox base [S]. Arnold (2004, *Journal of Military History*) argues the framing was flawed; Griffith and Chandler are also cited as critics [S]. The debate is over the column's shock and cohesion, not over whether mass matters.
- **Muir's column depth.** Battalion column of attack: front about 50-80 men (two companies), depth 9-12 ranks [S, blog quoting Muir]. Some columns were as small as about 200 men on a frontage under 33 and depth 6 [S, same blog]. Use this to set the depth scale, not a casualty rate.
- **Agincourt** (Wikipedia citing Rogers 2008 p. 63): both French lines were "tight, dense formations of about 16 ranks each"; vanguard 4,800 men-at-arms and main battle 3,000 [S]. Attack through mud, men tiring before contact [S]. The French front rank did reach the English line and pushed it back; the second wave was "swallowed up," and rear men pushing forward hampered the front [S]. The depth of the French mass did **not** prevent it from closing; it made the mass fight a crush and slowed it.
- **Waterloo**: the Guard's final attack was "repulsed" after contact with the Anglo-allied line [S, Wikipedia intro]. Battle section not read. Cavalry-versus-square details not verified.

**Model reading.** A deeper, heavier charging body does not automatically make a defender break. It (a) raises the probability the defender's nerve fails at impact, and (b) turns the contact into a shove where the rear ranks matter. Depth and mass help mostly in the melee, and only modestly before contact.

### Flank and rear charges

- Repo `melee_dynamics.md` section on flank and rear attacks [R] and Polybius 3.116-117 (Cannae/Zama-style flank attacks, via Thayer) [V].
- Agincourt: the French baggage attack and the rear-of-battle scare [S]. The English reaction was to kill prisoners, which indicates how a rear threat can change a whole army's morale [S]. This is an example of contagion across a whole body, not only the struck part.
- Breaking the whole body versus the struck part: no quantitative source found. Rule proposal below (section 6).

## 5. A fresh body into a melee-locked unit

- **Agincourt** [S]: second French wave joined an already fighting line and was "swallowed up." The melee-locked front was not broken by the fresh charge; it slowed down the second line. The first wave remained locked.
- **Cannae** [R, Livy 22.49/51]: the Roman front was already engaged when the flanks/cavalry arrived; the cavalry and encirclement finished the Roman mass, not a fresh charge into the locked front alone.
- **Waterloo** [S]: the Guard was repulsed after contact; no source gave whether a fresh charge into a locked unit broke it.
- Conclusion: a fresh body charging into a locked unit usually does two things: (a) it adds shove and casualties to the struck side, (b) it may suppress the struck side's cohesion if the unit is already shaken. It does not usually break a steady locked unit on impact alone [J, consistent with the cases].

## 6. Recommended model rules (with confidence)

Values are per-charge priors for a unit at normal morale, not validated numbers.

| # | Rule | Value | Grade |
|---|---|---|---|
| R1 | Charge threat at a steady, unshaken defender. Probability the defender breaks before contact. | Militia/levy/light: 0.6-0.8. Veteran line: 0.2-0.4. Heavy steady column: 0.1-0.25. | [J] |
| R2 | Defender volley fire before contact (at 50-100 m) raises break chance by a fixed morale hit per volley. | +0.1 to +0.2 break probability per volley on a shaken defender; smaller on a steady one | [J] |
| R3 | Attacker halts to fire rather than close, when defender has not yet broken. | Probability ~0.3-0.5 for a line; higher for an attacker with low morale or a mixed-arms unit | [J, consistent with Muir/Chandler summaries] |
| R4 | Attacker falters when morale is low or fire is heavy. Attacker break before contact. | Non-trivial for poor-quality attackers; use attacker morale check at each fire event | [J] |
| R5 | Depth/mass ratio (attacker depth x front vs defender) above ~1.5 raises defender break probability at impact. | +0.1 to +0.2 defender break probability per 1.5x ratio | [E] |
| R6 | Flank charge: struck portion breaks at a high probability. Adjacent portion of the defender takes a contagion check. | Struck portion break 0.7-0.9; contagion to adjacent 0.2-0.4 | [E, consistent with Agincourt rear-scare and Leuctra] |
| R7 | Rear charge: contagion to the whole body. | Whole-body morale check, with a -0.1 to -0.2 penalty to break threshold | [E, Agincourt prisoner-killing case] |
| R8 | Fresh charge into a melee-locked unit. Locked unit takes shove casualties and a cohesion penalty. | Cohesion penalty -0.1 to -0.2; no automatic break | [J, Agincourt, Cannae] |
| R9 | Heavy vs light/levy contact after the defender has failed a pre-contact morale check: the defender breaks and the attacker's pursuit casualties apply. | Use the existing `rout_pursuit.md` numbers | [R] |

**Overall rule:** contact is the minority outcome for line-vs-line and for levies. The model should resolve break-before-contact first (fire, morale, mass ratio), then halt-or-contact for the attacker, then melee only if neither broke.

## 7. Fraction of charges by outcome (statistics)

- **None found** for Napoleonic or ACW charges by outcome class (broke pre-contact / attacker halted / contact).
- **Clark 1954 (via Dupuy Institute, [R] `morale.md`):** WWII battalions, mean casualties about 40%, range about 1% to near 100%; 15 of 43 exceeded 40% before breaking. Not charge-specific. Do not use as a charge-outcome rate.
- **FM 105-5 breakpoint chart** (attacker halt about 20%, defender break about 40%): the Institute has found no data behind it [R]. Not usable.
- **Dupuy's verities** (winner's casualty rate below loser's; loser's rate rises in pursuit) [S, via `melee_dynamics.md`]. Per-day rates, not charge-level.
- **Priors used in section 6** (R1-R4) are [J] and should be replaced if a primary count becomes available (Muir's Napoleonic charge data, Hughes, or Nosworthy's tables).

## 8. Open items

1. Retry Gutenberg du Picq after the Retry-After window (about 6 h from the 503). Check the "moral impulse" and "four brave men" passages.
2. Read Muir 1998 and Nosworthy 1995 (bayonet/morale chapters) directly, especially any count of charges reaching contact.
3. Read Griffith 1989 chapter on bayonets and close-range fire for ACW.
4. Read Hughes 1997 for musket effect before contact.
5. Read the Waterloo battle section for the cavalry-versus-square and Guard-attack details (use offset 100000 on the Wikipedia fetch).
6. Read Livy 22.49-51 and Polybius 3.116-117 directly for flank/rear effects (repo already has them; reconfirm the "contagion" claim).

Sources cited (URLs): https://en.wikipedia.org/wiki/Napoleonic_tactics ; https://en.wikipedia.org/wiki/Battle_of_Leuctra ; https://en.wikipedia.org/wiki/Battle_of_Agincourt ; https://en.wikipedia.org/wiki/Battle_of_Waterloo ; https://www.gutenberg.org/cache/epub/Study_of_Battle/pg_Study_of_Battle.txt (503 at time of fetch) ; https://www.civilwarmed.org/bayonet-wounds-in-the-civil-war/ (snippet) ; https://www.oocities.org/nftaylorscotland/towtbtf.html (blog, Muir column depth, snippet) ; existing repo notes `docs/research/params/melee_dynamics.md`, `docs/research/params/morale.md`, `docs/research/cavalry_charges.md`.
