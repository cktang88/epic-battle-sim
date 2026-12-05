# Melee bouts, lulls, and breaking: research notes

Status: PARTIAL. Web budget (5 calls) was used up. Almost no quantitative source text was read in full. Most questions are "not found" in this pass. See "Gaps and next steps".

Grading key: [V] verified text read by me; [S] secondary summary (search-result snippet or a secondary description, not the primary text); [M] from memory (not used).

## Sources touched in this pass

| # | Source | What happened | Grade of what was obtained |
|---|---|---|---|
| 1 | Sabin, "The Face of Roman Battle", JRS 90 (2000) 1-17 | Located via search. Full-text copy at gwern.net (https://www.Gwern.net/doc/history/2000-sabin.pdf) is a scanned image PDF with no extractable text. Saved locally at /root/.claude/projects/-home-user-epic-battle-sim/2aa29b66-fd49-57a2-b99b-399b0bf27bf0/tool-results/webfetch-1795981569336-02av7t.pdf (needs OCR). | Nothing from the article body verified. |
| 2 | Zhmodikov, "Roman Republican heavy infantrymen in battle (IV-II cc. BC)", Historia 49/1 (2000) 67-78 | Located via search. Article text not reached. | [S] only, from a secondary description (see table below). |
| 3 | Goldsworthy, The Roman Army at War 100 BC-AD 200 (1996) | Located (OUP page https://academic.oup.com/book/47179). Text not reached. | Nothing verified. |
| 4 | Du Picq, Battle Studies (Project Gutenberg #7294) | Located (https://www.gutenberg.org/files/7294/7294.txt). Text not read. | Nothing verified. Book framing only [S]. |
| 5 | Caesar BG/BC; Muir on bayonets | Not searched (budget). | Not found. |

## Findings per question

### 1. Bout length (minutes)

- Not found as a number in any source read.
- [S] Zhmodikov, as described by a secondary commentary in search results: sword fighting was "sporadic and brief", while missile fighting was the dominant mode. Source: Zhmodikov 2000 (via secondary description, not the article).
- Not found: any minute figure for a continuous hand-to-hand clash.

### 2. Lulls and separation distance

- [S] Sabin, in press remarks reported in a search result (not the 2000 article): during the Second Punic War, far more time was spent throwing insults and missiles "from a distance of several yards" than in melee. The search result says the press remark could not be matched to the article's wording on lines separating.
- Not found: a pause duration between bouts.
- Not found: a measured separation distance from primary text.

### 3. Losing a bout: rout, give ground, or re-form

- [S] Wikipedia summary (search snippet): in the maniple structure, the gaps between maniples let a routed unit retreat through the gaps, with the next line then attacking. This is a description of formation design, not a melee-retreat rule. No distance or count given.
- [S] An essay on pre-modern battlefields (search snippet, not Goldsworthy): raises whether troops who had closed could disengage without routing and restore a "safety distance", and argues for a sustainable default state in protracted contests. A question posed, not a sourced finding.
- Not found: how many times a line could be driven back before breaking.
- Not found: a flank/rear, blocked-retreat, leader-death, or reserve trigger for turning a repulse into a rout, with any source.
- Not found in this pass for Goldsworthy's text on retreat and re-forming. The search returned only the book's scope and an unsourced reference to chapters 4-6.

### 4. Losses before a break

- Not found. No casualty figure for a body at the point of breaking (as opposed to pursuit losses) was obtained.

## Parameter table

| Parameter | Value | Range | Confidence | Source |
|---|---|---|---|---|
| Continuous melee bout length | not found | - | none | - |
| Qualitative: sword phase "sporadic and brief" | qualitative | - | low [S] | Zhmodikov 2000 via secondary description |
| Missile/insult exchange range (Second Punic War) | "several yards" | not quantified | low [S] | Sabin press remark, not the JRS article |
| Pause length between bouts | not found | - | none | - |
| Distance lines stand apart during lulls | "several yards" (vague) | - | low [S] | as above |
| Give-ground distance when losing a bout | not found | - | none | - |
| Number of repulses before rout | not found | - | none | - |
| Losses at break point | not found | - | none | - |
| Rout triggers (flank, blocked retreat, leader death, reserve) | not found | - | none | - |

## Implications for a sim

Only a few points are supportable, and none carry numbers:

1. Do not commit to a melee duration or lull length yet. Both are unsourced. Keep them as explicit TBD parameters with a flag, not defaults.
2. Missile and insult exchange at "several yards" is the only distance hint. It is a press remark and vague. Use it only as a provisional range for the pre-contact standoff, and mark it low confidence.
3. The qualitative point that sword fighting was sporadic and brief (Zhmodikov, secondary) suggests modelling bouts as short episodes separated by longer missile phases, rather than continuous contact. This is a structural suggestion, not a numeric one.
4. Losing a bout: the sources read do not establish "give ground N m and re-form" versus "rout". Do not hard-code either. Model it as a state with a placeholder, pending primary text.
5. Rout triggers: the candidate list in the research question (flank or rear threat, blocked retreat, leader killed, fresh reserve, losses) is a set of hypotheses from the brief, not from sources read here. Treat each as an ungraded design hypothesis to test or source.

## Gaps and next steps

- Sabin 2000: OCR the saved PDF (path above) or obtain the JSTOR text. This is the priority for questions 1, 2 and 3.
- Zhmodikov 2000: read the article directly. The secondary description is the only evidence so far.
- Goldsworthy 1996 ch. 5-6: read the battle chapters for retreat and re-forming wording.
- Caesar BG and BC: search the lines-drawing-apart and pause passages. Not searched.
- Du Picq Battle Studies (Gutenberg #7294): search "melee", "minutes", "charge", and the appendix "Memorandum on Infantry Battle". Not read.
- Muir, bayonet encounters: not searched.
- Wikipedia text on these topics: only snippet-level summaries seen. Not used as a primary source.

## Pass 2: Sabin, "The Face of Roman Battle", JRS 90 (2000) 1-17, read in full [V]
Read from an OCR of the JSTOR scan (pages as printed). Short quotations only.

**Duration (pp. 4-5).** "Livy explicitly describes particular Roman battles as lasting several
hours (e.g. 22.6, 23.40, 24.15, 25.19, 27.2, 27.12)"; Plutarch (Aem. 22) says Pydna "was decided
unusually speedily in just one hour"; Vegetius 3.9 says battles were usually resolved in two or
three hours; at Ilerda "an isolated contest between several cohorts of legionaries could indeed
last as long as five hours" (Caesar BC 1.45-7). Grand-tactical "internal clocks" (Cannae: the
cavalry beating the Roman horse and riding round) imply at least an hour.

**Casualties (pp. 5-6).** Krentz's hoplite figures: "the victors lost an average of 5 per cent
and the defeated side an average of 14 per cent". Victors "rarely suffered more than 5 per cent
fatalities even in drawn-out engagements" (p. 8). Ilerda, five hours: Caesar's cohorts 70 dead
and 600 wounded, the Pompeians 200 killed (BC 1.46). Jotapata, all day: Romans 13 dead, Jews 17
killed and 600 wounded (Josephus 3.150-4). Wounded far outnumber killed in a stand-up fight.

**Giving ground (p. 7).** "Infantry formations could give ground during combat ... without fleeing
altogether." Retrograde movements of "hundreds rather than tens of yards"; the Helvetii "fell
back no less than a mile after getting the worst of the initial clash, before resuming fierce
resistance" (BG 1.25-6). Some troops stepped back "gradually while still facing the enemy"
(Polybius 2.68-9; Appian BC 4.128); Celts sometimes ran and rallied once clear of pursuit.

**Mechanism (pp. 14-15).** Lines stood at a "safety distance" of a few yards; "the lines did
sporadically come into contact, as one side or the other surged forward for a brief and localized
flurry of hand-to-hand combat. The flurry of combat would end when one side got the worst of the
exchange, and its troops would step back to re-impose the 'safety distance' while brandishing
their weapons to deter immediate enemy pursuit." The final break: "the panic of the losing troops
due to the breaching of their line, a psychological shock such as the death of the general, or
the sheer accumulation of casualties and fatigue". Goldsworthy (Roman Army at War, as summarised
by Sabin p. 12): lulls to "catch their breath and replace wounded front-rankers" (Appian BC 3.68).
Zhmodikov (as summarised p. 14): long missile stand-offs, sword play "minutes or even just seconds".

| Parameter | Value | Range | Confidence | Source |
|---|---|---|---|---|
| Decided infantry battle, duration | 2-3 h | 1-5 h | Medium | Vegetius 3.9; Plutarch Aem. 22; Caesar BC 1.45-7 (via Sabin) [V] |
| Victor dead | <=5% | 1-5% | Medium | Krentz; Sabin p. 8 [V] |
| Loser dead in the fight itself (hoplite) | ~14% | - | Low-medium | Krentz via Sabin [V] |
| Wounded : killed in a stand-up fight | ~3-9 : 1 | - | Low | Ilerda 600:70, Jotapata 600:17 [V] |
| Ground given before a break | 100s of yards | up to ~1 mile | Low-medium | Sabin p. 7; BG 1.25 [V] |
| Bout length | "brief" | seconds-minutes | Low | Sabin p. 14 (qualitative) [V] |
| Step back after a lost bout | "a few yards" | - | Low | Sabin p. 14 [V] |
| Lull length | not found | - | - | - |

**Implemented (combat.rs, PROVISIONAL constants):** a face-to-face infantry bout ends when the loser
steps back `bout_step_m` (8 m) and both pause `bout_lull_s` (90 s); chance per minute `bout_end_k` x
push magnitude. Not available to a body taken in flank or rear or breached. Sim targets from this
doc: melee before a break of an hour or more; victors <=5% dead; wounded > killed.

## Pass 3: recovery between bouts (lull_, 2026-12-05)
Question: a line attacked in waves, when does it recover? Read: Sabin pp. 7, 12, 14-16 (same OCR) [V]; du Picq,
Battle Studies (Gutenberg #7294, local text) [V].

- **Where recovery happens.** Sabin p. 16: when flurries are not decisive, "sheer physical and nervous exhaustion,
  coupled with the killing or wounding of the key junior leaders ... would lead the two sides to separate back to the
  default stand-off"; packing and flank or rear attacks removed "their ability to re-establish the 'safety distance'
  and so to recover their cohesion and fighting effectiveness". The recovery is at the safety distance (a few
  yards), i.e. as soon as the blows stop, not when the enemy has gone far off.
- **Mutual pauses.** du Picq I.3: "that mutual weariness which brings about, with tacit accord, falling back for a
  breathing spell on both sides in order again to take up the battle"; the Combat of the Thirty, "a halt, a rest in
  the combat, when the two parties became exhausted". Goldsworthy via Sabin p. 12; Appian BC 3.68 (not re-read).
- **Fresh troops.** Sabin p. 7: the multiple-line system existed "to allow fresh troops to replace or reinforce tired
  ones in the front line itself"; the advantage of "fresh men fighting tired ones" belongs to the side that rotates.
- **Rates.** Not found: no source gives a recovery rate in a lull, a lull length, or a stand-off distance in metres.

| Parameter | Value | Confidence | Source |
|---|---|---|---|
| Recovery starts | when blows stop (at the safety distance) | Medium (qualitative) | Sabin p. 16 [V] |
| Mutual pause | both sides exhausted, tacit | Medium (qualitative) | du Picq I.3 [V]; Sabin p. 16 [V] |
| Defender's rest from enemy rotation | none | Medium (qualitative) | Sabin p. 7 [V] |
| Recovery rate in a lull | not found | - | - |

Engine use: `respite_k` (tuning.rs; audit/respite_report.md).
