
## P1: the 1st Column's march by Augezd (data)

**Trace (seed 1, before).**
- Kienmayer's Grenz infantry reach Telnitz at 07:30-07:35. Dokhturov's 1st Column goes straight from its bivouac
  above Augezd across the slope and is at Telnitz by 08:00.
- That is 3.3 km in an hour, and only 25-30 min after Kienmayer's first contact.

**Sources.** Stutterheim 1806 [V]:
- p. 74: "1st Column. Lieut.-general Dochtorow, with 24 Battalions of Russians, from the heights of Hostieradeck,
  by Aujest, upon Tellnitz."
- p. 80: "At seven o'clock in the morning the combined army was put in motion".
- p. 85: "This action had already lasted above an hour, and yet the head of the first column ... had not yet made
  its appearance ... At length, M. de Buxhoevden, with the first column, appeared from Aujest".

**Encoded.**
- 07:00: the 1st Column marches in column to Augezd (5648,10865; Nominatim, grading/austerlitz.md), facing 260.
- When 30% of the column is there ([U]): attack Telnitz.
- A single order with Augezd as a waypoint made every body converge on it and jam, as with the 4th Column (third
  landing), so the march is two orders.

**Results** (16 seeds on 9e4da9a).

| | fidelity | dp_col1_telnitz | dp_telnitz_held | k_friant | k_telnitz |
|---|---|---|---|---|---|
| main | 76.0 | 0.49 | 0.37 | 0.43 | 0.43 |
| this landing | **77.6** | **0.92** | **0.88** | 0.59 | 0.43 |

- inv 0 on seeds 1-4.
- In seed 1 the column's head reaches Telnitz at 08:30-08:40, "above an hour" after Kienmayer's attack began.
- k_telnitz is unchanged. Its first contact is Kienmayer's at about 07:30, which fits Stutterheim: hussars "between
  seven and eight o'clock" (p. 81), then an attack lasting "above an hour" before the column came. The grading's
  08:00 is Wikipedia's.
