# Smoothbore musket and rifle fire, 1600-1865: research notes for model parameters

Status: partial. Web search and fetch were the only sources. Most primary texts (Hughes, Nosworthy, Muir, Scharnhorst 1813, Linderman, Griffith) were not reachable, so many figures below come from secondary summaries and are marked as such. Confidence labels:

- **High**: a primary or peer-reviewed source was read directly.
- **Medium**: a reputable secondary source (encyclopedia, museum, or established site) that cites something.
- **Low**: forum posts, student papers, blogs, or figures from memory that could not be checked this session.

Each figure names its source and says whether it was read directly or taken from a secondary summary.

---

## 1. Hit rates on test ranges and battlefield-to-test ratios

### 1a. Test-range data actually read

| Source | Range | Target | Result | Confidence |
|---|---|---|---|---|
| Thierbach, *Die Geschichtliche Entwicklung der Handfeuerwaffen* (Dresden 1886; Graz reprint 1965), vol. 1, p. 115, as summarized in Krenn, Kalaus & Hall (1995) | 75 m | 30 m x 2.13 m (battalion frontage), 60 shots | 36/60 = 60% | Medium (read via a secondary article) |
| same | 150 m | same | 24/60 = 40% | Medium |
| same | 225 m | same | 15/60 = 25% | Medium |
| same | 300 m | same | 12/60 = 20% | Medium |

Krenn, Kalaus & Hall say the Graz tests suggest Thierbach "may have been optimistic". Thierbach combined several trials into one standardized figure, and the target is a battalion-width frontage, not a single man. These are **battalion-frontage hit fractions**, not per-man hit probabilities.

Krenn, Kalaus & Hall, "Test-Firing Early Modern Small Arms," *Material Culture Review* 42 (1995), art. 9, at https://journals.lib.unb.ca/index.php/MCR/article/download/17669/22312 (read directly):

- Muskets fired at 100 m at a rectangular target 167 cm x 30 cm, usually about 18 shots per weapon.
- Only one musket (STG 1288, rifled) hit significantly better than chance.
- Scatter area exceeded the target for 4 of 13 guns tested, and was nearly as large for 2 more.
- Six of ten long-barrelled weapons hit the target only by random variation.
- Pistols at about 30 m hit 85% and 99% at short range.
- Lethality of spherical balls falls sharply with distance and most kinetic energy is lost within about 30-50 m.
- The table with per-weapon hit probabilities is an image and was not readable.

Stanage (2002), "The Rifle-Musket vs. The Smoothbore Musket," Indiana University class paper, as cited in Wikipedia "Rifle musket" (https://en.wikipedia.org/wiki/Rifle_musket), read via a secondary article:

| Weapon | Range | Hit fraction |
|---|---|---|
| smoothbore | 200 yd | 42-48% |
| smoothbore | 300 yd | 18% |
| rifle musket | 300 yd | 46-58% |
| rifle musket | 500 yd | 24-42% |

Confidence: **Low** for the source (an undergraduate paper), but the figures are at least consistent with the next row.

Picard (1800) Charleville trial, as reported in the Wikipedia "Napoleonic tactics" search snippet: 60% at 82 yd, 40% at 164 yd, 25% at 225 yd. Primary text not found. **Low**.

Scharnhorst 1810 trials (Prussian, eight musket types, wooden targets 6 ft x 100 ft at 100-600 paces, several thousand balls). Source: a paywalled blog (tacticalnotebook.substack.com) that cites Scharnhorst's 1813 *Über die Wirkung des Feuergewehrs*. Hit percentages were not readable. Reported secondhand: the French musket was most accurate at 100 paces, and the British and Swedish muskets scored more hits at 200 paces than at 100, attributed to firing high. **Low**.

**Not found:** Prussian 1790s canvas-target trials (no primary source located); the Minié trials (Huger report at Harper's Ferry, 1853-54, exists in the archive.org copy but was not read); the 1846 British trials; the Hughes *Firepower* test-range numbers.

### 1c. Muzzle velocity

- Krenn, Kalaus and Hall, "Material culture and military history: test-firing early modern small arms", *Material Culture Review* 42 (1995), read in text (the per-weapon table is an image, not read): the Graz Landeszeughaus fired 13 genuine arms of 1571 to after 1750 in 1988-89 with chronographs at 7.5-8.5 m and 24 m; muzzle velocities were "surprisingly high, averaging 454 m/s", "ten of the 13 were between 400 and 500 m/s" (source: Kalaus in Krenn, *Von alten Handfeuerwaffen*, 1989, p. 66). Confidence: **High** for the aggregate, **Medium** for applying it to service cartridges in battle.
- Roberts, Brown, Hammett and Kingston assumed 1,500 ft/s (457 m/s) for the Brown Bess and could not reach it with modern powders (summary at bowvsmusket.com, secondary). Benjamin Robins (1742) measured 1,600-1,700 ft/s (secondary, same page). Confidence: **Low-Medium**.
- Model: 420 m/s for every smoothbore flintlock musket (Napoleonic `musket`, linear `musket_1750`), the low half of the Graz band because a service cartridge with windage shoots slower than a test load. The linear musket had 300 m/s with no source; reconciled to 420 (data-bug hunt, 2026-12). `mv` only sets the arc of the ball over friendly bodies (fire masking), not hit or kill rates.

### 1b. Battlefield-to-test and rounds per casualty

| Figure | Source | Value | Confidence |
|---|---|---|---|
| Vitoria (1813), British: about 800 rounds per casualty, i.e. about 0.125% per shot | Nosworthy, *Battle Tactics of Napoleon and His Enemies* (1995), p. 205, as cited in a blog | 0.125% | Low (secondary) |
| Guibert's assumption | cited in the same blog | 1 in 500 (0.2%) | Low |
| Hughes, casualties per 100 shots, all battles | Hughes, *Firepower* (1974), as cited in a Reddit summary | 1 to 15 per 100; Napoleonic norm 3 to 5 per 100 | Low |
| Gohrde (1813), Hanoverian battalion | Hughes, as cited in a blog | 27 casualties from 66 French muskets at 70 yd (41%) | Low (a single case, and the 41% is casualties per shot, not hits per shot) |
| Murfreesboro (ACW) | Rosecrans, via a Civil War forum | 145 shots per casualty | Low |
| ACW general estimate | Confederate officer, via forum | 400 rounds per enemy killed | Low |
| ACW general estimate | secondary forum citing Guelzo | 250-300 shots per casualty | Low |
| ACW general estimate | secondary | about 240 rounds per casualty, and above 1,000 in others' estimates | Low |

**Key discrepancy:** Nosworthy's Vitoria figure (0.125% per shot) and Hughes's Napoleonic norm (3-5 per 100 shots) differ by a factor of about 25-40. Hughes's figure is per shot at battalion scale; Vitoria is a whole-army figure that includes many shots at no effective range. The simulator should carry a range, not one number.

Linderman (*Embattled Courage*, 1987) and Griffith (critic of the rifle's battlefield impact) were not read. Griffith is cited in secondary material as arguing the rifle did not change engagement outcomes.

**First volley against later ones: searched, not found (dcw_, 2026-12-02).** The engine's `first_volley` is 2.0 on
`musket` (napoleonic.json) and `musket_1750` (linear.json), 1.5 on the rifles. It multiplies the hit chance for
30 s after a pause in fire of more than 90 s, and it stacks with the controlled-volley accuracy of 1.3 (first two
volleys of a formed body with officers, combat.rs `acc_ctl`), so an opening volley hits at 2.6x the `p_at` table.
The `fire_sigma` path (off) caps the same care at 1.2 (`first_volley.min(1.2)`). **Both 2.0 and the 1.2 cap are
unsourced.** Checked for a quantity:
- Encyclopedia of the American Revolution, 'Muskets and Musketry' (rev. H. E. Selesky; encyclopedia.com, read
  [S]): 'The first volley in any battle always tended to be the most effective, because soldiers would take time
  before going into action to load and carefully ram the first round in place'. No figure.
- Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (1998): the first round of fire 'by far the
  most effective', declining steadily after it (search summary only; text not reachable) [U]. No figure.
- Hughes, *Firepower* (1974), secondhand only: Fontenoy about 25% from one British volley (assumes all the
  battalions' losses fell to it), Minden under 2% per volley. Neither is a first-to-later ratio.
- Blackmore, British infantry firepower 1642-1765 (PhD thesis, core.ac.uk): not reachable (403). Nosworthy: no
  passage found. Forum 'misfires double each volley': unsourced, not used.
The later decline is already carried by `misfire` (every shot) and smoke (`vis_smoke`), so a large first-volley
factor partly double-counts it. Not changed: no sourced value. Open engine item in BATTLE_TODO.

**Root cause and fix (`first_care_k`, adopted, fv_, 2026-12-02).** How the terms compose in combat.rs
(`compute_fire`, linear path; `fire_geo`/`fire_sigma` are off), per shot:
`p = p_at(r) x fire_mult x target_mult x cover x vis_smoke x vis_fog x qual x first_mult x acc_ctl x elev`, and
shots = firing men x rof x rof_ctl x drill x condition x (1 - misfire).
- `first_mult` = `first_volley` (2.0) while `first_left` > 0, i.e. for 30 s after a pause in fire of more than 90 s.
- `acc_ctl` = 1.3 for the first `controlled_volleys` (Napoleonic/early modern 2) of a steady or shaken body
  with officers, with `rof_ctl` 0.6; after them fire at will, `acc_ctl` = 0.75 + 0.25 x discipline (0.875 at
  discipline 0.5). The opening volley is therefore at 2.0 x 1.3 = 2.6x the table, and about 3x the later fire
  of the same body before any smoke.
- `vis_smoke` = 1/(1 + 0.6 x smoke along the line of fire): the first volley is fired in clean air and later ones
  in the smoke the line itself makes (env.rs smoke field), so the clean-air part of the premium already emerges.
- `misfire` is a constant per shot (0.15): the engine has **no fouling** and no rise of misfires with rounds
  fired, so the clean-piece part of the premium is not modelled at all (not counted twice: counted 0 times).
- The `p_at` table (0.12 / 0.07 / 0.035 at 0 / 50 / 100 m) is average battle practice: it sits on Hughes's
  battle norm of 3-5 casualties per 100 rounds at 100-200 yd (1b, secondhand) and the data audit's
  "per shot at a standing target, average quality, no first volley" (data_audit.md). It is not a
  later-volley floor that a first-volley factor should lift.

So `first_volley` ("loaded, aimed, clear air", data.rs) counted the aim under command (`acc_ctl`) and the clear air
(`vis_smoke`) a second time. The sources name four causes and no figure for any of them:

| cause | source | engine term | figure |
|---|---|---|---|
| careful first load, rammed before the action | Selesky, Encyclopedia of the American Revolution 'Muskets and Musketry' [S] | none | searched, not found -> 1 |
| aim under word of command, then fire at will | Muir 1998 (search summary) [S]; Person, WHN [S] | `acc_ctl` 1.3 vs 0.75 + 0.25 d | (existing) |
| clear air, best visibility | Nosworthy 1995 pp. 203-204 via Palouse Wargaming Journal 2012 [S]; Wikipedia 'Napoleonic tactics' [S] | `vis_smoke` (smoke field) | emerges |
| clean piece, misfires rise after the first volley | Palouse (Nosworthy) [S]; ScotWars 'Smoothbore Musketry' [S] | none (misfire constant) | searched, not found -> 1 |

Searched for a first-to-later volley ratio, this pass: Hughes, *Firepower* (1974): archive.org copies
`firepower00hugh` and `firepowerweapons0000hugh` are lending-only, text and search-inside refused; secondhand
(ScotWars, TMP): about 5% of rounds within 200 yd, up to 10% at close range, Minden under 2% per volley,
Fontenoy 25% from one volley: **no first-to-later ratio, searched, not found**. Nosworthy, *Battle Tactics of
Napoleon and His Enemies* pp. 203-204 (via Palouse [S]): 'the first volley was usually the most accurate and
delivered with the greatest care'; no figure, **searched, not found**. Muir, *Tactics and the Experience of
Battle* (archive.org `tacticsexperienc0000muir`, lending-only): **searched, not found**. Haythornthwaite
(*Weapons and Equipment*; *Napoleonic Infantry*): **searched, not found**. A TMP forum estimate of 8, 4, 2, 1%
for successive volleys at 100 paces (derived by a poster from Chippawa and Albuera) is [U] and not used.

With `first_care_k` 1 the weapon's `first_volley` no longer multiplies the hit chance (nor, on the `fire_sigma`
path, the aim); the opening-volley premium is what the modelled causes give: 1.3 / (0.75 + 0.25 d) = 1.49 at
discipline 0.5 (1.3 at d = 1) before smoke, times the clean-air ratio once the line is in its own smoke. Measured
at Cowpens, seed 1 (all militia fire is controlled and opening): militia casualties per shot 11.2% -> 7.5% at
20-60 m and 11.2% -> 6.0% at 60-120 m; at 0-20 m 11.6% -> 10.7% (the table's 0.12 at the muzzle). The two
unmodelled causes (care of the load, the clean piece) stay open: a fouling/misfire-rise term needs a sourced rate
(the 'clean every 8-10 shots' manual is a forum attribution, 2).

---

## 2. Rates of fire, misfires, and degradation

| Parameter | Value | Source | Confidence |
|---|---|---|---|
| Drill rate, Brown Bess (optimum) | 4-5 rounds/min | historyofwar.org, "Brown Bess (UK)" (https://www.historyofwar.org/articles/weapons_brown_bess.html), read directly | Medium |
| Actual field rate, Brown Bess | 2-3 rounds/min | same | Medium |
| Drill cadence | one shot every 15 s (about 4/min) | same | Medium |
| Realistic cadence | one shot every 20-30 s (2-3/min) | same | Medium |
| Highly trained soldier, theoretical | one shot every 15-20 s until fouling forces cleaning | Wikipedia "Napoleonic tactics" (fetched directly; no inline citation for this sentence) | Medium-low |
| Veteran battle rate, sustained | 3-4/min (forum and secondary) | forum | Low |
| Rifleman vs musket | rifle about 2/min, musket about 3/min (British) | Wikipedia "Rifle musket", no inline citation | Low |
| Misfire rate, Brown Bess | 20-40% | historyofwar.org | Medium |
| Misfire rate, 1777 Charleville | about 1 in 6 (about 17%) | Ross, *From Flintlock to Rifle* (1979), p. 25, as cited in Wikipedia "Napoleonic tactics" | Medium |
| Misfire rate, personal experience estimate | 1 in 20-1 in 30 | forum | Low |
| Powder and ball per cartridge | 6-8 drams powder, 1 oz ball | historyofwar.org | Medium |

Degradation over a firefight: the sources agree that the rate falls and misfires rise after the first few volleys, due to fouling, flints wearing, and smoke. The specific numbers in the brief (flint replacement every 20-30 shots, ramrods dropped, sore shoulders) were **not** verified in any source read. Fouling cleaning every 8-10 shots is attributed to an unnamed manual cited on a forum; treat as **Low**.

Proposed model values (design assumptions, not verified):
- Sustained battle rate in the first 10 rounds: 2.0-3.0/min.
- Degrading to 1.0-1.5/min after 20-30 rounds, and to 0.5-1.0/min under sustained combat.
- Misfire probability: 0.15 (range 0.05-0.30), rising with damp weather and worn flints.

Rifled weapons: Pennsylvania and Baker rifles, and the Civil War rifle musket, are not covered by sources read. Rifle musket rate of fire: British sources say about 2-3/min (Low); Minié rifle loaded from the muzzle at the same pace as a smoothbore (general knowledge, Low).

---

## 3. Fire systems

Verified or secondary:

- **Effective range for man-sized target, smoothbore:** 50-70 yd (46-64 m); line infantry normally began volleys inside about 100 yd (Wikipedia "Napoleonic tactics", secondary). **Medium**.
- **First-volley effect:** several sources (unattributed in the Wikipedia snippet) say the opening volley was most effective, because targets were most visible and soldiers loaded with more care. **Medium-low**.
- **Platoon fire:** Warfare History Network (Person) says platoon firing improved officers' fire control and accuracy compared with firing by complete ranks. **Low-medium**.
- **Fire by rank:** forum sources say ranks firing in sequence left a window of vulnerability because reloading was too slow. **Low**.
- **Volleys degenerating into fire at will:** Muir (*Tactics and the Experience of Battle*) is the cited source, but the passage was not read. A Revolutionary-era source (Weapons and Warfare) says volley effectiveness fell when fire became uncontrolled "running fire". **Low**.
- **Kneeling front rank:** not verified in any source read.
- **Holding fire until close range:** Bunker Hill "whites of their eyes" attribution is disputed (secondary summaries, e.g. J. L. Bell, Mental Floss). Cowpens, Maida, Albuera, and Waterloo returned no sources in this session. **Low** for all.
- **Closer opening range means more damage:** Wikipedia "Napoleonic tactics" and secondary commentary; cavalry exploited the final 50 yd. **Medium-low**.

No primary source was read for rank count or the duration of volleys before breakdown. The brief's figures on these points should be treated as design assumptions.

---

## 4. Firing high, smoke, and target effects

- Scharnhorst 1810, as reported secondhand (see 1a): British and Swedish muskets scored more hits at 200 paces than at 100, attributed to firing high. **Low**.
- Krenn et al.: scatter area exceeded the target for many guns, confirming that a large share of shots goes wide or high. **Medium**.
- Smoke: secondary sources say continuous volleys reduced visibility as smoke choked the battlefield, reducing aimed fire later in an engagement. **Low-medium**.
- Dense columns vs lines and rear-rank overshoot hits: not verified. Model assumption only.

---

## 5. Ammunition

- Cartridge content (Brown Bess): 6-8 drams powder, 1 oz ball (historyofwar.org). **Medium**.
- Rounds carried per man: not verified. From memory (**Low**): British line infantry about 60 rounds (36 in the pouch plus reserve), French about 60 cartridges, Union ACW infantry about 40 rounds. These should be checked against Haythornthwaite or Muir before use.
- Resupply and running out: not verified.

---

## 6. Wounded:killed ratios and lethality

- Krenn et al.: lethality falls sharply with distance for spherical balls. **Medium**.
- Wounded-to-killed ratio for small arms: not found in any source read. From memory (**Low**), ACW overall wounded-to-killed about 3:1 to 4:1; Napoleonic ratios lower, not verified.
- Share of hits that are lethal: not found.

---

## Recommended model values

Single-man target hit probability is not directly supported by these sources. The values below are a calibrated proposal; the "source basis" column says what each rests on.

| Parameter | Recommended | Range | Confidence | Source basis |
|---|---|---|---|---|
| Per-shot hit fraction, battalion frontage, 75 m | 0.60 | 0.45-0.70 | Medium | Thierbach via Krenn et al. |
| Per-shot hit fraction, battalion frontage, 150 m | 0.40 | 0.30-0.50 | Medium | same |
| Per-shot hit fraction, battalion frontage, 225 m | 0.25 | 0.15-0.30 | Medium | same |
| Per-shot hit fraction, battalion frontage, 300 m | 0.20 | 0.12-0.25 | Medium | same |
| Smoothbore, man-sized target at 50-70 yd (46-64 m) | 0.05-0.10 per shot | 0.02-0.15 | Low | design assumption from effective-range statements |
| Battlefield casualties per shot, massed volley at effective range | 0.5% | 0.1%-2% | Low | range spanned by Nosworthy (0.125%) and Hughes (3-5 per 100) |
| Rifle musket hit fraction, 300 yd | 0.50 | 0.45-0.60 | Low | Stanage (2002) |
| Rate of fire, first 10 rounds | 2.5/min | 2.0-3.0 | Medium | historyofwar.org; Wikipedia |
| Rate of fire after 20-30 rounds | 1.2/min | 0.5-1.5 | Low | design assumption |
| Misfire probability | 0.15 | 0.05-0.30 | Medium | historyofwar.org; Ross 1979 |
| Flint replacement interval | 25 rounds | 15-35 | Low | not verified |
| Rounds carried, line infantry | 60 | 40-60 | Low | memory; verify |
| Rounds carried, ACW infantry | 40 | 40-60 | Low | memory; verify |
| First-volley bonus | none beyond the modelled causes (`first_care_k`, 1b) | 1.0-1.5x | Low | design assumption from unattributed sources; the controlled-volley aim and the smoke give 1.3-1.5x before smoke |
| Wounded:killed ratio, small arms | 3:1 | 2:1 to 4:1 | Low | memory; verify |

---

## Unresolved gaps and next steps

1. Hughes, *Firepower* (1974): obtain the text for the test-range table and the casualty-per-shot figures. This resolves the discrepancy between 0.125% and 3-5%.
2. Nosworthy, *Battle Tactics of Napoleon and His Enemies*, pp. 203-207: verify the Vitoria 800-round figure.
3. Scharnhorst 1813, *Über die Wirkung des Feuergewehrs*: primary hit tables for 1810.
4. Muir, *Tactics and the Experience of Battle in the Age of Napoleon*: volley degradation and fire-at-will.
5. Haythornthwaite: ammunition carried and resupply.
6. Linderman, *Embattled Courage* (1987), and Griffith: ACW rounds per casualty.
7. Huger's Harper's Ferry report (1853-54): Minié trial hit rates (archive.org copy located).
8. Cowpens, Maida, Albuera, Waterloo: British hold-fire orders, from a specialist source.

**Status of the follow-up pass:** a later research pass attempted items 1-8 above, but the turn's web search allowance was exhausted before any query ran (the search tool returned a budget-exhausted notice on its first five calls). No item was closed, no source was read, and no confidence label or figure in this file was changed. The search can be resumed in a follow-up turn with a higher `CLAUDE_CODE_MAX_WEB_SEARCHES_PER_SESSION`.

## Sources cited

- Krenn, P., Kalaus, P., & Hall, B. (1995). "Test-Firing Early Modern Small Arms." *Material Culture Review* 42, art. 9. https://journals.lib.unb.ca/index.php/MCR/article/download/17669/22312
- Thierbach, M. (1886; Graz reprint 1965). *Die Geschichtliche Entwicklung der Handfeuerwaffen*, vol. 1, p. 115 (as cited in Krenn et al.)
- historyofwar.org, "Brown Bess (UK), small arms of the Napoleonic Wars." https://www.historyofwar.org/articles/weapons_brown_bess.html
- Wikipedia, "Napoleonic tactics." https://en.wikipedia.org/wiki/Napoleonic_tactics
- Wikipedia, "Rifle musket." https://en.wikipedia.org/wiki/Rifle_musket
- Nosworthy, B. *Battle Tactics of Napoleon and His Enemies* (1995), pp. 203-207, as cited in a blog (not read directly).
- Hughes, B. P. *Firepower* (1974), as cited in secondary sources (not read directly).
- Stanage, J. (2002). "The Rifle-Musket vs. The Smoothbore Musket." Indiana University class paper, as cited in Wikipedia "Rifle musket".
- Ross, S. T. *From Flintlock to Rifle* (1979), p. 25, as cited in Wikipedia "Napoleonic tactics".
- tacticalnotebook.substack.com, "The Accuracy of Prussian Muskets" (paywalled; partial read only).
