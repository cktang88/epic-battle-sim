# Morale effects of reinforcements and reserves (ancient to Napoleonic)

Scope: what arriving or committed troops do to the morale of the side receiving them and of the side that sees them, plus the effect of a reserve held in rear, of an expected reinforcement that does not come, and of false alarms. Read first and not repeated: `morale_dynamics.md` (D1-D13, incl. D4 local-win fragility, D9 relief/reserve, D10 leader address) and `morale.md`.

Grades: **[V]** = primary text read in this run (Polybius 15 via LacusCurtius/Thayer; Caesar *BC* 3 via MIT text; Livy 8.8 via Perseus; du Picq local copy). **[S]** = secondary: Wikipedia wikitext (Waterloo, Marengo, Zama), with the cited author noted where the article quotes one. **[M]** = my inference. **[U]** = unresolved / not found.

No source read here gives a per-minute or per-hour morale rate for a reinforcement. Every number below is either a [S] coefficient from the Dupuy summary (LOW) or absent.

---

## 0. Source status

| Source | Status | Used for |
|---|---|---|
| Caesar, *BC* 3.93-94 (MIT text, `civil.mb.txt`) | [V] | Pharsalus third and fourth lines |
| Polybius 15.14 (LacusCurtius/Thayer, Perseus-style numbering, section numbers approximate) | [V] | Zama: Laelius and Masinissa return; Hannibal's Italian veterans held back |
| Livy 8.8 (Perseus/Thayer, translation) | [V] | Triarii as last reserve; proverb *res ad triarios rediit* |
| du Picq, *Battle Studies*, local copy | [V] | Supports, reserves, isolation, contagion. Several battles unnamed in the extracts |
| Wikipedia, Battle of Waterloo (wikitext) | [S] | Prussian arrival, Zieten, Grouchy, Napoleon's rumour dismissal |
| Wikipedia, Battle of Marengo (wikitext) | [S] | Desaix's arrival, Melas's report |
| Wikipedia, Battle of Zama (wikitext) | [S] | Pre-battle Masinissa arrival, third line not used for counter-attack |
| Jomini, Napoleon, Ney, Melas, Wellington | Only as quoted in the above articles | [S] quotes, not primary reads |
| Dupuy 1979 reinforcement factors | Summary only, via `morale.md` | [S, LOW], campaign-level |

Not fetched (budget): Jomini *Précis* or *Art of War* on reserves; Napoleon's own post-Waterloo statements on Grouchy; Bülow/Zieten unit records; Marbot on Waterloo; Clausewitz on reserves.

---

## Q1. Arriving or committed troops: effect on receiving side and on the enemy

**Waterloo, Prussian arrival at Plancenoit and Zieten.**
- Timing [S, Waterloo wikitext]: Napoleon saw the first Prussian columns about 13:15, "4 to 5 mi away from his right flank, about three hours march." Bülow's brigades attacked Lobau at about 16:30; Zieten's I Corps engaged about 18:00. Sighting-to-contact gap is roughly three hours.
- Effect on the French [S, quoting Uffindell and Corum 2002, p.233]: the French expected Grouchy from Wavre; when Zieten appeared instead, "the shock of disillusionment shattered French morale" and "the sight of Zieten's arrival caused turmoil to rage in Napoleon's army."
- Cascade [S]: Durutte's division, about to be charged by Zieten's cavalry reserve, retreated; "the rest of d'Erlon's I Corps also broke and fled in panic" as the Guard attacked. The sequence is flank arrival, then a unit already engaged breaks, then the decisive attack fails.
- Guard [S, Prussian history quoted in article]: the Old Guard in Plancenoit "began to withdraw" once Witzleben's manoeuvre threatened their flank and rear. Then "La Garde recule" went through the French lines (article's quote of the panic), and Wellington's general advance followed.
- Effect on the Allies: Wellington's dispatch credits Bülow's flank operation as "decisive" [S, quoting Gazette]. Parkinson (2000) and Steele (2014), both quoted in the article, disagree on the Prussian share but agree that the arrival "diverted vital reinforcements" and forced Napoleon to accelerate his attack.
- Jomini (1864, pp.223-224, quoted in article) lists "the arrival, skilfully combined, of Blücher" as the most influential of four causes [S].

**Marengo, Desaix.**
- Desaix's arrival about 17:30 "stabilized the French position"; the 9th Light Infantry delayed the Austrian advance and the army reformed [S]. Desaix was killed.
- Melas "mistakenly believed that the battle was over before the arrival of Desaix" (article caption, [S]).
- Kellermann's cavalry charge then routed the Austrian pursuit [S].
- Melas's own report [S, quoted]: Kellermann's charge "broke the soldiers and ... smashing the courage of the troops." This is the enemy's account of the effect; it credits the cavalry, not Desaix alone.
- Berthier's 1804 *Relation* (quoted [S]) presents the retreat as calculated. Treat as self-serving.

**Zama, Laelius and Masinissa returning (Polybius 15.14) [V].**
- The Roman cavalry had driven off the Carthaginian horse and pursued. The infantry contest was "for long doubtful, the men falling where they stood." Then "Massanissa and Laelius, returning from the pursuit ... arrived providentially at the proper moment." They attacked Hannibal's army from the rear: "most of the men were cut down in their ranks" and the rest fled.
- Polybius reports Hannibal's Italian veterans "remained in their original position" through the early phase (15.14, early sections [V]).
- Wikipedia [S, quoting Sabin "in the nick of time"]: the Carthaginian line collapsed under the rear attack; the Carthaginian third line did not counter-attack (see Q2).
- Pre-battle arrival [S, Lazenby 1998]: Masinissa reached the Roman camp with about 10,000 Numidians while Hannibal was marching into position; Hannibal had believed the Romans were not yet joined by the Numidians [S].

**Pharsalus, Caesar's fourth and third lines (*BC* 3.93-94) [V].**
- 3.93: Pompey's cavalry, having enveloped the right, was checked by Caesar's fourth line of six cohorts. "They instantly rushed forward and charged Pompey's horse with such fury, that not a man of them stood"; the horse fled to the mountains, the archers and slingers "were all cut to pieces," and the cohorts "attacked [the infantry] in the rear."
- 3.94: "At the same time Caesar ordered his third line to advance, which till then had not been engaged ... new and fresh troops having come to the assistance of the fatigued, and others having made an attack on their rear, Pompey's men were not able to maintain their ground, but all fled."
- Pompey, on seeing the cavalry broken and "that part of his army on which he reposed his greatest hopes thrown into confusion, despairing of the rest, he quitted the field" [V]. The loss of the decisive element is followed by the commander's own withdrawal. Compare `morale_dynamics.md` D2/D3.
- Self-serving element [V]: Caesar says he had declared to his soldiers that "the victory ... must have its beginning from those six cohorts." Treat the attribution to the reserve as Caesar's account.

**Livy 8.8 (Roman triplex acies) [V].** This is a description of the system, not a battle narrative. The triarii, the last line, "were resting on one knee under their standards ... giving them the appearance of a bristling palisade." They rose and closed their companies "as the last hope of the army" once the hastati and principes had fallen back through them. Livy gives the idiom: if the principes also failed, they "slowly retired to the triarii, which has given rise to the proverbial saying ... 'matters have come down to the triarii.'" No morale rate; the idiom shows the reserve was understood as the crisis signal.

**du Picq on the reserve's effect on the receiving side [V].**
- The unengaged ("supported") and the engaged differ: "Passive spectators of danger ... without being supported by the animation of the struggle ... placed under the moral pressure of the greatest of anxieties. Often they could not stand it until their turn came; they gave way." Relief by ranks keeps "the rest as a support or reserve outside of the immediate sphere of moral tension."
- Isolation: "Man felt himself too isolated ... The first men, who believed themselves no longer supported, could no longer endure uneasiness: they wheeled about and the rest followed."
- Contagion from the rear [V]: "the contagion of flight spreads from the last ranks to the first" when rear ranks turn to "assure themselves of their supports."
- Use of reserves in a rout (local text, battle not named in the extract, source Polybius): "the horsemen of Hasdrubal, in the rear, attacked the reserves ... Demoralized and not feeling themselves supported, the ranks engaged followed them."

---

## Q2. Knowledge of a reserve behind you

- **du Picq [V]:** the reserve's value is as "support," and the troops in front feel it. "The groups, like the individuals, were always concerned about their support." Supports or rallying points "can maintain themselves only if they are well-organized and serve as supports" (local text, modern firepower context). No rate.
- **Jomini [S, quoted]:** no reserve-knowledge statement found in fetched material. [U]
- **Napoleon [S]:** "in war, morale is everything" (Roberts 2001, quoted in Waterloo article, also Napoleon's gossip dismissal, Q3). The article notes the Old Guard as "a final reserve and to protect Napoleon" [S]. No measure of the effect on the line.
- **Zama [S]:** Hannibal's Italian veterans, the third line, were "some distance back" at the critical moment; the fleeing men and corpses blocked a clean charge (Bahmanyar, Goldsworthy, quoted). A reserve not committed may not steady the line it is meant to support. [S]
- **Waterloo, Ney [S, quoted from Ney's dispatch]:** the Guard's retreat "was not a total rout, nor the cry of *sauve qui peut*, as has been calumniously stated in the bulletin." Self-interested; use only for the claim, not as evidence of effect.

**Model reading:** the knowledge of a reserve steadies the line through *supports* (du Picq: men who see supports hold; men who think themselves isolated break). The evidence does not give its size. [U for magnitude]

---

## Q3. Expected reinforcements that do not come; false alarms

- **Grouchy (Waterloo) [S].** Before leaving Ligny (16 June) Napoleon had sent Grouchy with 33,000 men after the retreating Prussians. At 13:15 on 18 June Napoleon saw Prussian columns; he ordered Soult to tell Grouchy to attack the Prussians. Grouchy "had been executing Napoleon's previous orders ... and was by then too far away." Grouchy's subordinate Gérard advised him to "march to the sound of the guns," but Grouchy stuck to his orders. Soult's letter reached Grouchy "after 20:00." The French army fought without the reinforcement it expected [S].
- **Inverted expectation [S].** The French "were expecting Grouchy" and instead got Zieten. The shock came from the *mismatch* of expectation and arrival: "disillusionment" (Q1).
- **Dismissed alarm [S, Barbero 2005, quoted].** Napoleon's brother Jérôme reported gossip overheard in Genappe that the Prussians would march from Wavre. Napoleon said the Prussians "would need at least two days to recover and would be dealt with by Grouchy." The French commanders "had no information about the alarming proximity of the Prussians." Here the alarm was dismissed, not acted on. This case shows the commander's assessment, not the visibility of the threat, decided the response.
- **Marengo [S].** Melas believed the battle was over before Desaix arrived. An enemy's false belief about the reserve can cause a premature attack or a premature rest.
- **Dust clouds and rumour.** No fetched source gives a dust or rumour case with an effect. [U]

**Model reading:** an expected reinforcement is a *belief state*, not a force. Its absence (Grouchy) or unexpected presence (Zieten) produces an effect on the side that held the expectation, while the enemy's expectation can be exploited. The sources give no magnitude. [U]

---

## Q4. Dependence on distance, visibility, size, freshness and announcement

| Factor | Evidence | Grade |
|---|---|---|
| **Distance / time to contact** | Prussians seen at 4-5 mi, about three hours' march (Waterloo) before engagement. Gérard's "sound of the guns" advice shows hearing as the cue for a reserve's commitment. | [S] |
| **Visibility** | French saw the Prussians at Lasne-Chapelle-Saint-Lambert before they engaged. Effect is at sighting and again at contact (Zieten's arrival). | [S] |
| **Size relative to the force** | Dupuy 1979 (summary): reinforcement at full effect if at least half the unit's size; 0.5x for one-half to one-quarter; 0.25x for one-quarter to one-tenth. These are combat-effectiveness coefficients, not morale, and are campaign-level. | [S, LOW] |
| **Fresh vs fatigued** | Caesar 3.94: "new and fresh troops having come to the assistance of the fatigued" (the decisive phrase). Zama: Roman principes "struggled to hold the line" until supported (Liddell Hart, quoted [S]). | [V] for Caesar; [S] for Zama |
| **Position: flank or rear vs front** | Rear attacks broke the line at Zama (Polybius) and Pharsalus (Caesar). Flank arrival at Waterloo. du Picq on flank/rear threats: "terror" and "contagion" from the rear ranks. | [V] and [S] |
| **Announcement / commander's words** | Caesar's speech to his soldiers before Pharsalus (his own account). Wellington's dispatch credits Bülow (self-serving). Napoleon's dismissal of the Prussian rumour. Marbot/Archduke at Wagram (in `morale_dynamics.md`). No measured effect. | [V] and [S]; effect [U] |

---

## Mechanisms a sim should model

Each row: what it depends on, type, and any number with its source. "None" means no source gives one.

| # | Mechanism | Depends on | Type | Number and source |
|---|---|---|---|---|
| R1 | **Arrival shock to the enemy.** A fresh force reaching the flank or rear of an engaged enemy drops that enemy's morale beyond its losses. | Arrival position (flank/rear); whether the enemy is already engaged; whether the arrival was expected | Trigger on arrival at contact range | None. Waterloo (Zieten, [S]); Pharsalus (Caesar 3.94, [V]); Zama (Polybius, [V]) |
| R2 | **Expectation mismatch.** When the side expected a friendly reinforcement and an enemy arrives in its place, the drop exceeds the plain arrival shock. | Belief state of each side; arrival identity | One-time shock at arrival | None. Waterloo, "disillusionment" [S, Uffindell & Corum] |
| R3 | **Sighting before contact.** A reinforcement seen at distance acts on the enemy before it engages; the gap is a time parameter. | Sighting range, terrain, visibility; sighting-to-contact time | Trigger at sighting, second trigger at contact | Gap about 3 h (Prussians, 13:15 to 16:30) [S, Waterloo]. Morale value: none |
| R4 | **Support and isolation.** Units feel steadier when supported and more threatened when isolated, du Picq's "moral pressure." | Count and proximity of unengaged supports in a radius | Continuous while in contact | None. du Picq [V] (qualitative) |
| R5 | **Contagion from the rear.** When rear ranks give way or turn, the front follows. | Rear-rank condition; whether flight is visible to the front | Trigger, then propagates through the line | None. du Picq [V] |
| R6 | **Fresh-for-fatigued relief.** Fresh troops committed to a fatigued engaged unit restore its fighting condition and morale. | Fatigue of the engaged unit; freshness of the reserve | Reset on commitment | None for morale. Caesar 3.94 [V]. Dupuy 1.0/0.5/0.25 by relative size [S, LOW, combat effectiveness] |
| R7 | **Commitment cost.** Committing the last reserve removes its steadying effect and, if it fails, drops the commander's morale (Pompey's withdrawal). | Reserve availability; whether the commander sees the reserve fail | Decays when committed; one-time commander shock | None. Caesar 3.93-94 [V]; Livy 8.8 "last hope" [V, description]; Old Guard, Waterloo [S] |
| R8 | **Held reserve not committed.** A reserve held back (Hannibal's veterans at Zama) has no effect unless committed, and its late commitment can be blocked by the fleeing and by the ground. | Distance of reserve; terrain and corpses; commander's decision | Command decision | None. Zama [S, Bahmanyar, Goldsworthy] |
| R9 | **Expected reinforcement absent.** An expected reinforcement that does not arrive (Grouchy) gives no morale, but a side that waits on it can hold back or misplace units. | Expectation, communication, distance (Grouchy too far away to reach Waterloo; Gérard's "sound of the guns" advice) | Delay / belief, no direct morale | None. Waterloo [S] |
| R10 | **False alarm dismissed or acted on.** Rumour of enemy reinforcement moves a commander only if believed; dismissal leaves the enemy's arrival unanswered. | Source of rumour; commander's prior belief | Event, probability of response | None. Napoleon and Jérôme's gossip [S, Barbero] |
| R11 | **Timing pressure on the enemy.** A reinforcement that forces the enemy to attack earlier (Blücher "forced Napoleon to accelerate his effort") shifts the battle's tempo. | Enemy's preparedness; arrival time | Changes attack timing | None. Steele (2014), quoted [S] |
| R12 | **Commander announcement.** A commander's announcement of a planned reserve or flank effect may raise morale only where believed. | Commander's credibility; troop trust | Event at announcement | None. Caesar's speech [V, self-serving] |

**Sizing**: the only numeric input found is the Dupuy reinforcement coefficient (LOW). The sim should keep R1-R12 as qualitative triggers with labelled design values, and use Dupuy coefficients only for combat strength, not morale.

---

## Open items (unresolved)

1. Jomini or Napoleon on the reserve's psychological effect (*Précis*, *Art of War*): not fetched. Waterloo article quotes Jomini only on causes.
2. Napoleon's own post-battle account of Grouchy (the claim that Grouchy failed him): not in the fetched Waterloo article. Check Napoleon's bulletin or Chandler/Siborne.
3. Polybius 15.14 section numbers: approximate. Verify against Paton or Shuckburgh.
4. du Picq's Roman/Hannibalic extract (local line ~2352): battle not named in the excerpt. Identify before citing.
5. Dust, rumour, false-alarm effects in any battle: none retrieved.
6. Magnitude of any reinforcement effect on morale (per hour or per event): none in any read source.
7. Marengo primary (Melas dispatch, Berthier 1804): only quoted in Wikipedia.

---

## Sources (this run)

- Caesar, *Bellum Civile* 3.93-94, MIT: http://classics.mit.edu/Caesar/civil.mb.txt [V]
- Polybius 15.14, LacusCurtius/Thayer: http://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/15*.html [V]
- Livy 8.8, Perseus/Thayer: https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Livy/8*.html [V] (Perseus HTML; translation)
- du Picq, *Battle Studies*, local copy: `/tmp/claude-0/-home-user-epic-battle-sim/2aa29b66-fd49-57a2-b99b-399b0bf27bf0/scratchpad/dupicq2/dupicq.txt` [V]
- Wikipedia, Battle of Waterloo (raw wikitext): https://en.wikipedia.org/w/index.php?title=Battle_of_Waterloo&action=raw [S]
- Wikipedia, Battle of Marengo (raw wikitext): https://en.wikipedia.org/w/index.php?title=Battle_of_Marengo&action=raw [S]
- Wikipedia, Battle of Zama (raw wikitext): https://en.wikipedia.org/w/index.php?title=Battle_of_Zama&action=raw [S]
- Local downloads: `/tmp/claude-0/-home-user-epic-battle-sim/2aa29b66-fd49-57a2-b99b-399b0bf27bf0/scratchpad/reinf/`
