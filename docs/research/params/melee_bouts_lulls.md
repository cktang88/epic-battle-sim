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
