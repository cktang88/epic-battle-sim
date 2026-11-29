# Command, Control and Communication Realism Across Eras

Purpose: quantitative inputs for the Rust battle simulation's command tree (army, corps, division, brigade, regiment/battalion, company). Confidence labels: **[S]** sourced from a fetched or searched source, **[K]** my own knowledge without a verified citation (treat as a prior to calibrate, not a fact), **[E]** engineering estimate for simulation use.

## 1. Core model

Every command act has four time components:

1. **Observation lag**: time before the commander learns of an event.
2. **Processing lag**: staff drafting and decision time.
3. **Transmission lag**: courier, signal or radio transit.
4. **Comprehension lag**: time for the recipient to understand and act, plus misinterpretation risk.

Losses come from three sources: message destroyed (courier killed, lines cut), message degraded (garbled, partial, misread), and message obsolete (arrives after the situation changed). The Waterloo case involves all three: a Soult order dated 10:00 reached Grouchy late, and Grouchy's own account says he received the pursuit order only around noon **[S]** (Kelly, *The Battle of Wavre and Grouchy's Retreat*, Project Gutenberg; see sources). Sources disagree on exact arrival times (one account places a courier at about 13:00 near Limalette, another a second order at 16:00), so use ranges.

## 2. Era-by-era findings

### Ancient (Alexander, Hellenistic)

- Command was largely voice, trumpet and standard. Armies waited for orders delivered by flags, bugles, raised standards and shouted commands **[S]** (historynet, "Before telegraph, telephone, and radio, how did the ancients exert battlefield command and control?").
- Commanders controlled large parts of their forces through the battle and joined the decisive charge personally **[S]** (same source, paraphrased).
- Alexander fought from the right wing with the Royal Companions, with Parmenio commanding the left **[S]** (worldhistory.org, "The Army of Alexander the Great"; Wikipedia, "Military tactics of Alexander the Great"). At Gaugamela he deliberately extended his right to cover ground, a pre-battle decision that required no in-battle communication **[S]**.
- Phalanx cohesion relied on standards and file-leader visibility **[S, forum-grade]**. Treat the "red cloth" standard detail as unverified.
- Signal reliance on trumpets is good for a few hundred metres of sound. Practical audible command radius in dust and noise: about 200-400 m **[K/E]**.

### Medieval

- Banners, horns, pre-battle plans and personal presence. Few reliable in-battle orders beyond the first clash. Messenger speed was walking or riding pace (about 5-8 km/h on roads) **[K]**. I did not verify medieval specifics; mark all medieval values as low confidence.

### Napoleonic

- **Courier speed**: relay (estafette) stations gave fresh horses; one popular source claims up to about 50 miles per day **[S, low quality]**. A peninsular courier route of about 210 miles in three days (about 70 miles/day) appears on a forum citing a book **[S, anecdotal]**. A generic transport guide gives 50-70 miles/day for hard-pushed couriers **[S, not historical]**. Working value: a single rider on a relay gallops about 10-12 mph (16-19 km/h) for short bursts; sustained relay average about 8-10 mph including changes **[K/E]**. Cavalry charge maximum about 12 mph before formation breaks and horses blow **[S]** (Wikipedia, "Horses in the Napoleonic Wars").
- **Waterloo / Grouchy**: Napoleon's order to Grouchy and Soult's order of 10:00 reached Grouchy late. Grouchy argued that the pursuit order came around noon and that subordinate delays were not his fault. A Prussian courier was captured, revealing Bülow's approach. The French courier network had been rebuilt after 1812 with fewer veteran couriers **[S, partly low-quality sources; verify against Kelly and Clausewitz's *1815 Campaign* (Clausewitz Studies site)]**.
- **Lee's discretionary order to Ewell (Gettysburg, 1 July)**: Lee's dispatch told Ewell to carry the hill "if he found it practicable" while avoiding a general engagement until other divisions arrived **[S]** (Warfare History Network; HistoryNet). HistoryNet states the phrase "if practicable" appeared in print only in Lee's revised report in January 1864 **[S]**. Ewell did not attack Cemetery Hill, reading the no-general-engagement clause as still in force **[S]**. This is the textbook case of an order whose conditional wording transfers risk to the subordinate, and whose meaning was disputed in later accounts.
- **Ney's cavalry charges at Waterloo**: repeated uncoordinated cavalry attacks without infantry support are well documented in standard histories **[K, not verified this session]**. Use as the reference for "subordinate initiative without coordination produces attrition."

### American Civil War

- By Gettysburg, telegraph lines linked Washington to the Army of the Potomac and corps headquarters. Meade ran a telegraphic council of war on the night of 2 July, with corps commanders at separate field telegraph stations **[S]** (historyrise, low-quality; verify with NPS and Official Records).
- Telegraph lines were cut by artillery and cavalry raids; battlefield wire was rare **[S]**. Flag signalling was the fallback and required line of sight. Corps used a two-flag system for speed **[S]**.
- Flag transmission rate: a few words per minute per station, with relay stations at each hop **[K/E]**. A 5-hop flag message across a 3-mile front is about 10-20 minutes of transit plus encoding **[E]**.
- Telegraph between offices: effectively instantaneous; field wire restoration: 30-120 min after breaks **[E]**.

### WWII

- **Omaha Beach (6 June 1944)**: radio collapse was widespread; the 116th Regiment's communications section landed on a different beach, and the only working radio in one account belonged to a tank battalion liaison officer **[S]** (Hymel, Warfare History Network; cardinalnews; historycollection). A memoir says DUKW #1 was the only operating radio in the 29th Division area and sent a message every 15-20 minutes for nine hours **[S]**. Company A, 1/116th, reportedly lost effective fighting capacity within 10 minutes **[S]**.
- Lesson: equipment loss on landing, not radio range, was the dominant failure. Simulate as a per-unit comms-loss event at landing, not a range-decay function.
- **Mission command**: Auftragstaktik is described as decentralised initiative within an overall strategic framework, and as a leadership method rather than a doctrine **[S]** (Rothenberg, quoted in Australian Army Journal). A US Army CGSC study dates the term to 1906 **[S]**. Wikipedia credits Seeckt's 1919-1935 training with producing the Wehrmacht's competence, but the core claim carries a "citation needed" tag **[S, flagged]**. The "mission command" translation can mislead because it points to the mission statement rather than culture **[S]** (Small Wars Journal).
- Radio nets: company-level nets were stable within 3-5 km in clear terrain **[K/E]**. Net saturation and battery failure were common **[K]**.

## 3. Quantities

| Quantity | Estimate | Basis |
|---|---|---|
| Staff processing, corps order | 15-60 min | [E], WWII-era estimates; Napoleonic 30-90 min |
| Staff processing, division order | 10-30 min for a standing SOP order, 45-120 min for a new plan | [E] |
| Order loss probability, courier (Napoleonic campaign) | 5-15% per dispatch under normal conditions; 30%+ with enemy cavalry in the area | [E], informed by Waterloo interception |
| Radio message loss at assault landing | 20-50% of sets lost or inoperable in first hour | [E], Omaha |
| Misinterpretation (conditional orders) | 10-25% of conditional orders read differently than intended | [E], Gettysburg case |
| Span of control | 3-5 direct subordinates is typical; 6-7 is the degraded maximum | [K/E] |
| Effective command radius (voice/trumpet) | 200-400 m | [K/E] |
| Effective command radius (visual, flag) | 1-3 km with line of sight | [K/E] |
| Effective command radius (courier, Napoleonic) | up to 20-30 km with relay in one hour's ride | [E] |
| Effective command radius (ACW telegraph) | unlimited in-office; field wire 3-8 km | [E] |
| Effective command radius (WWII radio) | 3-5 km nominal, 1-2 km degraded | [K/E] |
| Brigade column-to-line deployment | 15-30 min flat ground | [K/E] |
| Division column-to-line deployment | 45-90 min | [K/E] |
| Leader death, scripted successor | 0-5 min | [E] |
| Leader death, unscripted successor | 30-120 min, and higher risk of inaction | [E] |
| Subordinate initiative (trained, mission command) | 30-50% act on unsanctioned local reading | [E] |
| Subordinate initiative (rigid, Napoleonic line) | 5-15% | [E] |

Leader quality: model as a multiplier on each of the above. Good leaders halve processing time and loss-of-control probability; poor leaders double them. These multipliers are [E] and need calibration.

## 4. How AI subordinates should behave

1. **Doctrine-driven defaults**: each unit type has a default reaction to each event (e.g., flank threat triggers refuse-flank for infantry, counter-charge for cavalry under Napoleonic doctrine). Doctrine biases choices but does not dictate them.
2. **Fog of war**: a subordinate knows only what its own sensors or subordinates reported, delayed by the report chain. It must not read the enemy's true order of battle.
3. **Reports up with delay**: a report carries its generation time and its arrival time. Commanders decide on stale data.
4. **Conditional orders**: an order carries an intent statement and a discretion clause. The subordinate executes within discretion when its local observation contradicts the order's premise, using its doctrine. With probability p (era-dependent) it misreads.
5. **Initiative**: when a subordinate's local situation diverges sharply from its order and communication is down beyond a timeout, it acts on intent with probability p_init.
6. **Timeout behaviour**: after T_timeout without contact, the unit falls back to standing orders, not to inaction.

## 5. Recommended message model

Rust-style sketch:

```rust
struct Order {
    id: u64,
    issued_at: SimTime,
    from: UnitId,
    to: UnitId,
    intent: String,              // commander's purpose, used when plan fails
    tasks: Vec<Task>,            // what to do
    discretion: Option<Clause>,  // "if practicable" style conditions
    channel: Channel,            // Voice | Courier | Flag | Telegraph | Radio
    delivery: Delivery,          // arrival time, loss flag, misread flag
}

enum Delivery {
    InTransit { eta: SimTime },
    Delivered { at: SimTime, fidelity: f32 }, // 0..1, 1 = exact
    Lost,
    Misread { as_task: Task },
}

struct Report {
    id: u64,
    from: UnitId,
    observed_at: SimTime,       // age of the information
    arrived_at: SimTime,
    content: Situation,         // strength, position, losses, ammo, morale
    confidence: f32,
}
```

Rules:
- Delivery time = processing delay + transit time (distance / channel speed, plus relay hop count × hop time) + queue time.
- Loss is sampled once per message per channel with the table probability; misread is sampled independently on delivery.
- Reports propagate upward, each hop adding processing delay, and commanders see only their own sort of aggregated report.
- Keep `intent` on every order so that subordinates can act on purpose when the tasks are no longer valid.
- Leader death: the successor is the scripted name or the senior surviving subordinate, activated after the succession delay. Orders in flight to the dead leader are reissued by its staff only if a staff node survives.

## 6. Simulation parameters

| Parameter | Ancient | Medieval | Napoleonic | ACW | WWII |
|---|---|---|---|---|---|
| Messenger speed (km/h) | 6-8 (foot) | 8-10 | 16-19 (gallop burst), 13-16 sustained with relays | 10-12 (mounted courier) | 40-60 (motorcycle/jeep) |
| Staff processing, division order (min) | 5-15 | 10-30 | 20-60 | 20-60 | 10-30 (SOP), 45-120 (new) |
| Channel transit: voice/trumpet (m/s) | ~340 for sound; command range 300 m | 300 m | 300 m | — | — |
| Flag transit (min per hop) | — | — | — | 2-5 | — |
| Telegraph | — | — | — | instant in-office; 30-120 min for repair | — |
| Radio (per message) | — | — | — | — | 1-5 min, net contention |
| Loss probability per message | 2-5% | 5-10% | 5-15% (30%+ near enemy cavalry) | 5-10% (cut wire) | 20-50% first hour at assault |
| Misinterpretation (conditional order) | 5-15% | 10-20% | 10-25% | 10-20% | 5-15% (trained) |
| Command radius | 300 m | 500 m | 1-3 km visual, 20-30 km courier | 3-8 km field wire | 3-5 km radio |
| Span of control | 3-4 | 3-5 | 3-5 | 3-5 | 3-5 |
| Brigade deployment column→line (min) | 10-20 | 15-30 | 15-30 | 20-40 | 15-30 |
| Division deployment column→line (min) | 30-60 | 45-90 | 45-90 | 45-90 | 30-60 |
| Succession delay, scripted (min) | 0-5 | 0-10 | 0-5 | 0-5 | 0-5 |
| Succession delay, unscripted (min) | 30-120 | 60-180 | 30-120 | 30-90 | 20-60 |
| Subordinate initiative (p) | 10-20% | 10-15% | 5-15% (line), 25% (light cav) | 15-25% | 30-50% (trained) |

Leader quality multipliers on processing time, loss, and initiative: good 0.5x, average 1.0x, poor 2.0x. These are [E].

## 7. Uncertainty and gaps

- **Strong**: qualitative command structure; Omaha communications collapse; Gettysburg "if practicable" wording history; Auftragstaktik as a leadership concept.
- **Weak**: exact courier speeds by era (the sources are low quality, and I did not find a primary source such as the Napoleonic staff regulations); Waterloo courier timings (sources disagree); ACW flag transit rates; all loss probabilities, initiative probabilities and succession delays, which are my engineering estimates.
- **Not verified**: Alexander's use of trumpets and standards from the front (only general sources found); the Seeckt training claim (Wikipedia citation-needed tag); the Dupuy *Numbers Don't Lie* figures for Omaha (the book was not accessible in my search).
- **Next steps**: pull Clausewitz *On War* (friction chapter, Book 1, Ch. 7), Dupuy's *A Genius for War* and *Numbers Don't Lie*, the ACW Official Records (Gettysburg Signal Corps), the Napoleonic staff manual of 1810s (Rogniat/Jomini), and the Army Command and General Staff College studies on Auftragstaktik. Calibrate all [E] values against these before trusting them.

## 8. Sources

- Kelly, William Hyde. *The Battle of Wavre and Grouchy's Retreat*. Project Gutenberg. https://gutenberg.org/files/58174/58174-h/58174-h.htm
- Clausewitz Studies, *1815* readings. https://www.ClausewitzStudies.org/readings/1815/five40-49.htm
- Wikipedia, "Waterloo campaign: Ligny through Wavre to Waterloo." https://EN.wikipedia.com/wiki/Waterloo_campaign:_Ligny_through_Wavre_to_Waterloo
- HistoryRise, "The role of communication failures in the French army during Waterloo." https://historyrise.com/article/the-role-of-communication-failures-in-the-french-army-during-waterloo/ (low quality, verify)
- Warfare History Network, "Ewell at Cemetery Hill" (William Welsh). https://warfarehistorynetwork.com/ewell-at-cemetery-hill/
- HistoryNet, "Richard Ewell at Gettysburg." https://historynet.com/richard-ewell-at-gettysburg/
- HistoryNet, "Robert E. Lee at Gettysburg." https://historynet.com/robert-e-lee-at-gettysburg/3/
- NPS, "Official Report of General Robert E. Lee." https://home.nps.gov/gett/learn/historyculture/official-report-of-general-robert-e-lee.htm
- HistoryRise, "How Union communication technologies enhanced battlefield coordination at Gettysburg." https://historyrise.com/article/how-union-communication-technologies-enhanced-battlefield-coordination-at-gettysburg/
- NPS, "An Innovative Technology of War." https://www.nps.gov/articles/an-innovative-technology-of-war.htm
- Wikipedia, "Signal Corps in the American Civil War." https://en.wikipedia.com/wiki/Signal_Corps_in_the_American_Civil_War
- HistoryNet, "Before telegraph, telephone, and radio, how did the ancients exert battlefield command and control?" https://www.historynet.com/?p=13707126
- World History Encyclopedia, "The Army of Alexander the Great." https://www.worldhistory.org/article/676/the-army-of-alexander-the-great/
- Wikipedia, "Military tactics of Alexander the Great." https://en.Wikipedia.com/wiki/Military_tactics_of_Alexander_the_Great
- Wikipedia, "Horses in the Napoleonic Wars." https://www.Wikipedia.org/wiki/Horses_in_the_Napoleonic_Wars
- Hymel, Kevin M., Warfare History Network, D-Day / Omaha pieces. https://warfarehistorynetwork.com/?p=38329
- Cardinal News, "Command group: we cursed, we cried, we laughed" (2024). https://cardinalnews.org/2024/05/31/command-group-we-cursed-we-cried-we-laughed/
- HistoryCollection, "Omaha Beach was deemed 'manageable'." https://historycollection.com/?p=188030
- Australian Army Research Centre, "Auftragstaktik: Mission Command." https://researchcentre.army.gov.au/library/australian-army-journal-aaj/auftragstaktik-mission-command
- Wikipedia, "Mission-type tactics." https://www.Wikipedia.org/wiki/Auftragstaktik
- US Army CGSC study on Auftragstaktik (DTIC). https://apps.dtic.mil/sti/pdfs/ADA599111.pdf
- Small Wars Journal, on the translation of Auftragstaktik. https://archive.smallwarsjournal.com/node/96977
- Canadian Forces College, Pecher paper on Auftragstaktik. https://www.cfc.forces.gc.ca/papers/csc/csc34/mds/pecher.pdf
- Clausewitz, Carl von. *On War*, Book 1, Ch. 7 (friction). Standard edition; not fetched this session.
- Dupuy, Trevor N. *Numbers, Predictions and War*; *A Genius for War*; *Numbers Don't Lie*. Not accessed this session; cited for follow-up only.
