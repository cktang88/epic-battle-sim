# Leader casualty risk: sources and derived constants

Used by the `leader_risk_k` and `leader_stay_k` switches (crates/sim/src/combat.rs `casualties`,
crates/sim/src/command.rs `update_leaders`). Written for the leader-risk deep dive (2026-11).

## 1. The model these numbers feed

A leader's danger is the danger of the place he physically is, counted once:

- **Which body.** The one friendly body whose footprint he is within 10 m of (`leader_with`). A post
  behind the line (non-front leaders sit 120-400 m behind their command's median) is with no body
  and takes no body casualties.
- **Where in it.** In a face-to-face melee the blows fall on the fighting ranks (the depth-band
  bookkeeping already puts melee losses on the front band). A leader who leads from the front takes
  the front band's loss rate; one who directs from behind takes the rear band's. Missiles, pursuit,
  trampling and attacks from several sides fall across the depth, so there he takes the body's
  mean rate.
- **His armour.** A hit that would wound one of his men must also defeat the leader's own armour.
  The engine scales every body's losses by `defeat_prob(pen, protection)` (combat.rs), so the
  leader's factor is `defeat_prob(pen, his) / defeat_prob(pen, theirs)`. Here `pen` is the
  penetration of the weapon behind the hit, and `his` is the best protection among the unit types
  he commands. A commander wore the best harness his army had: Alexander's iron helmet and double
  linen corselet (Plutarch, *Alexander* 32), and the plate of Henry V and his lords at Agincourt.
  The factor is 1 when he stands with his best-armoured men, and below 1 with lighter men.
- **His mount.** A commander rides unless he fights on foot in the front rank of a foot body. A
  rider among foot stands above their ranks and shields. Against missiles he is the target of a
  mounted man: the cavalry-line target size of 1.0 in the formation data, against the foot body's
  own, e.g. 1/0.85 against a shield wall. In melee and in pursuit the blows reach him where his men
  are.
- **How much more than his men.** One ratio, officer hazard over the hazard of the men in the same
  place: `leader_risk_k`. This is the only bare number, and it is a sourced conversion (section 2).

In short, per hit on the body he is with:

    p = h_post x armour x mount x leader_risk_k   (capped at 0.5)

where `h_post` is losses / men of the band at his post: the front band (melee, if he leads from
the front), the rear band (melee, if he directs from behind it), or the whole body (missiles,
pursuit, trampling, and attacks from several sides).
- **Where he can go.** He cannot ride out of a body locked in melee he is leading, or out of a
  broken body with the enemy on it (`leader_stay_k`). Otherwise he rides to his post at a gallop
  and does not jump there.

The old model summed the casualty fraction of every body of his command within 25 m of its
footprint, which can be up to 15 bodies at once. It then multiplied by unsourced factors (1.5 in
melee, 0.4 for a leader who does not lead from the front). The over-count put William's day-long
hit chance at Hastings at 0.16-0.37. It also killed the C-in-C of the winning side at Gaugamela,
Cynoscephalae and Hastings in half the runs.

## 2. Officer hazard relative to the men beside them (`leader_risk_k` = 1.4)

| Case | Officers | Men | Ratio | Source |
|---|---|---|---|---|
| Union army, Gettysburg, killed + wounded | 27% | 21% | 1.29 | Fox, *Regimental Losses* (1889) ch. IV ([text](https://wargame.ch/wc/acw/sub/vmi/AoA/Library/Fox/Chapter%20IV.htm)) |
| Union army, Shiloh, killed + wounded | 21.3% | 17.9% | 1.19 | Fox ch. IV |
| Union army, whole war, battle deaths | 1 officer per 16 men killed | (about 1 officer per 22-25 men on strength) | about 1.4-1.5 | Fox ch. IV: "6,365 officers, and 103,705 enlisted men" |
| British army, Peninsula 1808-14, killed + wounded per average effective | (2,208 + 399) / 2,716 = 0.96 | (30,221 + 6,355) / 61,511 = 0.59 | 1.61 | Dumas & Vedel-Petersen, *Losses of Life Caused by War* (1923), via [Napoleon Series](https://www.napoleon-series.org/research/abstract/military/army/britain/casualties/c_britcas.html) |
| Same, killed only | 399 / 2,716 = 0.147 | 6,355 / 61,511 = 0.103 | 1.42 | same |
| French great lords at Agincourt, killed | 13 of about 20 (constable d'Albret; dukes of Alençon, Bar and Brabant; counts of Blâmont, Dreux, Fauquembergue, Grandpré, Marle, Nevers, Roucy, Vaucourt and Vaudémont), about 0.65. Taken: Orléans, Bourbon, Eu, Vendôme, Richemont, Harcourt and Boucicaut | about 6,000 dead of 12,000-14,000, 0.43-0.50 | 1.3-1.5 | Curry 2006 pp. 187-248; Barker 2015 pp. 325-368; Sumption 2015 pp. 459-461 (via [Wikipedia](https://en.wikipedia.org/wiki/Battle_of_Agincourt)) |
| Roman military tribunes at Cannae, killed | 29 of 48 (6 per legion, 8 legions), 0.60 | 48,200 dead of about 80,000 engaged, 0.60 | 1.0 | Livy 22.49 ([Perseus](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.02.0144:book=22:chapter=49)) |
| Roman senior magistrates at Cannae, killed | Paullus, Servilius, Minucius and both quaestors; Atilius in Polybius 3.116.11; Varro escaped. About 0.75-0.85 | 0.60 | 1.25-1.4 | Livy 22.49 |

The French great lords and the Roman officers are front-rank men, so their ratio is taken against
an army that broke and was massacred, which is close to the front-rank rate. The Civil War and
Peninsula officers are line officers, standing in or just behind the rank, under fire. Both groups
give 1.2-1.6 against their own men. Cannae's tribunes are the low end: a massacre spares nobody.
The value used is **1.4**, with range 1.0-1.6.

The ratio is relative to the men *in the same place*. The large ratios seen when a general fights
in the front rank of a winning body come from the front-band hazard itself, not from this
constant. Melee losses in a winning body fall almost all on the first ranks, so the front-band rate
is about ranks / melee_ranks times the body mean. That is 3-4x for an 8-deep phalanx, and 4-6x
with the 1.4 ratio. Checks:

- **Marathon:** 2 of at least 11 Greek generals killed (Callimachus and Stesilaus, Hdt 6.114), 18%,
  against 192 of about 10,000 Athenians and Plataeans, 2%. That is about 9x (Barley 2012 p. 65).
  Both fell in the fight at the ships after the pursuit.
- **Mantinea 418:** both Athenian generals killed (Laches and Nicostratus, Thuc. 5.74) with 200 of
  the 1,000 Athenian hoplites, 20%. This was an outflanked wing.
- **Syracuse 415:** 1 of 15 Syracusan generals killed (Diomilos; Thuc. 6.69-73; Barley p. 66), 7%,
  against a few per cent of the men.
- **Agincourt, English side:** York and Suffolk killed, Gloucester wounded, Henry's helm struck,
  out of about 6 senior men in the front of the three battles. English dead were 112-600 of
  about 8,700, 1.3-7%.

N. D. Barley, *The battlefield role of the Classical Greek general* (PhD thesis, Swansea 2012,
[pdf](https://cronfa.swan.ac.uk/Record/cronfa43080)) pp. 62-70, reviews Hanson (2000), Wheeler
(1991) and Schwartz (2009). Hanson holds that defeated Greek generals were "almost inevitably"
killed. Barley counts generals present as well as those killed, and finds the rate high only
where the general's contingent was outflanked, ambushed or caught in a rout. Typical cases:
Mantinea, Anaxibius ambushed (Xen. Hell. 4.8.37-39), Leonidas surrounded. His conclusion is that
"generals of defeated armies died in battle because they had been targeted" (p. 70). That is the
pattern the band split and the stay rule produce: the danger is where the fighting and the
pursuit are.

Krentz, "Casualties in Hoplite Battles", *GRBS* 26 (1985), gives about 5% dead for the victors and
14% for the vanquished in hoplite battles (via rout_pursuit.md). Krentz does not break out
generals; Barley pp. 62-66 does.

## 3. How often the commander-in-chief fell, by era

The table below is compiled here from the standard accounts of each battle. These are well-known,
mostly decisive battles, so the sample over-represents disasters. Use it as an order of magnitude.

| Era | Battles | C-in-C of the losing side killed in the battle | ... captured | C-in-C of the winning side killed |
|---|---|---|---|---|
| Ancient (31 battles: Marathon to Adrianople) | 31 | 12 (39%): Leonidas, Mardonius, Hippocrates (Delium), Cleon, Cyrus (Cunaxa), Cleombrotus, Antigonus (Ipsus), Flaminius, Paullus, Hasdrubal (Metaurus), Varus, Valens | Porus (wounded) | 3 (10%): Callimachus, Brasidas, Epaminondas |
| Medieval (27 battles: Stamford Bridge to Flodden) | 27 | 12 (44%): Harald Hardrada, Harold, Peter II (Muret), Simon de Montfort, Robert of Artois (Courtrai), Lazar (Kosovo), Ulrich von Jungingen, d'Albret, Władysław III (Varna), Charles the Bold (Nancy), Richard III, James IV | 4 (15%): Romanos IV, Guy of Jerusalem, Henry III (Lewes), John II (Poitiers) | 1 (4%): Murad I (Kosovo) |
| Gunpowder (29 battles: Lützen 1632 to Waterloo) | 29 | 2 (7%): Montcalm, Brunswick (Auerstedt) | Tallard (Blenheim) | 2 (7%): Gustavus Adolphus (leading a charge), Wolfe |

Battles counted with no C-in-C killed:

- Ancient: Mantinea 418, Nemea, Coronea (Agesilaus wounded), Chaeronea, Granicus, Issus, Gaugamela,
  Hydaspes, Raphia, Trebia, Zama, Cynoscephalae, Magnesia, Pydna, Carrhae (Crassus was killed at a
  parley days later and is not counted), Pharsalus, Thapsus.
- Medieval: Manzikert, Legnano, Hattin, Arsuf, Bouvines, Lewes, Falkirk 1298, Bannockburn, Crécy
  (Philip VI wounded in the jaw by an arrow), Poitiers, Nájera, Nicopolis, Towton, Grandson.
- Gunpowder: Naseby, Ramillies, Oudenarde, Malplaquet, Poltava, Fontenoy, Culloden, Rossbach,
  Leuthen, Kunersdorf, Prague 1757, Saratoga, Yorktown, Marengo, Austerlitz, Jena, Eylau, Friedland,
  Wagram, Borodino, Salamanca, Vitoria, Leipzig, Waterloo, Cowpens.

Other figures on general officers:

- France, 1792-1815: 170 generals killed in action and 55 died of wounds (French Ministry of War
  figures of 1837, via [Strategypage](https://www.Strategypage.Com/cic/docs/cic361b.asp)).
- Napoleon's campaigns of 1805-15: about 50,000 French officer casualties, of which 15,000 killed
  (Martinien's tables, via a DTIC study, AD1019052).
- US Civil War: 78 of more than 400 Confederate generals and 45 of 583 Union generals were killed
  or mortally wounded over the war (Derek Smith, *The Gallant Dead*).

What this means for the model:

- Before gunpowder, the defeated C-in-C died in about 40% of decisive battles, almost always in his
  army's collapse or rout: Harold, Paullus, Leonidas, Cleombrotus, Varus, Richard III, James IV.
- A winning C-in-C died in 4-10% of battles, nearly always one who fought in the front rank of the
  decisive attack (Brasidas, Epaminondas, Gustavus Adolphus).
- In the gunpowder era, a C-in-C who stood behind the line died in well under 10% of battles.

The old model inverted this. Winners' chiefs were hit as often as losers': Alexander at Gaugamela
in 2 of 4 runs, William in 2 of 4, Philip in 2 of 4. Meanwhile Paullus, Harold and Cleombrotus
were missed, because a leader jumped out of his body the moment it broke.

## 4. Killed or wounded (`leader_kill_k`)

Under the old rule, a hit kills with a flat 0.55, and a second wound does nothing. The
`leader_kill_k=1` switch replaces this with a formula:

- A hit kills the leader with the probability that the same cause kills his men: the cause's
  `kill_frac`, i.e. melee 0.11, fire 0.25 and pursuit 0.45. The evidence is that the officers'
  split followed the men's: British Peninsula officers had 15% of hits killed outright, the men 17%
  (Dumas & Vedel-Petersen).
- A second hit on a wounded leader puts him out of action, which counts as killed. Cleombrotus was
  carried off (Xen. Hell. 6.4.13); Paullus, wounded early by a sling bullet, fell later in the mass
  (Livy 22.49).

The old flat split's 0.55 had no source. The notes below explain why it is still the default. Here "killed" in the model also
covers a man disabled and carried off, as Cleombrotus was (Xen. Hell. 6.4.13). For comparison,
British Peninsula officers: 399 killed and 184 died of wounds out of 2,607 hits, so 22% of hits
were fatal. That is similar to the men's 17% killed at the hit (Dumas & Vedel-Petersen). The
officers' split follows the men's, which would argue for the cause's `kill_frac`. But the model's
"wounded" leader keeps command, and the line between "lightly wounded, stays" and "out of action"
is not in the sources. Not changed; open item.

## 5. Mechanisms tied to these data

- **The leader stays with his body (`leader_stay_k` = 30 m).** A leader cannot ride out of a body
  locked in melee that he is leading, or out of a broken body with an enemy within 30 m: he is
  hemmed in by his own fugitives and their pursuers. Examples:
  - Paullus fought on in the encircled mass after a sling wound and was killed there (Livy 22.49).
  - Porus' son fell with about 400 of his horse when they were broken (Arrian 5.15.2).
  - The French lords at Agincourt died in the press, "the living fell on top of the dead" (Gesta
    Henrici ch. 13; Rogers 2008 pp. 95-98 on suffocation).

  Those who escaped were away from the fugitive mass, or mounted with the horse and clear of the
  pursuers: Varro with 50-70 horse (Livy 22.49); Philip V, who watched from the crest and rode off
  with a few horse and foot (Polybius 18.26); Pompey, who left from the camp. Before this switch,
  a front leader re-placed himself every tick on the body of his command nearest the enemy. When
  the Roman infantry at Cannae routed, Paullus jumped 2 km to an intact cavalry body. In the trace
  (seed 2, t = 13,440 to 13,680 s) he moves from the encircled hastati to "Roman equites 1" at
  (4994, 12).
- **Ransom and capture.** The French lords who were taken (Orléans, Bourbon and others) were taken
  because the English could reach them and they were worth ransoming. Those deep in the press were
  not reached. The engine has no capture state for leaders, so a capture counts as survival, which
  is how the scenario checkpoints treat it.
