#!/usr/bin/env python3
"""Compare the African wings at Cannae from 07:30 to 08:30 inclusive.

Save one file per seed in each run directory, e.g.
  mkdir -p baseline
  battlesim run scenarios/cannae.json --seed 1 --snap baseline/1.snap --snap-every 120
  python3 scripts/analysis/cannae_flanks.py baseline
  python3 scripts/analysis/cannae_flanks.py baseline candidate --totals

Only seeds with all 31 samples in every directory contribute. Contact pairs
count once per sample using the struck Roman infantry company's aspect. Both
means both wings hit a flank or rear in the same sample. Assigned requires
W against the Roman right and E against the left. Sampling can miss contacts
between observations. The engine evaluates encirclement at tick resolution.

Activity and cohesion use standing wing companies under Attack orders.
Free means no contacts with any enemy. Zero means cohesion at or below 0.001.
Flip counts facing changes over 135 degrees between consecutive free samples.
Goal reversals require the same angle and both goal distances over 3 m.
Move covers consecutive Moving or Charging samples, including contacts.
Travel below 12 m in 120 s measures little net progress.
"""
import argparse
from collections import Counter
import json
import math
from pathlib import Path
import sys


TIMES = range(3600, 7201, 120)  # Elapsed seconds from Cannae's 06:30 start.
WINGS = {"car_lib_w": "rom_inf_r", "car_lib_e": "rom_inf_l"}
STANDING = {"Steady", "Shaken", "Wavering"}
MARCH = {"Moving", "Charging"}
COUNTS = (
    "samples contacts off flank rear off_w off_e off_assigned both_contact both both_assigned "
    "attack attack_w attack_e idle idle_w idle_e touch touch_w touch_e cohesion_sum zero free free_zero "
    "march_pairs march_under12 free_pairs free_under12 goal_reverse flip flip_under12 "
    "flip_goal_reverse flip_same_enemy"
).split()


def snapshots(lines):
    for row in map(json.loads, lines):
        if row["type"] != "snap":
            continue
        if row["t"] > TIMES[-1]:
            break
        if row["t"] == TIMES[0]:
            if "cmds" in row and not WINGS.keys() <= row["cmds"].keys():
                raise ValueError("missing Cannae African wing commands")
            if "clock" in row and row["clock"] != "07:30":
                raise ValueError("expected 07:30 one hour after deployment")
        if row["t"] in TIMES:
            yield row


def motion(c, old, new):
    dist = math.hypot(old["x"] - new["x"], old["y"] - new["y"])
    if old["a"] in MARCH and new["a"] in MARCH:
        c["march_pairs"] += 1
        c["march_under12"] += dist < 12
    if old["k"] or new["k"]:
        return
    c["free_pairs"] += 1
    c["free_under12"] += dist < 12
    flip = abs(math.remainder(new["f"] - old["f"], 360)) > 135
    u, v = [(e["gx"] - e["x"], e["gy"] - e["y"]) for e in (old, new)]
    a, b = math.hypot(*u), math.hypot(*v)
    reverse = min(a, b) > 3 and u[0] * v[0] + u[1] * v[1] < -math.sqrt(0.5) * a * b
    c["goal_reverse"] += reverse
    if flip:
        c["flip"] += 1
        c["flip_under12"] += dist < 12
        c["flip_goal_reverse"] += reverse
        if old["fe"] and new["fe"] and old["fe"].split("@")[0] == new["fe"].split("@")[0]:
            c["flip_same_enemy"] += 1


def measure(lines):
    # Include zero-valued categories in machine-readable output.
    c = Counter(dict.fromkeys(COUNTS, 0))
    prior = {}
    times = []
    for row in snapshots(lines):
        times.append(row["t"])
        c["samples"] += 1
        standing = {e["i"]: e for e in row["els"] if e["st"] in STANDING}
        wings = {i: e for i, e in standing.items() if e["c"] in WINGS}
        touched, off, assigned = set(), set(), set()
        for roman in standing.values():
            if roman["c"] not in ("rom_inf_r", "rom_inf_c", "rom_inf_l"):
                continue
            for i, aspect in roman["k"]:
                if i not in wings:
                    continue
                w = wings[i]["c"]
                touched.add(i)
                c["contacts"] += 1
                if aspect in (1, 2):
                    c["off"] += 1
                    c["flank" if aspect == 1 else "rear"] += 1
                    c["off_" + w[-1]] += 1
                    off.add(w)
                    if WINGS[w] == roman["c"]:
                        assigned.add(w)
                        c["off_assigned"] += 1
        c["both_contact"] += len({wings[i]["c"] for i in touched}) == 2
        c["both"] += len(off) == 2
        c["both_assigned"] += len(assigned) == 2
        attacking = {i: e for i, e in wings.items() if e["md"] == "Attack"}
        for i, e in attacking.items():
            w = e["c"][-1]
            c["attack"] += 1
            c["attack_" + w] += 1
            c["idle"] += e["a"] == "Idle"
            c["idle_" + w] += e["a"] == "Idle"
            c["touch"] += i in touched
            c["touch_" + w] += i in touched
            c["cohesion_sum"] += e["C"]
            c["zero"] += e["C"] <= 0.001
            if not e["k"]:
                c["free"] += 1
                c["free_zero"] += e["C"] <= 0.001
            if i in prior:
                motion(c, prior[i], e)
        prior = attacking
    if times != list(TIMES):
        return None
    return c


def report_row(label, c):
    def ratio(a, b):
        return f"{c[a]}/{c[b]}"

    def pct(a, b):
        return f"{100 * c[a] / c[b]:.1f}%" if c[b] else "-"

    coh = f"{c['cohesion_sum'] / c['attack']:.3f}" if c["attack"] else "-"
    return [label, ratio("idle", "attack"), pct("idle", "attack"), c["touch"], c["contacts"],
            c["off"], c["off_w"], c["off_e"], ratio("both", "samples"), c["both_assigned"], coh,
            ratio("free_zero", "free"), ratio("flip", "free_pairs"), c["flip_same_enemy"],
            c["flip_goal_reverse"], ratio("free_under12", "free_pairs"), ratio("march_under12", "march_pairs")]


def report(seeds, results):
    print("Seeds", *seeds, "| Touch counts attacking companies touching Roman infantry. Pairs counts Roman contacts.")
    print("Off counts flank or rear contacts. Both and Assign count samples with both wings hitting, "
          "anywhere and on assigned wings.")
    print("C is mean cohesion. Flips use consecutive contact-free pairs. Same and Goal count flips "
          "with the same front enemy and a reversing goal, respectively.")
    table = ["Run Idle/Atk % Touch Pairs Off W E Both Assign C Zero/Free Flips Same Goal Free<12m Move<12m".split()]
    for label, rows in results.items():
        for seed, counts in rows.items():
            table.append(list(map(str, report_row(f"{label}/{seed}", counts))))
    widths = [max(map(len, column)) for column in zip(*table)]
    for row in table:
        print(row[0].ljust(widths[0]), *(v.rjust(w) for v, w in zip(row[1:], widths[1:])))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("dirs", nargs="+", help="run directories containing <seed>.snap files")
    ap.add_argument("--seeds", help="comma-separated subset, e.g. 1,2")
    ap.add_argument("--totals", action="store_true", help="hide individual seeds")
    ap.add_argument("--json", action="store_true", help="emit full counts")
    args = ap.parse_args(argv)
    runs = {}
    for label in args.dirs:
        files = {}
        for path in Path(label).glob("*.snap"):
            if path.stem.isdecimal():
                seed = int(path.stem)
                if seed in files:
                    ap.error(f"{label} has multiple files for seed {seed}")
                files[seed] = path
        if not files:
            ap.error(f"{label} has no numbered .snap files")
        runs[label] = files
    try:
        requested = set(map(int, args.seeds.split(","))) if args.seeds else set().union(*runs.values())
    except ValueError:
        ap.error("--seeds expects comma-separated seed numbers")
    results = {label: {} for label in runs}
    for seed in sorted(requested):
        if any(seed not in d for d in runs.values()):
            print(f"Skipping seed {seed} (missing from a directory)", file=sys.stderr)
            continue
        batch = {}
        for label, files in runs.items():
            path = files[seed]
            try:
                with path.open(encoding="utf-8") as lines:
                    batch[label] = measure(lines)
            except (OSError, KeyError, TypeError, ValueError) as error:
                ap.error(f"{path} ({error})")
            if batch[label] is None:
                print(f"Skipping seed {seed} ({path} lacks a complete 120 s grid)", file=sys.stderr)
                break
        else:
            for label, counts in batch.items():
                results[label][seed] = counts
    seeds = list(next(iter(results.values())))
    if not seeds:
        ap.error("no shared seeds with a complete 07:30–08:30 window")
    for rows in results.values():
        total = Counter()
        for counts in rows.values():
            total.update(counts)
        if args.totals:
            rows.clear()
        rows["total"] = total
    if args.json:
        print(json.dumps({"seeds": seeds, "runs": results}, indent=2))
    else:
        report(seeds, results)


if __name__ == "__main__":
    main()
